//! Stable discriminant tags for the document layer's refusals — and
//! for the two answers that are not refusals at all.
//!
//! [`resolution_status_tag`] is one: a resolution is a TOTAL answer,
//! one of three states for every name asked, and it crosses as a value
//! rather than a raise. [`distribution_kind_tag`] is the other, and it
//! is a value discriminant one rung further from a refusal — which of
//! E2's four forms a parameter's annotation is. What all three kinds
//! share is the reason a tag exists at all — a caller branches on the
//! discriminant, prose is not a stable interface — and the reason this
//! file is their home: the exhaustive match is a drift alarm that
//! fires in hosted CI, because this module compiles without Python and
//! the `#[pyclass]` it feeds does not. (A value discriminant may live
//! outside this file where its match needs a type this one does not
//! import — `crate::node_kind` is the standing example — and then its
//! roster is pinned in `src/tests.rs` directly instead.)
//!
//! **Some maps key off neither a kernel refusal nor a kernel value**,
//! because the word is this crate's own decision and no kernel arm
//! stands behind it: [`eval_reason_tag`] over [`EvalReason`],
//! [`validation_refusal_tag`] over [`ValidationRefusal`], and
//! [`unmirrored_select_tag`] over [`UnmirroredSelect`]. Two more key
//! off a binding enum that CARRIES the kernel value — [`stl_refusal_tag`]
//! and [`boundary_edit_tag`] — so the arms with a kernel refusal behind
//! them forward it to its own map and only the binding's own word is
//! minted. Every one of those enums is declared in `crate::errors`,
//! because this file's recogniser admits no `enum`, and its map lives
//! here with the rest.
//!
//! **A map is how a word stops being spellable; a [`STEP_IMPORT_WIREFRAME`]
//! is not.** Reaching a word through an exhaustive `match` means naming
//! a variant, so a raise site cannot invent one and a new arm stops the
//! build until a word is written here. The `pub const` form spells the
//! TEXT once and does nothing about the next literal at the
//! next call site; it is what is left for a word with no enum to hang
//! off, and the one instance says at its own site why it has none.
//!
//! Typed exceptions carry the structured error, never strings. The
//! exception's machine payload is a stable **tag** — a discriminant
//! name a caller can branch on, which no `Display` prose gives it
//! because prose is not a stable interface — and its human message is
//! the kernel error's own `Display`, never a `Debug` dump.
//!
//! A tag is not the whole payload, and the doors are split on that.
//! Most project every arm's fields as attributes beside the tag —
//! `py/readback.rs` and `py/refactor.rs` are the worked examples: one
//! exhaustive `match`, no wildcard arm, every attribute present on
//! every arm and `None` where the arm does not carry it, so `getattr`
//! never raises and a caller never has to branch on `variant` first.
//! The rest cross as tag plus message alone. **#1479 owns that split**
//! — which doors are on which side, and what each unprojected one
//! withholds; this header does not keep a second copy of that census.
//!
//! The matches below are EXHAUSTIVE on purpose. A new kernel variant
//! breaks this build rather than silently arriving in Python as an
//! untagged refusal; that is the drift alarm, and it fires in hosted
//! CI because this module compiles without Python. **One map is the
//! exception**: [`select_refusal_tag`]'s enum is `#[non_exhaustive]`,
//! which forces a wildcard arm and takes the compile-time alarm away
//! with nothing that fires in its place — see that function for what
//! the crossing does instead.
//!
//! **A tag word is scoped to the map that mints it.** Two maps here
//! may speak one word for two unrelated things and neither has to
//! remark on it: `band` is minted by sixteen maps and `escalated` by
//! ten, for refusals with nothing in common but the English word;
//! `join` is a phase of a boolean and a phase of a split op; `empty`
//! is a band with no width and the
//! residual subgroup that no motion satisfies. A caller reads a word
//! off ONE attribute of one type, never off this file, so a
//! coincidence between two attributes is not a collision and pinning
//! every such pair would pin accidents.
//!
//! **The scope of that rule, said plainly.** It was decided over the
//! seven pairs one unit was dispatched at and is asserted over the
//! rest: **dozens of this file's words are minted by two or more
//! maps**, and nobody has read most of them. `work/bind/`'s
//! `sixty-one-tag-words-are-minted-by-two-or-more-maps-and-seven-are-read`
//! carries the undispositioned remainder.
//!
//! **What does need saying is the opposite case**: two maps a caller
//! reads ONE fact from, which must therefore agree word for word.
//! One pair is pinned against each other in `src/tests.rs`, and says
//! which pin holds it: [`edit_error_tag`] with [`snapshot_error_tag`] over the four
//! param-ref words, where both doors raise one fault at one address.
//! **That is not
//! the whole set of pairs that owe a pin**, only the set these maps
//! have been read for: [`ring_contact_tag`], [`census_contact_tag`]
//! and [`stale_declaration_tag`] share contact words by prose alone,
//! and the entity vocabulary has a second Python-visible spelling
//! outside this file — `py::select::EntityKind`'s member names, held
//! against `pncad.pyi` by `tests/test_stubs.py` and against
//! [`entity_id_tag`]'s words by nothing. `work/census/` carries the contact family as a
//! row.
//!
//! **This file is READ as data.** The exhaustive matches guard the
//! existence of a tag; nothing in the compiler guards its VALUE, and
//! the values are the Python-facing contract. `src/tests.rs`'s
//! `read_tag_table` parses this source at test time, and a test that
//! needs a map's word roster reads it from there rather than restating
//! it. The reader ENUMERATES rather than approximates:
//! every top-level line here must be a comment or blank, a `use`
//! item, a `pub fn NAME(..) -> &'static str {` or
//! `pub fn NAME(..) -> Option<&'static str> {` closed by a `}` in
//! column 0, or a `pub const NAME: &str = "..";`, and every match
//! arm's body must be a literal, a nested `match`, a block around one
//! of those, a call to another tag function, or — in the partial maps
//! — a bare `None` or a `Some(..)` around one of the rest. Anything
//! else fails the reader with
//! *I do not understand this* rather than being skipped — so an
//! attribute, a helper, or a cleverer arm added here is a deliberate
//! diff that teaches the reader too, never a silent hole.

use crate::errors::{BoundaryEdit, EvalReason, StlRefusal, UnmirroredSelect, ValidationRefusal};
use pncad::analysis::range::Step as RangeStep;
use pncad::analysis::{
    AnalysisPolicyError, BudgetKind, DifferenceKind, DriveRefusal, McRefusal, MeasureUnavailable,
    ParamBoxError, RangeRefusal, RefusalReason, SeedError, SpanRefusal, Unproven,
};
use pncad::document::{
    AtRestEvidence, AttrKind, BoundEnd, CheckEvidence, ChecksError, Coord, DimensionError,
    Distribution, DistributionFault, DistributionField, EditError, EvalError, FlattenError,
    InlineError, InterfaceCrossing, LeverRefusal, LineMove, LoftFault, Maintenance, MateFault,
    MetaVersionError, NoChartWhy, NodeErrorClass, NodeErrorKind, NodeStanding, Owed, ParseError,
    PersistError, PinRefusal, ProductReadFault, ProgramRefusal, ReachRefusal, RecordedProgramError,
    ResolveFault, SectionIdFault, SketchAxis, SlotId, SnapshotError, SplitError, StepHandleRefusal,
    StepIdFault, StrutFault, StrutIdFault, TargetAxis, Unlocalized, UpdateError,
};
use pncad::document::{LabelFault, PathFault, PathPlace, PathSweepRefusal};
use pncad::geom_core::{BandError, BandField, FrameError, FrameInput};
use pncad::mesh::TessellateError;
use pncad::profile::{
    CornerReason, CornerWindow, NoCornerReason, PathError, PathErrorKind, ProfileError,
    ReplayErrorKind, StructureRefusalKind,
};
use pncad::quantity::FmtQuantityError;
use pncad::select::{
    CrossingSensesShape, DisagreeShape, HitTestError, InterrogateError, JoinShape, MeshPickError,
    NameLookupError, NamingError, NodePickError, ReadbackError, Resolution, ResolveError,
    ResolveIndeterminate, RimShare, SeamSidesShape, SeamVertexShape, UnionNameShape, WayShape,
};
use pncad::step_import::{
    NormalizationKind, PassedOverWhy, PromotedCurveKind, PromotedKind, SingularityFound,
    SnapRelation, StepImportError,
};
use pncad::sweep::blend::{BlendError, UnbuiltEnd, UngrownWhy};
use pncad::sweep::{
    ExtrudeError, LoftError, MatchError, PathSweepError, ProfileRefusal, RevolveError,
    ScrewSweepError, SegmentError, SkinError, TubeError,
};
use pncad::tolerance::{ToleranceEnvError, ToleranceEnvErrorKind};
use pncad::topo::splitting::SplitError as SplitOpError;
use pncad::topo::{
    BooleanErrorKind, CensusContact, CensusSubject, CrossingSideVerdict, DraftError, EntityId,
    JoinRefusal, RingContact, RingPairContact, ShellError, SplitFinishError, StaleDeclaration,
    TransformError, ValidationError,
};
// All three STL refusals are prelude-curated; the module path is the
// spelling this file uses throughout, not a reach past the façade.
use pncad::stl::{BinaryHeaderError, SolidNameError, StlError};
use pncad::workspace::WorkspaceError;

/// The stable tag for a PATHS authoring refusal.
///
/// `PathError` implements `Display`, so the human message is the
/// kernel's own prose and the tag is the branchable discriminant —
/// the [`persist_error_tag`] treatment, not the `Debug`-dump one.
///
/// The FFI spelling is this crate's to own; the DISCRIMINANT is not.
/// It is `PathError::kind`, and this map keys off it — one stable
/// string per kind, over `PathErrorKind`'s arms rather than `..`, so a
/// new kernel refusal stops this build instead of acquiring a silent
/// tag. A kind with no arm behind it is a phantom, and the fix is to
/// delete it kernel-side; minting a tag for one would publish an FFI
/// name no refusal can ever carry.
pub fn path_error_tag(err: &PathError<f64>) -> &'static str {
    match err.kind() {
        PathErrorKind::JunctionTurnWithinTolerance => "junction_turn_within_tolerance",
        PathErrorKind::JunctionCusp => "junction_cusp",
        PathErrorKind::CuspDoublesBackOverLeg => "cusp_doubles_back_over_leg",
        PathErrorKind::SeamTurnWithinTolerance => "seam_turn_within_tolerance",
        PathErrorKind::SeamArrivalOffDirection => "seam_arrival_off_direction",
        PathErrorKind::DepartureOffDirection => "departure_off_direction",
        PathErrorKind::SeamArrivalLeverTooShort => "seam_arrival_lever_too_short",
        PathErrorKind::ContinuationTargetOffRay => "continuation_target_off_ray",
        PathErrorKind::NoCornerForFillet => "no_corner_for_fillet",
        PathErrorKind::NoCornerOfPair => "no_corner_of_pair",
        PathErrorKind::FilletArcFlattenedInStorage => "fillet_arc_flattened_in_storage",
        PathErrorKind::FilletCarrierBelowSceneResolution => "fillet_carrier_below_scene_resolution",
        PathErrorKind::ArcLegOnOpenFillet => "arc_leg_on_open_fillet",
        PathErrorKind::ArcLegOnBoundArrival => "arc_leg_on_bound_arrival",
        PathErrorKind::SeamRetrimsArcFirstSide => "seam_retrims_arc_first_side",
        PathErrorKind::Structure => "guided_structure",
        PathErrorKind::DegenerateArcSpec => "degenerate_arc_spec",
        PathErrorKind::ArcSweepNotShortOfFullTurn => "arc_sweep_not_short_of_full_turn",
        PathErrorKind::NonpositiveLeg => "nonpositive_leg",
        PathErrorKind::CoordinateAtDeparture => "coordinate_at_departure",
        PathErrorKind::CoordinateUnreached => "coordinate_unreached",
        PathErrorKind::NonpositiveFilletRadius => "nonpositive_fillet_radius",
        PathErrorKind::NonpositiveCircleRadius => "nonpositive_circle_radius",
        PathErrorKind::NonpositiveRectangleSide => "nonpositive_rectangle_side",
        PathErrorKind::NonpositiveEllipseSemiAxis => "nonpositive_ellipse_semi_axis",
        PathErrorKind::CircleSplitCount => "circle_split_count",
        PathErrorKind::PolygonTooFewVertices => "polygon_too_few_vertices",
        PathErrorKind::ZeroDirection => "zero_direction",
        PathErrorKind::NonFiniteDirection => "non_finite_direction",
        PathErrorKind::UnderflowedDirection => "underflowed_direction",
        PathErrorKind::ArcViaCollinear => "arc_via_collinear",
        PathErrorKind::DegenerateArcChord => "degenerate_arc_chord",
        PathErrorKind::ArcCenterNotEquidistant => "arc_center_not_equidistant",
        PathErrorKind::DegenerateArcCenter => "degenerate_arc_center",
        PathErrorKind::NonpositiveStretchFactor => "nonpositive_stretch_factor",
        PathErrorKind::DegenerateStretch => "degenerate_stretch",
        PathErrorKind::StretchEndOffEllipse => "stretch_end_off_ellipse",
        PathErrorKind::DegenerateEllipseChord => "degenerate_ellipse_chord",
        PathErrorKind::ClosesWithNothingDrawn => "closes_with_nothing_drawn",
        PathErrorKind::ArcMissesAuthoredPoint => "arc_misses_authored_point",
        PathErrorKind::ArcMissBelowSceneResolution => "arc_miss_below_scene_resolution",
        PathErrorKind::Escalated => "escalated",
        PathErrorKind::Band => "band",
        PathErrorKind::UnderdeterminedLeg => "underdetermined_leg",
        PathErrorKind::OverdeterminedJunction => "overdetermined_junction",
        PathErrorKind::ScheduleDisagrees => "schedule_disagrees",
    }
}

/// The stable tag for ONE entry of a `no_corner_of_pair` envelope —
/// why that derived corner refused.
///
/// The nested-payload treatment, as `recorded_program_error_tag`'s
/// literal arm gives it: the envelope's own tag says which refusal
/// arrived, and the entry's tag says what the corner's story is, so a
/// caller branches on the reason without parsing the sentence. Over
/// `CornerReason`'s arms rather than `..`, so a new one stops this
/// build instead of acquiring a silent tag.
pub fn corner_reason_tag(reason: &CornerReason) -> &'static str {
    match reason {
        CornerReason::OutsideAnchors(window) => match window {
            CornerWindow::BehindIncomingRay => "behind_incoming_ray",
            CornerWindow::BehindArrivalAnchor => "behind_arrival_anchor",
        },
        CornerReason::PointOffTrimmedRun => "point_off_trimmed_run",
        // The constructor door's own vocabulary rides through rather
        // than being flattened: "the radius is too large for this
        // corner" and "every tangent circle touches a leg past this
        // corner" are different situations with different recourses,
        // and the entry carries its own kind.
        CornerReason::NoTangentCircle(reason) => match reason {
            NoCornerReason::OffsetCarriersDisjoint => "offset_carriers_disjoint",
            NoCornerReason::NoCornerSideCandidate => "no_corner_side_candidate",
        },
        CornerReason::AnchorOutsideTrimmedExtent { .. } => "anchor_outside_trimmed_extent",
        CornerReason::EnclosesLegCarrier { .. } => "encloses_leg_carrier",
        CornerReason::CoincidesWithLegCarrier { .. } => "coincides_with_leg_carrier",
        CornerReason::NearHalfTurn { .. } => "near_half_turn",
    }
}

/// The stable tag for a recorded-program lift refusal
/// (`LoopProgram::from_recorded` and its notation-bearing twin), and
/// for the one refusal raised at the WRITING door instead
/// (`RecordedNotation::set_after` against an empty recording). The
/// literal arm carries the expression layer's own tag through rather
/// than flattening it.
///
/// `notation_off_program` flattens its two fields: which step and
/// which argument role the notation named. Nothing is lost that a
/// Python caller could not say for itself — it wrote the entry — and
/// the Rust sentence still names both.
///
/// `notation_before_any_step` is the derived notation door's own
/// refusal, kept apart from `notation_off_program` because the
/// caller named no step for that tag to be about.
///
/// **Both notation words are vocabulary no Python caller can reach
/// today, and this is where that is said.** The binding's only lift
/// is `py::path::loop_program`, which calls
/// `LoopProgram::from_recorded` — the notation-free twin — and no
/// Python door builds a `RecordedNotation` at all, so neither
/// `notation_off_program` nor `notation_before_any_step` can arrive
/// on the wire. They are carried because this map is exhaustive over
/// the enum and a word that appears the day the door does is better
/// than a build break then; they become live the day a Python path
/// builder threads a notation, which is
/// `work/pydoor/path-legs-erase-the-authored-notation-one-layer-down`'s
/// work and not this crate's.
pub fn recorded_program_error_tag(err: &RecordedProgramError) -> &'static str {
    match err {
        RecordedProgramError::Literal(inner) => expr_dimension_error_tag(inner),
        RecordedProgramError::SubdivisionCount(_) => "subdivision_count",
        RecordedProgramError::CarrierInChain => "carrier_in_chain",
        RecordedProgramError::NoStepForVerb(_) => "no_step_for_verb",
        RecordedProgramError::NotationOffProgram { .. } => "notation_off_program",
        RecordedProgramError::NotationBeforeAnyStep { .. } => "notation_before_any_step",
    }
}

/// The stable tag for a selection refusal (the
/// `Evaluation.select_where` door).
///
/// `SelectRefusal` is `#[non_exhaustive]`, so unlike this module's
/// other matches the wildcard arm is FORCED on this crate and the
/// compile-time drift alarm is unavailable. **Nothing replaces it.**
/// `src/tests.rs`'s `select_refusal_tags_are_stable` constructs arms
/// by name and asserts their tags; it cannot construct — and so
/// cannot fail on — an arm the kernel has not shipped yet. What the
/// pin gives is the enumeration the wildcard hides — every arm whose
/// payload it can construct, one assertion each — so an arm added to
/// the kernel is an absence in a list rather than invisible behind
/// the wildcard. The safety property is the crossing itself: an
/// unknown arm refuses typed as `unclassified` (`py/select.rs`),
/// never dropped.
pub fn select_refusal_tag(err: &pncad::select::SelectRefusal) -> &'static str {
    use pncad::select::SelectRefusal as R;
    match err {
        R::InBand { .. } => "in_band",
        R::TiedDisagrees { .. } => "tied_disagrees",
        R::OffsetUnread { .. } => "offset_unread",
        R::LeanUnread { .. } => "lean_unread",
        R::TurnUnread { .. } => "turn_unread",
        R::NoTurnAsked => "no_turn_asked",
        R::Unreadable { .. } => "unreadable",
        R::Frame { .. } => "frame_refused",
        R::NotAPlane { .. } => "not_a_plane",
        R::FaceUnresolved { .. } => "face_unresolved",
        R::NotALength { .. } => "not_a_length",
        R::BadValue(_) => "bad_value",
        R::Band(e) => band_error_tag(e),
        R::Family { .. } => "family",
        R::NoMember { .. } => "no_member",
        R::Unmarked { .. } => "unmarked",
        _ => unmirrored_select_tag(UnmirroredSelect::Refusal),
    }
}

/// The word a selection refusal carries when a `#[non_exhaustive]`
/// kernel enum at that boundary has grown a variant this binding
/// predates ([`UnmirroredSelect`]).
///
/// **One word for both arms, from one place.** Both crossings publish
/// it as `SelectRefusal.reason`, and a caller reads the same fact off
/// either: this binding could not classify the refusal. Spelling it
/// twice is what let the query door's wildcard and the contact-class
/// crossing drift apart with nothing to red on it.
///
/// This map is why the word is spelled once. What it does NOT do is
/// close the class — a third crossing can still write a literal at its
/// own raise site, because `SelectRefusal.reason`'s other words come
/// from [`select_refusal_tag`] over a kernel enum, so there is no type
/// the class could carry that would not be a second spelling of that
/// enum's arms.
pub fn unmirrored_select_tag(which: UnmirroredSelect) -> &'static str {
    match which {
        UnmirroredSelect::Refusal => "unclassified",
    }
}

/// The word the `ValidationError` class carries, over the
/// [`ValidationRefusal`] [`crate::errors::ErrorClass::Validation`]
/// holds.
///
/// Exhaustive over the binding's own enum, so the four door words and
/// the measurement's reason are one list in one place and a raise site
/// cannot spell a fifth: `crate::py::raise_typed` writes the word onto
/// the attribute [`ValidationRefusal::attribute`] names, and a site
/// that has no refusal value cannot name the class at all.
///
/// [`ValidationRefusal::Validate`]'s word is also
/// [`program_refusal_tag`]'s `Validate` arm's, and the two are
/// unrelated — a profile program that failed its own validator against
/// a Python method name. A coincidence, so no pin holds the two maps
/// together.
pub fn validation_refusal_tag(refusal: ValidationRefusal) -> &'static str {
    match refusal {
        ValidationRefusal::Validate => "validate",
        ValidationRefusal::Closed => "validate_closed",
        ValidationRefusal::Geometric => "validate_geometric",
        ValidationRefusal::Pseudomanifold => "validate_pseudomanifold",
        ValidationRefusal::MassProperties => "mass_properties_failed",
    }
}

/// The `ValidationError.measure_refusal` of a measurement door's
/// refusal: which arm of the kernel's `MassPropsError` refused.
pub fn mass_props_error_tag(err: &pncad::topo::MassPropsError) -> &'static str {
    use pncad::topo::MassPropsError as M;
    match err {
        M::Band { .. } => "band",
        M::BaseUncopied { .. } => "base_uncopied",
        M::Face { .. } => "face",
        M::RingOnCurvedFace { .. } => "ring_on_curved_face",
        M::Corrupt { .. } => "corrupt",
        M::NoCarrierEdge { .. } => "no_carrier_edge",
        M::PendingFace { .. } => "pending_face",
        M::NoOutline(_) => "no_outline",
        M::ResolutionFinerThanEps { .. } => "resolution_finer_than_eps",
        M::Budget { .. } => "budget",
        M::EmptyContains => "empty_contains",
        M::NegativeTolerance { .. } => "negative_tolerance",
        M::Poisoned { .. } => "poisoned",
        M::Undetermined { .. } => "undetermined",
        M::Undecided { .. } => "undecided",
    }
}

/// The `EditError.variant` of a refusal the boundary built, over the
/// [`BoundaryEdit`] its raise takes.
///
/// Exhaustive over that enum, so the boundary's set of refusals is
/// closed: another needs a variant there and an arm here before it can
/// be raised. Two arms FORWARD the kernel value whole rather than
/// restating its word, so the delegation is a real one — the whole of each delegate's vocabulary is reachable
/// through this map, because the refusal a caller meets through the
/// other door is the same value.
pub fn boundary_edit_tag(refusal: BoundaryEdit<'_>) -> &'static str {
    match refusal {
        BoundaryEdit::NameSerialize => "name_serialize",
        BoundaryEdit::Pin(refusal) => pin_refusal_tag(refusal),
        BoundaryEdit::ParamName(_) => "param_name_not_an_identifier",
        BoundaryEdit::Label(fault) => label_fault_tag(fault),
        BoundaryEdit::Threads(fault) => thread_table_fault_tag(fault),
    }
}

/// The `EditError.inner_variant` of a refusal the boundary built: the
/// second word the kernel arm behind it publishes at its own door, so a
/// refusal met through either door reads the same two words.
pub fn boundary_edit_inner_tag(refusal: BoundaryEdit<'_>) -> Option<&'static str> {
    match refusal {
        BoundaryEdit::NameSerialize
        | BoundaryEdit::Pin(_)
        | BoundaryEdit::ParamName(_)
        | BoundaryEdit::Label(_)
        | BoundaryEdit::Threads(_) => None,
    }
}

/// The stable tag for what is refused as a table of threads, or as a
/// thread's name.
pub fn thread_table_fault_tag(fault: &pncad::document::ThreadTableFault) -> &'static str {
    use pncad::document::ThreadTableFault;
    match fault {
        ThreadTableFault::Name { .. } => "thread_table_name",
        ThreadTableFault::NoSource => "thread_table_no_source",
        ThreadTableFault::Twice { .. } => "thread_table_twice",
        ThreadTableFault::NotPositive { .. } => "thread_table_not_positive",
    }
}

/// The stable tag for a text refused as a label — which of the label
/// rule's four clauses it broke.
pub fn label_fault_tag(fault: &LabelFault) -> &'static str {
    match fault {
        LabelFault::Blank => "label_blank",
        LabelFault::LineBreak { .. } => "label_line_break",
        LabelFault::Control { .. } => "label_control_character",
        LabelFault::Direction { .. } => "label_direction_control",
    }
}

/// The `StlError.variant` of everything that can refuse a `to_stl_*`
/// call, over the [`StlRefusal`] its raise takes.
///
/// Four arms forward a kernel refusal to its own map; the fifth is
/// the binding's own residue and is the one word this map mints. The
/// export door has a single raise site and it takes a [`StlRefusal`],
/// so every word that reaches `StlError.variant` passes through here.
pub fn stl_refusal_tag(refusal: StlRefusal<'_>) -> &'static str {
    match refusal {
        StlRefusal::Bounds(err) => boundary_failure_tag(err),
        StlRefusal::Write(err) => stl_error_tag(err),
        StlRefusal::Name(err) => solid_name_error_tag(err),
        StlRefusal::Header(err) => binary_header_error_tag(err),
        StlRefusal::NotUtf8(_) => "not_utf8",
    }
}

/// `StepImportError.variant` for a STEP file that parsed to the
/// WIREFRAME arm, which `Evaluation.import_step` does not adopt.
///
/// **A word, not a map, and the difference is the whole of what this
/// buys.** The import SUCCEEDED here: the refusal is that the door has
/// no body to hand back, so the word names an arm of
/// `pncad::step_import::StepImport` rather than one of
/// [`step_import_error_tag`]'s refusals, and it shares that map's
/// namespace without being one of its words. There is no enum the
/// class could carry, because every OTHER word on this attribute is
/// the kernel refusal's — that map is the sole other source of
/// `StepImportError.variant` — and a binding mirror of its arms would
/// be a second spelling of them.
///
/// So this spells the TEXT once and does not close the class: a raise
/// site can still spell a new one. What stands against a third arm of that kernel enum arriving
/// untagged is the compiler — the enum is not `#[non_exhaustive]` and
/// the import door matches it exhaustively — which forces a decision,
/// not a word in this file.
pub const STEP_IMPORT_WIREFRAME: &str = "wireframe";

/// The `measure_refusal` of `MassMeasurement.met()` where the
/// measurement stopped short of its resolution: no kernel refusal, but
/// the typed answer of `topo::MassMeasurement::met`, `topo::Unmet`, a
/// one-field struct whose word this is. Spelled here, beside this
/// file's other constant, for the reason
/// [`STEP_IMPORT_WIREFRAME`] gives.
pub const MEASUREMENT_UNMET: &str = "unmet";

/// The stable tag for a NAMED expression slot — `EditError.slot`, the
/// address a refusal is about.
///
/// A slot is a per-node-type NAME, never an index, so the word is the
/// slot's own identity and not a position: `distance`, `count`,
/// `axis_slide_x`. A line's numbers spell which of them into the word
/// rather than beside it, because the line alone names three slots and a
/// caller branching on it could not tell which expression refused.
///
/// An operand is a slot too (D10): its word is the field's own
/// ([`operand_slot_tag`]), `profile`, `target`, `input`.
///
/// `program`, a constraint's `value_slide` and `value_spin`, and a
/// loft station's
/// `station_slide` and `station_spin` are the arms that stop one level,
/// and they stop for the reason [`profile_error_tag`]'s family does:
/// what is left below them — a profile program's loop index, step
/// index and argument role; a constraint's id; a section's index and a station move's place — holds an
/// integer, and no `&'static str` carries one. A loft's `section` and a union's
/// `member` stop the same way, their position riding the payload's
/// `index`. A loft match's `strut_fraction` stops the same way, short of
/// the strut and the section. The address is in the refusal's prose; the word says which
/// kind of slot it is.
pub fn slot_id_tag(slot: &SlotId) -> &'static str {
    match slot {
        SlotId::AxisLine(at) => match at {
            LineMove::SlideX => "axis_slide_x",
            LineMove::SlideY => "axis_slide_y",
            LineMove::Spin => "axis_spin",
        },
        SlotId::Distance => "distance",
        SlotId::Slide(axis) => match axis {
            SketchAxis::X => "slide_x",
            SketchAxis::Y => "slide_y",
        },
        SlotId::Radius => "radius",
        SlotId::ChamferDistance => "chamfer_distance",
        SlotId::ShellThickness => "shell_thickness",
        SlotId::DraftAngle => "draft_angle",
        SlotId::LeastDraft => "least_draft",
        SlotId::RevolveAngle => "revolve_angle",
        SlotId::TubeMajorRadius => "tube_major_radius",
        SlotId::TubeMinorRadius => "tube_minor_radius",
        SlotId::TubeWindowStart => "tube_window_start",
        SlotId::TubeWindowEnd => "tube_window_end",
        SlotId::TubeWall => "tube_wall",
        SlotId::VDegree => "v_degree",
        SlotId::Heading => "heading",
        SlotId::Climb => "climb",
        SlotId::Turns => "turns",
        SlotId::ScrewLength => "length",
        SlotId::AcrossX => "across_x",
        SlotId::AcrossY => "across_y",
        SlotId::Profile { .. } => "program",
        SlotId::Operand(operand) => operand_slot_tag(operand),
        SlotId::Index { .. } => "index",
        SlotId::LeftOut { .. } => "left_out",
        SlotId::ValueSlide { .. } => "value_slide",
        SlotId::ValueSpin { .. } => "value_spin",
        SlotId::StationSlide { .. } => "station_slide",
        SlotId::StationSpin { .. } => "station_spin",
        SlotId::StrutFraction { .. } => "strut_fraction",
        SlotId::ClearanceBound(BoundEnd::Low) => "clearance_low",
        SlotId::ClearanceBound(BoundEnd::High) => "clearance_high",
        SlotId::Bound => "bound",
    }
}

/// The stable tag for an APPEARANCE attribute's kind — the `kind` an
/// appearance refusal names.
///
/// The attribute's own vocabulary, not the entity's: `EntityKind` says
/// what a name denotes and this says which of the three display
/// attributes a rebind collided on or a clear did not find.
pub fn attr_kind_tag(kind: &AttrKind) -> &'static str {
    match kind {
        AttrKind::Color => "color",
        AttrKind::Label => "label",
        AttrKind::Visibility => "visibility",
    }
}

/// The stable tag for an operand slot — the field a node reads an
/// output through. A loft's section and a union's or an intersect's
/// member are one word each: the position rides the payload's `index`.
/// A subtract's tool is `cut`, not `tool`, which is a split's plane: a
/// word names ONE slot, because [`crate::slot_word::slot_from_word`]
/// reads it back without the node it was refused at.
pub fn operand_slot_tag(slot: &pncad::document::OperandSlot) -> &'static str {
    use pncad::document::OperandSlot as S;
    match slot {
        S::Profile => "profile",
        S::Section(_) => "section",
        S::Path => "path",
        S::Outline => "outline",
        S::Axis => "axis",
        S::AxisLine => "axis_line",
        S::Point { .. } => "point",
        S::Frame => "frame",
        S::Target => "target",
        S::Selection => "selection",
        S::Open => "open",
        S::Walls => "walls",
        S::Neutral => "neutral",
        S::Pull => "pull",
        S::Face => "face",
        S::Traced(_) => "traced",
        S::HoleEdge(_) => "hole_edge",
        S::Side { .. } => "side",
        S::Along { .. } => "along",
        S::About { .. } => "about",
        S::Source => "source",
        S::Measured(..) => "measured",
        S::Cleared(_) => "cleared",
        S::Released => "released",
        S::Leaning => "leaning",
        S::Tool => "tool",
        S::From => "from",
        S::Cut(_) => "cut",
        S::Cuts => "cuts",
        S::Member(_) => "member",
        S::Members => "members",
        S::Input => "input",
        S::Of => "of",
        S::Body => "body",
        S::Plane => "plane",
        S::Space => "target_space",
    }
}

/// The stable tag for why a least draft claim asks nothing
/// (`LeastDraftRefusal`).
pub fn least_draft_refusal_tag(refusal: &pncad::document::LeastDraftRefusal) -> &'static str {
    use pncad::document::LeastDraftRefusal as R;
    match refusal {
        R::NoFaces => "no_faces",
        R::Angle(_) => "angle",
    }
}

/// The stable tag for what is wrong with a line or a point of a profile
/// (`Pose2Fault`).
pub fn pose2_fault_tag(fault: &pncad::document::Pose2Fault) -> &'static str {
    use pncad::document::Pose2Fault as F;
    match fault {
        F::OtherCoordinates { .. } => "other_coordinates",
        F::OwnPiece { .. } => "own_piece",
        F::NoSuchPiece { .. } => "no_such_piece",
        F::Arc { .. } => "arc",
        F::Unminted { .. } => "unminted",
        F::Scalar { .. } => "scalar",
    }
}

/// The stable tag for what is wrong with an admitted node's inputs
/// (`InputFault`).
pub fn input_fault_tag(fault: &pncad::document::InputFault) -> &'static str {
    use pncad::document::InputFault as F;
    match fault {
        F::IndexedFamily => "indexed_family",
        F::IndexRank { .. } => "index_rank",
        F::LeftOutRank { .. } => "left_out_rank",
        F::LeftOutTwice { .. } => "left_out_twice",
        F::SplicedMember { .. } => "spliced_member",
        F::LeftOutRow { .. } => "left_out_row",
    }
}

/// The stable tag for an edit refusal.
///
/// Its variable-kind words are the ones [`snapshot_error_tag`] mints,
/// pinned by `tests::the_edit_and_snapshot_maps_agree_on_the_var_read_words`:
/// the arms they follow carry one convention across the two doors
/// (stated on `editor_core::EditError`), so the words do too.
pub fn edit_error_tag(err: &EditError) -> &'static str {
    match err {
        EditError::UnknownNode { .. } => "unknown_node",
        EditError::ProfileProgramRefused { .. } => "profile_program_refused",
        EditError::UnresolvedInput { .. } => "unresolved_input",
        EditError::WouldCycle { .. } => "would_cycle",
        EditError::ReadsItsReader { .. } => "reads_its_reader",
        EditError::SelectionShape { .. } => "selection_shape",
        EditError::SelectionNameKind { .. } => "selection_name_kind",
        EditError::PoseShape { .. } => "pose_shape",
        EditError::AxisLine { .. } => "axis_line",
        EditError::PointElsewhere { .. } => "point_elsewhere",
        EditError::PointCoordinate { .. } => "point_coordinate",
        EditError::IndexedRead { .. } => "indexed_read",
        EditError::SetMembersOnNonList { .. } => "set_members_on_non_list",
        EditError::SetLoftSectionsOnNonLoft { .. } => "set_loft_sections_on_non_loft",
        EditError::LoftShape { .. } => "loft_shape",
        EditError::LoftSectionsSpelled { .. } => "loft_sections_spelled",
        EditError::SetProgramOnNonProfile { .. } => "set_program_on_non_profile",
        EditError::SetDrawnOnNonProfile { .. } => "set_drawn_on_non_profile",
        EditError::SetShellOpenOnNonShell { .. } => "set_shell_open_on_non_shell",
        EditError::LoftSectionCount { .. } => "loft_section_count",
        EditError::StepIdsRefused { .. } => "step_ids_refused",
        EditError::SectionIdsRefused { .. } => "section_ids_refused",
        EditError::StrutIdsRefused { .. } => "strut_ids_refused",
        // The read doors: a read that resolves to no output, and a node
        // named alone that defines two or nothing. A read of a kind its
        // slot does not admit is `slot_var_kind`, at any slot.
        EditError::OperandUnresolved { .. } => "operand_unresolved",
        EditError::SourceBodyGone { .. } => "source_body_gone",
        EditError::AmbiguousOutput { .. } => "ambiguous_output",
        EditError::DefinesNothing { .. } => "defines_nothing",
        EditError::PickPath { .. } => "pick_path",
        EditError::ProductRead { .. } => "product_read",
        EditError::UnknownSlot { .. } => "unknown_slot",
        EditError::SlotDimensionMismatch { .. } => "slot_dimension_mismatch",
        EditError::StructuralSlotNeedsStructuralEdit { .. } => {
            "structural_slot_needs_structural_edit"
        }
        EditError::NotStructuralSlot { .. } => "not_structural_slot",
        EditError::SlotUnknownVarName { .. } => "slot_unknown_var_name",
        EditError::SlotVarKind { .. } => "slot_var_kind",
        EditError::PayloadUnknownVarName { .. } => "payload_unknown_var_name",
        EditError::PayloadVarKind { .. } => "payload_var_kind",
        EditError::SlotUnresolvedVar { .. } => "slot_unresolved_var",
        EditError::PayloadUnresolvedVar { .. } => "payload_unresolved_var",
        EditError::ConstructionReadsObserved { .. } => "construction_reads_observed",
        EditError::AssertionDimension { .. } => "assertion_dimension",
        EditError::ContinuousVarCannotBeCount { .. } => "continuous_var_cannot_be_count",
        EditError::UnknownVar { .. } => "unknown_var",
        EditError::VarNameTaken { .. } => "var_name_taken",
        EditError::FreshUnheld { .. } => "fresh_unheld",
        EditError::FreshUnreadable { .. } => "fresh_unreadable",
        EditError::TextIdsRefused { .. } => "text_ids_refused",
        EditError::FreshKind { .. } => "fresh_kind",
        EditError::FreshUnread { .. } => "fresh_unread",
        EditError::VarNameUnchanged { .. } => "var_name_unchanged",
        EditError::AnonymousVarUnread { .. } => "anonymous_var_unread",
        EditError::SharedVarNeedsName { .. } => "shared_var_needs_name",
        EditError::ThreadsUnnamed { .. } => "threads_unnamed",
        EditError::DeleteAnonymousVar { .. } => "delete_anonymous_var",
        EditError::VarKindFixed { .. } => "var_kind_fixed",
        EditError::NotAFreeVar { .. } => "not_a_free_var",
        EditError::VarIsAnOutput { .. } => "var_is_an_output",
        EditError::DefinitionCycle { .. } => "definition_cycle",
        EditError::DefinitionTooLarge { .. } => "definition_too_large",
        EditError::DefinitionUnknownVarName { .. } => "definition_unknown_var_name",
        EditError::DefinitionUnresolvedVar { .. } => "definition_unresolved_var",
        EditError::DefinitionVarKind { .. } => "definition_var_kind",
        EditError::VarValueKindMismatch { .. } => "var_value_kind_mismatch",
        EditError::VarCountHasNoUnit { .. } => "var_count_has_no_unit",
        EditError::VarCountHasNoDistribution { .. } => "var_count_has_no_distribution",
        EditError::VarUnitMismatch { .. } => "var_unit_mismatch",
        EditError::PathOffTree { .. } => "path_off_tree",
        EditError::Dimension { .. } => "dimension",
        EditError::DeclareNamesMissingNode { .. } => "declare_names_missing_node",
        EditError::NameStepNeverMinted { .. } => "name_step_never_minted",
        EditError::ReadSiteMissingNode { .. } => "read_site_missing_node",
        EditError::NonFiniteVar { .. } => "non_finite_var",
        EditError::InvalidDistribution { .. } => "invalid_distribution",
        EditError::RebindTargetMissingNode { .. } => "rebind_target_missing_node",
        EditError::RebindUnknownName { .. } => "rebind_unknown_name",
        EditError::RebindKindMismatch { .. } => "rebind_kind_mismatch",
        EditError::RebindIdentity { .. } => "rebind_identity",
        EditError::RebindNoReferences { .. } => "rebind_no_references",
        EditError::WitnessOnNonSketch { .. } => "witness_on_non_sketch",
        EditError::DuplicateWitnessEntry { .. } => "duplicate_witness_entry",
        EditError::TakeOverRepeatsCopy { .. } => "take_over_repeats_copy",
        EditError::TakeOverNotASource { .. } => "take_over_not_a_source",
        EditError::TakeOverSharedSource { .. } => "take_over_shared_source",
        EditError::SourceReaderRefused { .. } => "source_reader_refused",
        EditError::EmptyWitnessBulk => "empty_witness_bulk",
        EditError::NameUnresolvedInEvaluation { .. } => "name_unresolved_in_evaluation",
        EditError::EvaluationOfAnotherDocument { .. } => "evaluation_of_another_document",
        EditError::CountOutdated { .. } => "count_outdated",
        EditError::RebindAppearanceCollision { .. } => "rebind_appearance_collision",
        EditError::AppearanceWrongKind { .. } => "appearance_wrong_kind",
        EditError::AppearanceNamesMissingNode { .. } => "appearance_names_missing_node",
        EditError::AppearanceBodyNotARead { .. } => "appearance_body_not_a_read",
        EditError::AppearanceNotSet { .. } => "appearance_not_set",
        EditError::InvalidTolerance { .. } => "invalid_tolerance",
        EditError::MetaUnversioned { .. } => "meta_unversioned",
        EditError::MetaNonFinite { .. } => "meta_non_finite",
        EditError::MetaNotSet { .. } => "meta_not_set",
        EditError::RebindMetadataCollision { .. } => "rebind_metadata_collision",
        // The world and the bundle doors: the world no edit deletes or
        // writes, a constraint edit aimed at a node that holds no
        // bundle, and a constraint id the bundle does not hold.
        EditError::WorldIsUndeletable { .. } => "world_is_undeletable",
        EditError::ConstraintOnNonPlacement { .. } => "constraint_on_non_placement",
        // Its reads lie in two spaces, decided from the recipe.
        EditError::SpaceMismatch { .. } => "space_mismatch",
        EditError::UnknownConstraint { .. } => "unknown_constraint",
        // An index's own declaration, and a reader of two indices
        // neither within the other (D10 `[repetition]`).
        EditError::Index { .. } => "index",
        EditError::Yields { .. } => "yields",
        EditError::SourceRead { .. } => "source_read",
        EditError::PlacementReadsNoSource { .. } => "placement_reads_no_source",
        EditError::TwoBinders { .. } => "two_binders",
        EditError::PlacementAxis { .. } => "placement_axis",
        EditError::UpdateOnNonInstance { .. } => "update_on_non_instance",
        EditError::PinUnchanged { .. } => "pin_unchanged",
        EditError::LabelUnchanged { .. } => "label_unchanged",
        EditError::BoundShape { .. } => "bound_shape",
        EditError::SeatUnread { .. } => "seat_unread",
        // The solve's own per-mate admission, met at the door: the
        // word is the door's, the fault's word rides `inner_variant`.
        EditError::MateRefused { .. } => "mate_refused",
    }
}

/// The stable Python word for which of E2's four forms a
/// [`Distribution`] is.
///
/// Not a refusal: it is the discriminant of a value a caller HOLDS,
/// and the answer to "what did this parameter declare". snake_case
/// like every other stable word this crate publishes, and
/// deliberately not serde's spelling — the saved text writes the Rust
/// variant identifiers and that belongs to the persistence format's
/// compatibility contract, which may not move a Python word and may
/// not be moved by one.
pub fn distribution_kind_tag(dist: &Distribution) -> &'static str {
    match dist {
        Distribution::Band { .. } => "band",
        Distribution::Uniform { .. } => "uniform",
        Distribution::Normal { .. } => "normal",
        Distribution::TruncatedNormal { .. } => "truncated_normal",
    }
}

/// The stable tag for a broken distribution invariant (ERROR-DESIGN
/// E2) — the fault `Distribution::check` answers with.
///
/// ONE tag per fault, shared by both doors that can carry one: the
/// Python `Distribution` constructor raises it directly, and the edit
/// door's `invalid_distribution` refusal carries the same fault, so a
/// caller reads the same word whichever door refused. `non_finite` is
/// the arm the edit door re-routes to `non_finite_var` — the
/// document layer folds a non-finite offset into the document-wide
/// non-finite class — so the two doors agree on the fault and differ
/// on where the document puts it, which is the kernel's own split and
/// not this file's.
pub fn distribution_fault_tag(fault: &DistributionFault) -> &'static str {
    match fault {
        DistributionFault::NonFinite { .. } => "non_finite",
        DistributionFault::SigmaNotPositive { .. } => "sigma_not_positive",
        DistributionFault::NominalOutsideSupport { .. } => "nominal_outside_support",
    }
}

/// Which FIELD of a distribution a fault is about.
///
/// The Python spelling of `DistributionField`, which crosses as this
/// text on the fault's `field` attribute rather than as a class: a
/// three-word closed set naming struct fields is what a caller
/// compares against, and a class would add a name to import for no
/// question it answers. Word for word the kernel's own `Display`.
pub fn distribution_field_tag(field: &DistributionField) -> &'static str {
    match field {
        DistributionField::Sigma => "sigma",
        DistributionField::Lo => "lo",
        DistributionField::Hi => "hi",
    }
}

/// The stable tag for a mass the analysis lane could not price.
///
/// One arm today, and the tag exists anyway for the reason every tag
/// here does: `band_has_no_measure` is what a caller branches on, and
/// a second arm added kernel-side breaks this match rather than
/// arriving in Python untagged.
pub fn measure_unavailable_tag(err: &MeasureUnavailable) -> &'static str {
    match err {
        MeasureUnavailable::BandHasNoMeasure { .. } => "band_has_no_measure",
    }
}

/// The stable tag for a Monte-Carlo run that produced nothing
/// (ERROR-DESIGN E11.1).
///
/// The band arm DELEGATES to [`measure_unavailable_tag`] rather than
/// spelling a word of its own, because it carries that very refusal:
/// the advisory lane cannot draw from a band for the same reason the
/// mass doors cannot price one, and two words for one fault would let
/// a caller who already branches on `band_has_no_measure` miss it
/// here.
pub fn mc_refusal_tag(refusal: &McRefusal) -> &'static str {
    match refusal {
        McRefusal::BandHasNoMeasure(err) => measure_unavailable_tag(err),
        McRefusal::NoSamples => "no_samples",
        McRefusal::NominalDoesNotBuild { .. } => "nominal_does_not_build",
        McRefusal::Stopped(_) => "stopped",
    }
}

/// The stable tag for a range request that could not be searched
/// (`RangeRefusal.variant`).
///
/// The driver's arm DELEGATES to [`drive_refusal_tag`]: it carries that
/// refusal verbatim, so the word a caller reads is the witness build's
/// own.
pub fn range_refusal_tag(refusal: &RangeRefusal) -> &'static str {
    match refusal {
        RangeRefusal::SeedNotABracket { .. } => "seed_not_a_bracket",
        RangeRefusal::NotAContinuousParam { .. } => "not_a_continuous_param",
        RangeRefusal::ParamIsDefined { .. } => "param_is_defined",
        RangeRefusal::UnknownNode { .. } => "unknown_node",
        RangeRefusal::UnknownSlot { .. } => "unknown_slot",
        RangeRefusal::CountSlot { .. } => "count_slot",
        RangeRefusal::SlotIsDefined { .. } => "slot_is_defined",
        RangeRefusal::Derivation(_) => "derivation",
        RangeRefusal::SeedIsNotTheAnalyzedAxis { .. } => "seed_is_not_the_analyzed_axis",
        RangeRefusal::MoreThanOneAxisVaries { .. } => "more_than_one_axis_varies",
        RangeRefusal::EvaluationOfAnotherDocument(_) => "evaluation_of_another_document",
        RangeRefusal::Drive(refusal) => drive_refusal_tag(refusal),
    }
}

/// The stable tag for why a side of a range is not decided
/// (`NotDecided.reason`): the search's own two, or the driver's reason
/// at the frontier.
pub fn unproven_tag(reason: &Unproven) -> &'static str {
    match reason {
        Unproven::Unfinished { .. } => "unfinished",
        Unproven::Stalled { .. } => "stalled",
        Unproven::Depth { .. } => "budget",
        Unproven::Floor(reason) => refusal_reason_tag(reason),
    }
}

/// The stable tag for a witness build the driver could not take.
pub fn drive_refusal_tag(refusal: &DriveRefusal) -> &'static str {
    match refusal {
        DriveRefusal::WitnessDoesNotBuild { .. } => "witness_does_not_build",
        DriveRefusal::NothingVaries => "nothing_varies",
        DriveRefusal::Stopped(_) => "stopped",
    }
}

/// The stable tag for why an interval is undecided
/// (`NotDecided.reason`): the reason's class. Which budget a `budget`
/// ran out of is [`budget_kind_tag`]'s word, beside it.
pub fn refusal_reason_tag(reason: &RefusalReason) -> &'static str {
    match reason {
        RefusalReason::SliverTerminal { .. } => "sliver_terminal",
        RefusalReason::FlipCrossing { .. } => "flip_crossing",
        RefusalReason::Parted { .. } => "parted",
        RefusalReason::Bifurcation(_) => "bifurcation",
        RefusalReason::Infeasible => "infeasible",
        RefusalReason::ReadsNoVariable(_) => "reads_no_variable",
        RefusalReason::Budget { .. } => "budget",
        RefusalReason::Resolution(_) => "resolution",
    }
}

/// The stable tag for the budget that stopped a refinement
/// (`NotDecided.budget`).
pub fn budget_kind_tag(kind: &BudgetKind) -> &'static str {
    match kind {
        BudgetKind::Depth { .. } => "depth",
        BudgetKind::Leaves { .. } => "leaves",
    }
}

/// The stable tag for what a proven difference is
/// (`ProvenDifferent.kind`).
pub fn difference_kind_tag(kind: &DifferenceKind) -> &'static str {
    match kind {
        DifferenceKind::StandingChange { .. } => "standing_change",
        DifferenceKind::BuildsDifferently => "builds_differently",
    }
}

/// The stable tag for what one step of a range search did
/// (`RangeSearch.step`'s answer).
pub fn range_step_tag(step: &RangeStep) -> &'static str {
    match step {
        RangeStep::Advanced => "advanced",
        RangeStep::Finished => "finished",
        RangeStep::Stopped(_) => "stopped",
    }
}

/// The stable tag for a policy the analysis lane cannot honour.
pub fn analysis_policy_error_tag(err: &AnalysisPolicyError) -> &'static str {
    match err {
        AnalysisPolicyError::QuantileMassOutOfRange { .. } => "quantile_mass_out_of_range",
    }
}

/// The stable tag for a frame-construction refusal
/// (`geom_core::linalg::frame`'s constructors).
///
/// `FrameError` implements `Display`, so the human message is the
/// kernel's own prose and the tag is the branchable discriminant. The
/// degenerate arm tags per INPUT: which direction was unusable is what
/// a caller branches on, and the wrapper arm alone would collapse three
/// distinct refusals into one. The two FORMAT arms tag per input for
/// the same reason, and both stay separate from the degenerate one
/// because the three carry different recourses — a degenerate
/// direction is a coincidence at this tolerance; a non-finite one and
/// an underflowed one are not a coincidence at any, and want scale.
pub fn frame_error_tag(err: &FrameError) -> &'static str {
    match err {
        FrameError::Degenerate { input, .. } => match input {
            FrameInput::Aim => "degenerate_aim",
            FrameInput::RollReference => "degenerate_roll_reference",
            // The mirror normal is the kernel's reflection door's
            // (`topo::Reflection::across`), which no binding reaches: a
            // mirror is `Node.mirror`, its plane a pose.
            FrameInput::MirrorNormal => "degenerate_mirror_normal",
        },
        FrameError::NonFiniteLength { input } => match input {
            FrameInput::Aim => "non_finite_aim",
            FrameInput::RollReference => "non_finite_roll_reference",
            FrameInput::MirrorNormal => "non_finite_mirror_normal",
        },
        FrameError::UnderflowedLength { input } => match input {
            FrameInput::Aim => "underflowed_aim",
            FrameInput::RollReference => "underflowed_roll_reference",
            FrameInput::MirrorNormal => "underflowed_mirror_normal",
        },
        FrameError::Band(_) => "band",
    }
}

/// The stable tag for WHICH band threshold a
/// `BandError::InvalidValue` is about.
///
/// The kernel's `BandField` has a `name()` of its own for messages;
/// this is the FFI spelling, which is this crate's to own, and it is
/// word for word that one.
pub fn band_field_tag(field: &BandField) -> &'static str {
    match field {
        BandField::Zero => "zero",
        BandField::Escalate => "escalate",
    }
}

/// The stable tag for a node's evaluation refusal: one word per
/// [`NodeErrorClass`], so the word is read off the class a refusal
/// projects to and never off its payload.
///
/// Where a class splits an arm on a value its payload carries, the word
/// is that value's own word at every other door that publishes it, by
/// delegation: the instantiation seam's classes read
/// [`resolve_fault_tag`], whose fieldless fault a class names; and
/// [`mate_fault_tag`] reads the words written here, through the class
/// its fault projects to, because a class cannot name a fault that
/// carries a payload.
pub fn node_error_tag(class: NodeErrorClass) -> &'static str {
    use NodeErrorClass as C;
    match class {
        C::Expr => "expr",
        C::Profile => "profile",
        C::RepeatedProfile => "repeated_profile",
        C::ProfileReplay => "profile_replay",
        C::ProfileLaneReplay => "profile_lane_replay",
        C::Trace => "trace",
        C::FaceLoop => "face_loop",
        C::Extrude => "extrude",
        C::Revolve => "revolve",
        // ONE tag for both tube kinds, matching every other op on
        // this map (`revolve` covers ten `RevolveError` arms the
        // same way): the tag names the OP that refused, and the
        // refusal is already attributed to a node whose kind says
        // solid or hollow. Per-arm tags would be worth having, but
        // for every op at once — not for the one op whose unit
        // happened to be written last.
        C::Tube => "tube",
        C::Split => "split",
        C::ContactCarry => "contact_carry",
        // The two blends share one kernel error type, so the class
        // splits on the VERB the node is: a chamfer's refusal must not
        // reach Python calling itself a fillet's.
        C::Fillet => "fillet",
        C::Chamfer => "chamfer",
        C::Boolean => "boolean",
        C::Transform => "transform",
        C::Mirror => "mirror",
        C::Motion => "motion",
        C::Skin => "skin",
        C::Loft => "loft",
        C::PathSweep => "path_sweep",
        C::ScrewSweep => "screw_sweep",
        C::MissingInput => "missing_input",
        C::MeasureRefUnreadable => "measure_ref_unreadable",
        C::MeasureUnsupported => "measure_unsupported",
        C::MeasureNotParallel => "measure_not_parallel",
        C::MeasureNonFinite => "measure_non_finite",
        C::PayloadExpr => "payload_expr",
        C::AssertionDimension => "assertion_dimension",
        C::ToleranceConflict => "tolerance_conflict",
        // Its own tag rather than the ε conflict's: both refuse every
        // node for a whole-run reason, but the recourses are different
        // — one is "replay in a process whose ε matches", the other is
        // "ask for the box at a scalar that can carry it".
        C::ParamBox => "param_box",
        // The box arm's twin, and its own tag for the same reason: the
        // recourse is "evaluate at a dual scalar, or drop the seed" (or
        // seed a free length, angle or scalar variable), not the box's.
        C::Seed => "seed",
        C::RecordRefused => "record_refused",
        C::RecordMispaired => "record_mispaired",
        C::WrongOperand => "wrong_operand",
        // A pick of one piece of a copy: a path naming no piece, and
        // a read at the piece's other shape.
        C::NoSuchPiece => "no_such_piece",
        C::PieceShape => "piece_shape",
        // An operand reads a variable its operation no longer defines:
        // the delete that removed it reported the strand.
        C::UnresolvedRead => "unresolved_read",
        // A revolve's line runs along a piece no profile draws.
        C::AxisPiece => "axis_piece",
        C::LoftStrut => "loft_strut",
        // A selection a node reads: a name the ladder refused.
        C::SelectResolve => "select_resolve",
        C::EmptyOperand => "empty_operand",
        C::NotFinished => "not_finished",
        // A door that moved a body stood it past the session box: which
        // door, so a caller knows what to edit.
        C::PastSessionBoxPlacement => "past_session_box_placement",
        C::PastSessionBoxProfileFrame => "past_session_box_profile_frame",
        C::PastSessionBoxLift => "past_session_box_lift",
        C::PastSessionBoxReflection => "past_session_box_reflection",
        C::PastSessionBoxComputingFrame => "past_session_box_computing_frame",
        C::UnfinishedLeaf => "unfinished_leaf",
        C::DegenerateDirection => "degenerate_direction",
        C::NonFiniteDirection => "non_finite_direction",
        C::UnderflowedDirection => "underflowed_direction",
        C::Band => "band",
        C::MissingSlot => "missing_slot",
        C::Escalated => "escalated",
        C::PoseRead => "pose_read",
        C::PoseDegenerate => "pose_degenerate",
        C::PoseScalar => "pose_scalar",
        C::CountOutOfRange => "count_out_of_range",
        // Repetition (D10 `[repetition]`): a read outside a family's
        // members, a member that refused, two indices one reader cannot
        // order, and an index whose count did not evaluate or evaluated
        // outside the counts an index holds.
        C::MemberOutOfRange => "member_out_of_range",
        C::MemberLeftOut => "member_left_out",
        C::MemberRefused => "member_refused",
        C::TwoBinders => "two_binders",
        C::YieldsNothing => "yields_nothing",
        C::IndexCount => "index_count",
        C::IndexCountOutOfRange => "index_count_out_of_range",
        C::UnschedulableCycle => "unschedulable_cycle",
        C::Naming => "naming",
        C::FoldStep => "fold_step",
        // The shell: ONE tag for the op's refusal family (the
        // `revolve`/`tube` treatment — the kernel's `ShellError` arms
        // are prose in the message), and the lane refusal.
        C::Shell => "shell",
        C::ShellLaneUnsupported => "shell_lane_unsupported",
        // The draft, as the shell.
        C::Draft => "draft",
        C::DraftLaneUnsupported => "draft_lane_unsupported",
        // A least draft claim that asks nothing.
        C::LeastDraft => "least_draft",
        // A read of a half of a split whose target is a family.
        C::WitnessBifurcation => "witness_bifurcation",
        // The seam faults stay separable at the tag level:
        // "the pin does not hold" and "the tolerances disagree" are
        // different recourses, so they are different tags — the
        // seam's own words, which `inline` speaks too.
        C::PartNoResolver => "part_no_resolver",
        C::PartNotHeld => resolve_fault_tag(&ResolveFault::NotHeld),
        C::PartEpsilonSeam => resolve_fault_tag(&ResolveFault::EpsilonSeam),
        C::PartUnresolved => resolve_fault_tag(&ResolveFault::Unresolved),
        C::PartProductFailed => "part_product_failed",
        C::PartProductPoisoned => "part_product_poisoned",
        C::PartProductFailureUnrecorded => "part_product_failure_unrecorded",
        C::PartProduct => "part_product",
        C::PartReferenceCycle => "part_reference_cycle",
        C::PartDepthExceeded => "part_depth_exceeded",
        C::PartNotEntered => "part_not_entered",
        // The mate solve's refusals tag per FAULT, the way
        // the part faults above do — an overconstrained bundle, a lever
        // that cannot be formed and a pose that did not evaluate carry
        // different recourses, so a caller
        // branches on which one fired, not on "a mate failed".
        C::MatePosesOfAnotherDocument => "mate_poses_of_another_document",
        C::MateOverconstrained => "mate_overconstrained",
        C::MateUnpinned => "mate_unpinned",
        C::MateNotOnTheCopy => "mate_not_on_the_copy",
        C::MateNotTheDatumsOwn => "mate_not_the_datums_own",
        C::MateUnleverable => "mate_unleverable",
        C::MateKindsDiffer => "mate_kinds_differ",
        C::MateSideUnevaluated => "mate_side_unevaluated",
        C::MateNoChart => "mate_no_chart",
        C::MateBackwards => "mate_backwards",
        C::MateUnoriented => "mate_unoriented",
        C::MateReversed => "mate_reversed",
        C::CrossingUnverified => "crossing_unverified",
        // A node reading two spaces: its reads, or a placement's mate
        // outside its target.
        C::SpaceMismatch => "space_mismatch",
    }
}

/// The stable tag for the ARM of the kernel refusal a node error
/// carries — `EvaluationError.inner_kind`, beside
/// [`node_error_tag`]'s `kind`.
///
/// **Two words because there are two enums.** `kind` is the CARRIER's
/// discriminant: which door refused, fixed by the node's kind before
/// any payload is read. This one is the payload's own, and it exists
/// only once the carrier has said which enum it holds. Projecting each
/// where it lives is why the second word is a second ATTRIBUTE rather
/// than a finer spelling of the first: folding the two into one
/// vocabulary would move every shipped `kind` value and leave a
/// caller splitting words by prefix to get back the question it
/// started with.
///
/// `None` on an arm whose refusal has no arms of its own — a payload
/// of numbers, ids, roles or nothing at all. Three further shapes read
/// as `None` and each is a decision, not an omission:
///
/// * an arm whose payload enum is a VALUE and not a refusal (a split
///   half, an entity kind, a carrier kind, a verb): the second word
///   answers "which fault", and what a value-valued field answers is
///   the payload question, whose home is an attribute of its own;
/// * an arm whose own tag is ALREADY the payload's — `Mate` and `Part`
///   split into one [`NodeErrorClass`] per fault, worded as
///   [`mate_fault_tag`] and [`resolve_fault_tag`] word it, so the fine
///   word is on the wire under the carrier's name and moving it here
///   would move a shipped `kind` value;
/// * `WitnessBifurcation`, whose payload is the branch solver's
///   telemetry record: the arm is not constructed before the M6
///   solver, and the façade curates the record's discriminant
///   interior, so there is nothing to name and nothing that could
///   carry it.
///
/// Exhaustive like every map here, and the delegations are one level:
/// an inner enum whose own arm carries a third discriminant gives that
/// arm's word, never the third's.
pub fn node_inner_kind_tag(kind: &NodeErrorKind) -> Option<&'static str> {
    match kind {
        NodeErrorKind::Expr { source, .. } => Some(eval_error_tag(source)),
        NodeErrorKind::Profile(inner) => Some(profile_error_tag(inner)),
        NodeErrorKind::RepeatedProfile { error, .. } => Some(profile_error_tag(error)),
        NodeErrorKind::ProfileReplay { error, .. } => Some(replay_error_tag(&error.kind)),
        // The lane's own geometry refusing carries no record, and
        // `None` says so rather than naming a decision nothing
        // consumed.
        NodeErrorKind::ProfileLaneReplay { structure, .. } => match structure {
            Some(refusal) => Some(structure_refusal_tag(&refusal.kind)),
            None => None,
        },
        NodeErrorKind::Trace(refusal) => Some(trace_step_fault_tag(&refusal.fault)),
        NodeErrorKind::FaceLoop(refusal) => Some(face_loop_fault_tag(&refusal.fault)),
        NodeErrorKind::Extrude(inner) => Some(extrude_error_tag(inner)),
        NodeErrorKind::Revolve(inner) => Some(revolve_error_tag(inner)),
        NodeErrorKind::Tube(inner) => Some(tube_error_tag(inner)),
        NodeErrorKind::Split(inner) => Some(split_op_error_tag(inner)),
        NodeErrorKind::ContactCarry { .. } => None,
        NodeErrorKind::Blend { error, .. } => Some(blend_error_tag(error)),
        NodeErrorKind::Boolean { error: inner, .. } => Some(boolean_error_tag(inner.kind())),
        NodeErrorKind::Transform(inner) | NodeErrorKind::Mirror(inner) => {
            Some(transform_error_tag(inner))
        }
        NodeErrorKind::Motion(inner) => Some(rigid_motion_error_tag(inner)),
        NodeErrorKind::Skin { error, .. } => Some(skin_error_tag(error)),
        NodeErrorKind::Loft(inner) => Some(loft_error_tag(inner)),
        NodeErrorKind::PathSweep(inner) => Some(path_sweep_refusal_tag(inner)),
        NodeErrorKind::ScrewSweep(inner) => Some(screw_sweep_error_tag(&inner.source)),
        NodeErrorKind::MissingInput { .. } => None,
        NodeErrorKind::ToleranceConflict { .. } => None,
        NodeErrorKind::ParamBox { source } => Some(param_box_error_tag(source)),
        NodeErrorKind::Seed { source } => Some(seed_error_tag(source)),
        NodeErrorKind::RecordRefused | NodeErrorKind::RecordMispaired(_) => None,
        NodeErrorKind::WrongOperand { .. } => None,
        NodeErrorKind::NoSuchPiece { .. } => None,
        NodeErrorKind::PieceShape { .. } => None,
        NodeErrorKind::UnresolvedRead { .. } => None,
        NodeErrorKind::AxisPiece { .. } => None,
        NodeErrorKind::LoftStrut { fault, .. } => Some(strut_fault_tag(fault)),
        NodeErrorKind::SelectResolve { error, .. } => Some(resolve_error_tag(error)),
        NodeErrorKind::EmptyOperand { .. } => None,
        NodeErrorKind::NotFinished { .. } => None,
        // Which door stood it is the class; the finding crosses in the
        // message.
        NodeErrorKind::PastSessionBox { .. } => None,
        NodeErrorKind::UnfinishedLeaf { .. } => None,
        NodeErrorKind::MemberOutOfRange { .. } => None,
        NodeErrorKind::MemberLeftOut { .. } => None,
        // The member's own refusal crosses in the message.
        NodeErrorKind::MemberRefused { .. } => None,
        NodeErrorKind::TwoBinders { .. } => None,
        NodeErrorKind::YieldsNothing { .. } => None,
        NodeErrorKind::IndexCount { source, .. } => Some(eval_error_tag(source)),
        NodeErrorKind::IndexCountOutOfRange { .. } => None,
        NodeErrorKind::DegenerateDirection { .. } => None,
        NodeErrorKind::NonFiniteDirection { .. } => None,
        NodeErrorKind::UnderflowedDirection { .. } => None,
        NodeErrorKind::Band(inner) => Some(band_error_tag(inner)),
        NodeErrorKind::MissingSlot { .. } => None,
        // The escalation's payload is a MARGIN and a band, not an arm;
        // the predicate that escalated is a name the kernel mints and
        // the message carries.
        NodeErrorKind::Escalated { .. }
        | NodeErrorKind::MeasureEscalated { .. }
        | NodeErrorKind::PlacementAxisEscalated { .. }
        | NodeErrorKind::PoseDirectionEscalated { .. } => None,
        NodeErrorKind::PoseRead { fault, .. } => Some(pose_read_fault_tag(fault)),
        NodeErrorKind::PoseDegenerate { construction } => Some(match construction {
            pncad::document::pose::PoseConstruction::Through => "through",
            pncad::document::pose::PoseConstruction::Cut { .. } => "cut",
            pncad::document::pose::PoseConstruction::Chart => "chart",
            pncad::document::pose::PoseConstruction::FaceChartBackwards { .. } => {
                "face_chart_backwards"
            }
            pncad::document::pose::PoseConstruction::FaceChartUnleverable { .. } => {
                "face_chart_unleverable"
            }
            pncad::document::pose::PoseConstruction::FaceChartUnseated => "face_chart_unseated",
        }),
        NodeErrorKind::PoseScalar { .. } => None,
        NodeErrorKind::CountOutOfRange { .. } => None,
        NodeErrorKind::UnschedulableCycle => None,
        NodeErrorKind::Naming(inner) => Some(naming_error_tag(inner)),
        // The step's own refusal crosses in the message.
        NodeErrorKind::FoldStep { .. } => None,
        NodeErrorKind::Shell { error, .. } => Some(shell_error_tag(error)),
        NodeErrorKind::ShellLaneUnsupported { .. } => None,
        NodeErrorKind::Draft { error, .. } => Some(draft_error_tag(error)),
        NodeErrorKind::DraftLaneUnsupported { .. } => None,
        NodeErrorKind::LeastDraft { error } => Some(least_draft_refusal_tag(error)),
        NodeErrorKind::WitnessBifurcation(_) => None,
        NodeErrorKind::Part { .. } => None,
        NodeErrorKind::Mate(_) => None,
        NodeErrorKind::CrossingUnverified { .. } => None,
        // The two spaces are values, the payload question.
        NodeErrorKind::SpaceMismatch { .. } => None,
        NodeErrorKind::MeasureRefUnreadable { error, .. } => Some(interrogate_error_tag(error)),
        NodeErrorKind::MeasureNonFinite { source } => Some(eval_error_tag(source)),
        NodeErrorKind::MeasureNotParallel { .. } => None,
        // The unsupported pair names two carrier CLASSES as text the
        // kernel mints; neither is an arm of an enum this file can
        // match, so the pair stays in the prose it is already in.
        NodeErrorKind::MeasureUnsupported(_) => None,
        NodeErrorKind::PayloadExpr { source, .. } => Some(eval_error_tag(source)),
        NodeErrorKind::AssertionDimension { .. } => None,
    }
}

/// The stable tag for the ARM of the refusal an edit error carries —
/// `EditError.inner_variant`, beside [`edit_error_tag`]'s `variant`.
///
/// [`node_inner_kind_tag`]'s rule at the other carrier, and the same
/// `None`: an arm with no inner refusal.
pub fn edit_inner_variant_tag(err: &EditError) -> Option<&'static str> {
    match err {
        EditError::ProfileProgramRefused { refusal, .. } => Some(program_refusal_tag(refusal)),
        EditError::Dimension(inner) => Some(expr_dimension_error_tag(inner)),
        EditError::InvalidDistribution { fault, .. } => Some(distribution_fault_tag(fault)),
        // The direction door's refusal is a whole `NodeErrorKind`, so
        // its arm is the same vocabulary `EvaluationError.kind` speaks.
        EditError::PlacementAxis { error } => Some(node_error_tag(error.kind().class())),
        // The metadata arm's refusal is a SHAPE refusal, so its word
        // says which of the three ways the D7 producer convention was
        // broken rather than which door broke it.
        EditError::MetaUnversioned { error, .. } => Some(meta_version_error_tag(error)),
        // The admission's refusal IS the solve's fault about the mate,
        // so its word is the fault's — the recourse a caller branches
        // on is the mate fault's own.
        EditError::MateRefused { fault, .. } => Some(mate_fault_tag(fault)),
        EditError::UnknownNode { .. } => None,
        EditError::UnresolvedInput { .. } => None,
        EditError::WouldCycle { .. } => None,
        EditError::ReadsItsReader { .. } => None,
        EditError::SelectionShape { fault, .. } => Some(selection_fault_tag(fault)),
        EditError::SelectionNameKind { .. } => None,
        EditError::PoseShape { fault, .. } => Some(pose_fault_tag(fault)),
        EditError::AxisLine { fault, .. } => Some(pose2_fault_tag(fault)),
        EditError::IndexedRead { fault, .. } => Some(input_fault_tag(fault)),
        EditError::SetMembersOnNonList { .. } => None,
        EditError::SetLoftSectionsOnNonLoft { .. } => None,
        // What is wrong with the loft is the arm.
        EditError::LoftShape { fault, .. } => Some(loft_fault_tag(fault)),
        EditError::LoftSectionsSpelled { .. } => None,
        EditError::SetProgramOnNonProfile { .. } => None,
        EditError::SetDrawnOnNonProfile { .. } => None,
        EditError::SetShellOpenOnNonShell { .. } => None,
        EditError::LoftSectionCount { .. } => None,
        // What is wrong with the ids is the arm.
        EditError::StepIdsRefused { fault, .. } => Some(step_id_fault_tag(fault)),
        EditError::SectionIdsRefused { fault, .. } => Some(section_id_fault_tag(fault)),
        EditError::StrutIdsRefused { fault, .. } => Some(strut_id_fault_tag(fault)),
        EditError::OperandUnresolved { .. } => None,
        EditError::SourceBodyGone { .. } => None,
        EditError::AmbiguousOutput { .. } => None,
        EditError::DefinesNothing { .. } => None,
        EditError::PickPath { .. } => None,
        // Why the read is no product is the arm.
        EditError::ProductRead { fault, .. } => Some(product_read_fault_tag(fault)),
        EditError::UnknownSlot { .. } => None,
        EditError::SlotDimensionMismatch { .. } => None,
        EditError::StructuralSlotNeedsStructuralEdit { .. } => None,
        EditError::NotStructuralSlot { .. } => None,
        EditError::SlotUnknownVarName { .. } => None,
        EditError::PayloadUnknownVarName { .. } => None,
        EditError::PayloadVarKind { .. } => None,
        EditError::ConstructionReadsObserved { .. } => None,
        EditError::AssertionDimension { .. } => None,
        EditError::SlotVarKind { .. } => None,
        EditError::ContinuousVarCannotBeCount { .. } => None,
        EditError::UnknownVar { .. } => None,
        EditError::VarNameTaken { .. } => None,
        EditError::FreshUnheld { .. } => None,
        EditError::FreshKind { .. } => None,
        EditError::FreshUnread { .. } => None,
        EditError::FreshUnreadable { .. } => None,
        EditError::TextIdsRefused { fault, .. } => Some(match fault {
            pncad::document::TextIdFault::Count { .. } => "count",
            pncad::document::TextIdFault::NotThisTexts { .. } => "not_this_texts",
            pncad::document::TextIdFault::Repeated { .. } => "repeated",
        }),
        EditError::SlotUnresolvedVar { .. } => None,
        EditError::PayloadUnresolvedVar { .. } => None,
        EditError::VarNameUnchanged { .. } => None,
        EditError::AnonymousVarUnread { .. } => None,
        EditError::SharedVarNeedsName { .. } => None,
        EditError::ThreadsUnnamed { .. } => None,
        EditError::DeleteAnonymousVar { .. } => None,
        EditError::VarKindFixed { .. } => None,
        EditError::NotAFreeVar { .. } => None,
        EditError::VarIsAnOutput { .. } => None,
        EditError::DefinitionCycle { .. } => None,
        EditError::DefinitionTooLarge { .. } => None,
        EditError::DefinitionUnknownVarName { .. } => None,
        EditError::DefinitionUnresolvedVar { .. } => None,
        EditError::PointElsewhere { .. } => None,
        EditError::PointCoordinate { .. } => None,
        EditError::DefinitionVarKind { .. } => None,
        EditError::VarValueKindMismatch { .. } => None,
        EditError::VarCountHasNoUnit { .. } => None,
        EditError::VarCountHasNoDistribution { .. } => None,
        EditError::VarUnitMismatch { .. } => None,
        EditError::PathOffTree { .. } => None,
        EditError::DeclareNamesMissingNode { .. } => None,
        EditError::NameStepNeverMinted { .. } => None,
        EditError::ReadSiteMissingNode { .. } => None,
        EditError::NonFiniteVar { .. } => None,
        EditError::RebindTargetMissingNode { .. } => None,
        EditError::RebindUnknownName { .. } => None,
        EditError::RebindKindMismatch { .. } => None,
        EditError::RebindIdentity { .. } => None,
        EditError::RebindNoReferences { .. } => None,
        EditError::WitnessOnNonSketch { .. } => None,
        EditError::DuplicateWitnessEntry { .. } => None,
        EditError::TakeOverRepeatsCopy { .. } => None,
        EditError::TakeOverNotASource { .. } => None,
        EditError::TakeOverSharedSource { .. } => None,
        EditError::SourceReaderRefused { .. } => None,
        EditError::EmptyWitnessBulk => None,
        EditError::NameUnresolvedInEvaluation { .. } => None,
        EditError::EvaluationOfAnotherDocument { .. } => None,
        EditError::CountOutdated { .. } => None,
        EditError::RebindAppearanceCollision { .. } => None,
        EditError::AppearanceWrongKind { .. } => None,
        EditError::AppearanceNamesMissingNode { .. } => None,
        EditError::AppearanceBodyNotARead { .. } => None,
        EditError::AppearanceNotSet { .. } => None,
        EditError::InvalidTolerance { .. } => None,
        EditError::MetaNonFinite { .. } => None,
        EditError::MetaNotSet { .. } => None,
        EditError::RebindMetadataCollision { .. } => None,
        EditError::WorldIsUndeletable { .. } => None,
        EditError::ConstraintOnNonPlacement { .. } => None,
        EditError::SpaceMismatch { .. } => None,
        EditError::UnknownConstraint { .. } => None,
        EditError::Index { fault, .. } => Some(match fault {
            pncad::document::IndexFault::CountNotCount { .. } => "count_not_count",
            pncad::document::IndexFault::AfterNoIndex => "after_no_index",
            pncad::document::IndexFault::AfterTaken { .. } => "after_taken",
        }),
        EditError::Yields { fault, .. } => Some(match fault {
            pncad::document::YieldsFault::NotABinder => "not_a_binder",
            pncad::document::YieldsFault::Index { .. } => "yield_is_index",
            pncad::document::YieldsFault::Twice { .. } => "yield_twice",
            pncad::document::YieldsFault::Elsewhere { .. } => "yield_elsewhere",
            pncad::document::YieldsFault::Nothing => "no_yields",
            pncad::document::YieldsFault::Outside { .. } => "yield_outside",
        }),
        EditError::SourceRead { fault, .. } => Some(match fault {
            pncad::document::SourceFault::Unresolved { .. } => "unresolved",
            pncad::document::SourceFault::WrittenInPlace => "written_in_place",
            pncad::document::SourceFault::Kind { .. } => "kind",
            pncad::document::SourceFault::IndexNotCount { .. } => "index_not_count",
            pncad::document::SourceFault::IndexRank { .. } => "index_rank",
        }),
        EditError::PlacementReadsNoSource { .. } => None,
        EditError::TwoBinders { .. } => None,
        EditError::UpdateOnNonInstance { .. } => None,
        EditError::PinUnchanged { .. } => None,
        EditError::LabelUnchanged { .. } => None,
        EditError::SeatUnread { .. } => None,
        EditError::BoundShape { fault, .. } => Some(match fault {
            pncad::document::BoundShapeFault::NotAnAssertion => "not_an_assertion",
            pncad::document::BoundShapeFault::BandOverValue => "band_over_value",
            pncad::document::BoundShapeFault::OneShape => "one_shape",
            pncad::document::BoundShapeFault::Unchanged { .. } => "unchanged",
        }),
    }
}

/// The stable tag for a stored metadata value that breaks the D7
/// producer convention — the inner arm of
/// [`EditError::MetaUnversioned`].
///
/// The convention is structural: a map carrying an integer `"v"`
/// field. Its three refusals are three different repairs — wrap the
/// value in a map, add the version, or make the version an integer —
/// and the carrier's own word says only that the convention was
/// broken.
pub fn meta_version_error_tag(err: &MetaVersionError) -> &'static str {
    match err {
        MetaVersionError::NotAMap => "not_a_map",
        MetaVersionError::MissingVersion => "missing_version",
        MetaVersionError::VersionNotInt => "version_not_int",
    }
}

/// The stable tag for a PROFILE validation refusal — the inner arm of
/// [`NodeErrorKind::Profile`], and of a loft's section validation.
///
/// One level, like every map in this group: `band` and `structure`
/// name the arm that refused, and the band's field or the decision it
/// could not honour is a rung further down that this word does not
/// reach for.
pub fn profile_error_tag(err: &ProfileError) -> &'static str {
    match err {
        ProfileError::Band(_) => "band",
        ProfileError::PlaneNotFinite => "plane_not_finite",
        ProfileError::EmptyLoop { .. } => "empty_loop",
        ProfileError::DegenerateSegment(_) => "degenerate_segment",
        ProfileError::NearFullArc(_) => "near_full_arc",
        ProfileError::ArcPastRoundingReach { .. } => "arc_past_rounding_reach",
        ProfileError::InconsistentArc { .. } => "inconsistent_arc",
        ProfileError::ArcBelowSceneResolution { .. } => "arc_below_scene_resolution",
        ProfileError::InconsistentEllipse { .. } => "inconsistent_ellipse",
        ProfileError::EllipseBelowSceneResolution { .. } => "ellipse_below_scene_resolution",
        ProfileError::MeetingUndecided { .. } => "meeting_undecided",
        ProfileError::MeetingUnread { .. } => "meeting_unread",
        ProfileError::EllipseContainmentUnbuilt { .. } => "ellipse_containment_unbuilt",
        ProfileError::NonSimple { .. } => "non_simple",
        ProfileError::TangentialContact { .. } => "tangential_contact",
        ProfileError::TangentJointOutOfRange { .. } => "tangent_joint_out_of_range",
        ProfileError::TangentJointOnFullTurn { .. } => "tangent_joint_on_full_turn",
        ProfileError::TangencyContradicted { .. } => "tangency_contradicted",
        ProfileError::SliverLoop { .. } => "sliver_loop",
        ProfileError::NestingContradicted { .. } => "nesting_contradicted",
        ProfileError::RayCastingExhausted { .. } => "ray_casting_exhausted",
        ProfileError::Escalated { .. } => "escalated",
        ProfileError::Structure(_) => "structure",
    }
}

/// The stable tag for a profile program's REPLAY refusal — the two
/// classes PROFILES-V2 §V1 deliberately keeps apart.
///
/// Keyed off `ReplayError::kind`, the [`path_error_tag`] treatment:
/// the step index is the payload's and rides in the prose, the class
/// is the discriminant. `path` says the chain is well-typed and the
/// geometry refused; the geometry's own word is
/// [`path_error_tag`]'s, one level down.
pub fn replay_error_tag(kind: &ReplayErrorKind<f64>) -> &'static str {
    match kind {
        ReplayErrorKind::Transition { .. } => "transition",
        ReplayErrorKind::Path(_) => "path",
    }
}

/// The stable tag for a guided pass's refusal to honour a consumed
/// decision — `StructureRefusal::kind`.
///
/// Two arms and they are two different situations: the decision could
/// not be DECIDED at this binding (narrow the parameter box), or it
/// was decided the other way (this binding leaves the elaborated
/// structure).
pub fn structure_refusal_tag(kind: &StructureRefusalKind) -> &'static str {
    match kind {
        StructureRefusalKind::Indeterminate { .. } => "indeterminate",
        StructureRefusalKind::Flipped { .. } => "flipped",
    }
}

/// The stable tag for the EXTRUDE op's refusal — the inner arm of
/// [`NodeErrorKind::Extrude`].
pub fn extrude_error_tag(err: &ExtrudeError) -> &'static str {
    match err {
        ExtrudeError::Band(_) => "band",
        ExtrudeError::EmptyProfile => "empty_profile",
        ExtrudeError::EllipseUnbuilt { .. } => "ellipse_unbuilt",
        ExtrudeError::DegenerateExtrusion => "degenerate_extrusion",
        ExtrudeError::NegativeDepth { .. } => "negative_depth",
        ExtrudeError::WallFlattened { .. } => "wall_flattened",
        ExtrudeError::ExtrusionEscalated { .. } => "extrusion_escalated",
        ExtrudeError::CosurfaceEscalated { .. } => "cosurface_escalated",
        ExtrudeError::SliverJoin { .. } => "sliver_join",
        ExtrudeError::SliverRim { .. } => "sliver_rim",
        ExtrudeError::WallInvariant { .. } => "wall_invariant",
        ExtrudeError::SmoothJoinRefuted { .. } => "smooth_join_refuted",
        ExtrudeError::Op { .. } => "op",
        ExtrudeError::NotFinished { .. } => "not_finished",
    }
}

/// The stable tag for the REVOLVE op's refusal — the inner arm of
/// [`NodeErrorKind::Revolve`], and the one the tube's own `revolve`
/// arm names one level down.
pub fn revolve_error_tag(err: &RevolveError) -> &'static str {
    match err {
        RevolveError::Band(_) => "band",
        RevolveError::EmptyProfile => "empty_profile",
        RevolveError::EllipseUnbuilt { .. } => "ellipse_unbuilt",
        RevolveError::NonFiniteAxis => "non_finite_axis",
        RevolveError::UnderflowedAxis => "underflowed_axis",
        RevolveError::DegenerateAxis => "degenerate_axis",
        RevolveError::AxisEscalated { .. } => "axis_escalated",
        RevolveError::Turn(_) => "turn",
        RevolveError::DegenerateAngle => "degenerate_angle",
        RevolveError::FullRangeAngle => "full_range_angle",
        RevolveError::AngleEscalated { .. } => "angle_escalated",
        RevolveError::VertexCrossesAxis { .. } => "vertex_crosses_axis",
        RevolveError::SliverRadius { .. } => "sliver_radius",
        RevolveError::WallRadius { .. } => "wall_radius",
        RevolveError::WallSlope { .. } => "wall_slope",
        RevolveError::WallInvariant { .. } => "wall_invariant",
        RevolveError::ArcCrossesAxis { .. } => "arc_crosses_axis",
        RevolveError::SliverAxisClearance { .. } => "sliver_axis_clearance",
        RevolveError::ApexEndOffSheet { .. } => "apex_end_off_sheet",
        RevolveError::NonManifoldAxisContact { .. } => "non_manifold_axis_contact",
        RevolveError::AxisGapEscalated { .. } => "axis_gap_escalated",
        RevolveError::HoleTouchesAxis { .. } => "hole_touches_axis",
        RevolveError::VoidInsertion { .. } => "void_insertion",
        RevolveError::CosurfaceEscalated { .. } => "cosurface_escalated",
        RevolveError::SliverJoin { .. } => "sliver_join",
        RevolveError::SliverRim { .. } => "sliver_rim",
        RevolveError::SmoothJoinRefuted { .. } => "smooth_join_refuted",
        RevolveError::PinnedRunStation { .. } => "pinned_run_station",
        RevolveError::Op { .. } => "op",
        RevolveError::NotFinished { .. } => "not_finished",
        RevolveError::MergeUndecided { .. } => "merge_undecided",
    }
}

/// The stable tag for a TUBE door's refusal — the inner arm of
/// [`NodeErrorKind::Tube`].
///
/// The three wall arms are reachable only through the hollow door, so
/// this word is also which door refused, without the node carrying a
/// second discriminant for it.
pub fn tube_error_tag(err: &TubeError) -> &'static str {
    match err {
        TubeError::Band(_) => "band",
        TubeError::DegenerateWindow => "degenerate_window",
        TubeError::FullRangeWindow => "full_range_window",
        TubeError::NonpositiveWall { .. } => "nonpositive_wall",
        TubeError::WallExceedsRadius { .. } => "wall_exceeds_radius",
        TubeError::WallGapCollapsed { .. } => "wall_gap_collapsed",
        TubeError::Escalated { .. } => "escalated",
        TubeError::Revolve(_) => "revolve",
    }
}

/// The stable tag for the edge join's refusal ([`JoinRefusal`]), as
/// every door that ends with the join carries it: the boolean's own
/// words for its two arms, and the boolean's tag for a kernel refusal
/// it passed on, so one refusal has one spelling whichever door met it.
pub fn join_refusal_tag(refusal: &JoinRefusal) -> &'static str {
    match refusal {
        JoinRefusal::Undecided(_) => boolean_error_tag(BooleanErrorKind::JoinUndecided),
        JoinRefusal::CarrierUnsupported { .. } => {
            boolean_error_tag(BooleanErrorKind::JoinCarrierUnsupported)
        }
        JoinRefusal::Kernel { kind } => boolean_error_tag(*kind),
    }
}

/// The stable tag for the SPLIT op's refusal — the inner arm of
/// [`NodeErrorKind::Split`], which carries the kernel's
/// `topo::splitting::SplitError`.
///
/// Not [`split_error_tag`], which is the document layer's split
/// REFACTORING (`Doc.split`): two different types, two different
/// doors, and this one is the plane-through-a-body operation.
pub fn split_op_error_tag(err: &SplitOpError) -> &'static str {
    match err {
        SplitOpError::Reduce(_) => "reduce",
        SplitOpError::Join(_) => "join",
        // The edge join a side ends with is not the section join
        // (`Join` above): it carries the join door's own refusal, worded
        // as every door that ends with the join words it.
        SplitOpError::Finish(SplitFinishError::EdgeJoin { refusal, .. }) => {
            join_refusal_tag(refusal)
        }
        SplitOpError::Finish(SplitFinishError::Carry { .. }) => "carry",
        // The merge a side ends with refuses a class it cannot read whole
        // in the Boolean's own word.
        SplitOpError::Finish(SplitFinishError::Merge {
            error: pncad::topo::MergeCoplanarError::ClassUnheld { .. },
            ..
        }) => "class_unheld",
        SplitOpError::Finish(SplitFinishError::ResultEscalated { .. }) => "escalated",
        SplitOpError::Finish(_) => "finish",
        SplitOpError::Pieces(_) => "pieces",
    }
}

/// The stable tag for a BLEND op's refusal — the inner arm of
/// [`NodeErrorKind::Blend`], whose own word is already the verb
/// (`fillet` or `chamfer`), so this one is what the verb refused
/// about.
pub fn blend_error_tag(err: &BlendError) -> &'static str {
    match err {
        BlendError::Band(_) => "band",
        BlendError::ChainNotConnected { .. } => "chain_not_connected",
        BlendError::RadiusHeadroom { .. } => "radius_headroom",
        BlendError::FaceClearanceUncertified { .. } => "face_clearance_uncertified",
        BlendError::FaceClearance { .. } => "face_clearance",
        BlendError::ReachSpent { .. } => "reach_spent",
        BlendError::KnifeEdge { .. } => "knife_edge",
        BlendError::BallDoesNotFit { .. } => "ball_does_not_fit",
        BlendError::SetbackDoesNotFit { .. } => "setback_does_not_fit",
        BlendError::SpineIrregular { .. } => "spine_irregular",
        BlendError::Unfitted { .. } => "unfitted",
        BlendError::UnbuiltRun { .. } => "unbuilt_run",
        BlendError::Ungrown(ungrown) => match ungrown.why {
            UngrownWhy::Stops { .. }
            | UngrownWhy::ContactsMeet { .. }
            | UngrownWhy::Folds { .. } => "ungrown",
            // A limit of the kernel's reading, and no fact about the part.
            UngrownWhy::Undecided { .. } => "growth_undecided",
        },
        BlendError::ChainNotG1 { .. } => "chain_not_g1",
        BlendError::ConvexitySignFlip { .. } => "convexity_sign_flip",
        BlendError::UnbuiltEnd(end) => unbuilt_end_tag(*end),
        BlendError::ObliqueMixedCorner { .. } => "oblique_mixed_corner",
        BlendError::SpineUnsupported { .. } => "spine_unsupported",
        BlendError::ChamferArmUnsupported { .. } => "chamfer_arm_unsupported",
        BlendError::WedgeUnsettled { .. } => "wedge_unsettled",
        BlendError::Escalated { .. } => "escalated",
        // The tag Python already reads; a contact named twice raises it too.
        BlendError::Repeated { .. } => "repeated_edge",
        BlendError::ContactUnbuilt { .. } => "contact_unbuilt",
        BlendError::CapTurnUnread { .. } => "cap_turn_unread",
        BlendError::Size { .. } => "size",
        BlendError::ComputedSize { .. } => "computed_size",
        BlendError::UnsupportedChain { .. } => "unsupported_chain",
        BlendError::UnsupportedGeometry { .. } => "unsupported_geometry",
        BlendError::BodyNotIntact { .. } => "body_not_intact",
        BlendError::NotFinished { .. } => "not_finished",
        BlendError::Carry { .. } => "carry",
        BlendError::SurgeryInvariant { .. } => "surgery_invariant",
        BlendError::RingClearance { .. } => "ring_clearance",
        BlendError::WhollyInside { .. } => "wholly_inside",
        BlendError::Op { .. } => "op",
        BlendError::Join { refusal } => join_refusal_tag(refusal),
    }
}

/// The stable tag for a blend's unbuilt end ([`UnbuiltEnd`]), the
/// inner tag of [`BlendError::UnbuiltEnd`]: why the end is not built,
/// which is what a caller acts on (a seam asks for the rim whole, a
/// run-out for the edge it runs into).
pub fn unbuilt_end_tag(end: UnbuiltEnd) -> &'static str {
    match end {
        UnbuiltEnd::Valence { .. } => "unbuilt_end_valence",
        UnbuiltEnd::DependentNormals { .. } => "unbuilt_end_dependent_normals",
        UnbuiltEnd::Seam { .. } => "unbuilt_end_seam",
        UnbuiltEnd::Indeterminate { .. } => "unbuilt_end_indeterminate",
        UnbuiltEnd::CurvedEndFace { .. } => "unbuilt_end_curved_end_face",
        UnbuiltEnd::ObliqueEndFace { .. } => "unbuilt_end_oblique_end_face",
        UnbuiltEnd::FootInsideAFace { .. } => "unbuilt_end_foot_inside_a_face",
        UnbuiltEnd::FeetCross { .. } => "unbuilt_end_feet_cross",
        UnbuiltEnd::BandsApart { .. } => "unbuilt_end_bands_apart",
        UnbuiltEnd::NearlyTangent { .. } => "unbuilt_end_nearly_tangent",
        UnbuiltEnd::SeamUnread { .. } => "unbuilt_end_seam_unread",
        UnbuiltEnd::WallsLeanApart { .. } => "unbuilt_end_walls_lean_apart",
        UnbuiltEnd::FaceCloses { .. } => "unbuilt_end_face_closes",
        UnbuiltEnd::RoundMixedCorner { .. } => "unbuilt_end_round_mixed_corner",
        UnbuiltEnd::RunOut { .. } => "unbuilt_end_run_out",
    }
}

/// The stable tag for a BOOLEAN refusal's class, at every door that
/// carries one.
///
/// The FFI spelling is this crate's to own; the DISCRIMINANT is not.
/// It is `BooleanError::kind`, and this map keys off it — the
/// [`path_error_tag`] shape. The evaluation ladder's `inner_kind`
/// publishes it, behind [`node_inner_kind_tag`].
///
/// Over `BooleanErrorKind`'s arms rather than `..`, so a new kernel
/// refusal stops this build instead of acquiring a silent tag. A kind
/// with no arm behind it is a phantom, and the fix is to delete it
/// kernel-side; minting a tag for one would publish an FFI name no
/// refusal can ever carry.
pub fn boolean_error_tag(kind: BooleanErrorKind) -> &'static str {
    match kind {
        BooleanErrorKind::Band => "band",
        BooleanErrorKind::CurvedBooleanUnsupported => "curved_boolean_unsupported",
        BooleanErrorKind::CurvedSectorSideUnsupported => "curved_sector_side_unsupported",
        BooleanErrorKind::CurvedPierceUnsupported => "curved_pierce_unsupported",
        BooleanErrorKind::JunctionEndUnread => "junction_end_unread",
        BooleanErrorKind::CurvedPierceEscalated => "curved_pierce_escalated",
        BooleanErrorKind::CrossingAtConeApex => "crossing_at_cone_apex",
        BooleanErrorKind::CrossingNotStored => "crossing_not_stored",
        BooleanErrorKind::NormalAtConeApex => "normal_at_cone_apex",
        BooleanErrorKind::VertexPairAtConeApex => "vertex_pair_at_cone_apex",
        BooleanErrorKind::VertexNearConeAxis => "vertex_near_cone_axis",
        BooleanErrorKind::ApexSection => "apex_section",
        BooleanErrorKind::NormalAtSplineCrease => "normal_at_spline_crease",
        BooleanErrorKind::PierceLeverUnread => "pierce_lever_unread",
        BooleanErrorKind::EdgeCarrierUnsupported => "edge_carrier_unsupported",
        BooleanErrorKind::SplineCrossingUnsettled => "spline_crossing_unsettled",
        BooleanErrorKind::PointSplitCarrierUnsupported => "point_split_carrier_unsupported",
        BooleanErrorKind::GermEdgeCarrierUnsupported => "germ_edge_carrier_unsupported",
        BooleanErrorKind::ArcLoopContainmentUnsupported => "arc_loop_containment_unsupported",
        BooleanErrorKind::PointInFaceRefused => "point_in_face_refused",
        BooleanErrorKind::InsideOutOperand => "inside_out_operand",
        BooleanErrorKind::NonMaximalFaces => "non_maximal_faces",
        BooleanErrorKind::CoplanarNeighbours => "coplanar_neighbours",
        BooleanErrorKind::NonFiniteSectorChord => "non_finite_sector_chord",
        BooleanErrorKind::UnderflowedSectorChord => "underflowed_sector_chord",
        BooleanErrorKind::Escalated => "escalated",
        BooleanErrorKind::PoisonedCarrierDatum => "poisoned_carrier_datum",
        BooleanErrorKind::TangencyUnsupported => "tangency_unsupported",
        BooleanErrorKind::TouchEndsBesideEdge => "touch_ends_beside_edge",
        BooleanErrorKind::RimCuspArmUnbuilt => "rim_cusp_arm_unbuilt",
        BooleanErrorKind::RimOverlapArmUnbuilt => "rim_overlap_arm_unbuilt",
        BooleanErrorKind::HeldPierceUnbuilt => "held_pierce_unbuilt",
        BooleanErrorKind::InvalidInput => "invalid_input",
        BooleanErrorKind::PairingMismatch => "pairing_mismatch",
        BooleanErrorKind::SharedVertexCrossings => "shared_vertex_crossings",
        BooleanErrorKind::PinchRaysInAFace => "pinch_rays_in_a_face",
        BooleanErrorKind::CrossingsAlongAContactLine => "crossings_along_a_contact_line",
        BooleanErrorKind::LineMaterialUnread => "line_material_unread",
        BooleanErrorKind::VertexReadTwice => "vertex_read_twice",
        BooleanErrorKind::PartnerAlongFace => "partner_along_face",
        BooleanErrorKind::TouchesItself => "touches_itself",
        BooleanErrorKind::SolidsOverlap => "solids_overlap",
        BooleanErrorKind::JoinedRestUnread => "joined_rest_unread",
        BooleanErrorKind::JoinedTouchUnsettled => "joined_touch_unsettled",
        BooleanErrorKind::ToolSeatUnread => "tool_seat_unread",
        BooleanErrorKind::ToolFuseRefused => "tool_fuse_refused",
        BooleanErrorKind::NonManifoldResult => "non_manifold_result",
        BooleanErrorKind::RunBetweenVertices => "run_between_vertices",
        BooleanErrorKind::SelfTouchUnread => "self_touch_unread",
        BooleanErrorKind::ClassificationInvariant => "classification_invariant",
        BooleanErrorKind::CrossingInsertion => "crossing_insertion",
        BooleanErrorKind::CurvedPairUnsupported => "curved_pair_unsupported",
        BooleanErrorKind::FallbackExtentUnsupported => "fallback_extent_unsupported",
        BooleanErrorKind::SpheresMeet => "spheres_meet",
        BooleanErrorKind::GermFrameUnsupported => "germ_frame_unsupported",
        BooleanErrorKind::GermSectionUnbuilt => "germ_section_unbuilt",
        BooleanErrorKind::GermSectionOpenConic => "germ_section_open_conic",
        BooleanErrorKind::NodeUnbuilt => "node_unbuilt",
        BooleanErrorKind::Euler => "euler",
        BooleanErrorKind::Join => "join",
        BooleanErrorKind::JoinUndecided => "join_undecided",
        BooleanErrorKind::JoinPartnersTied => "join_partners_tied",
        BooleanErrorKind::JoinPairsTied => "join_pairs_tied",
        BooleanErrorKind::JoinCarrierUnsupported => "join_carrier_unsupported",
        BooleanErrorKind::CarryRefused => "carry_refused",
        BooleanErrorKind::OneRecordUncertified => "one_record_uncertified",
        BooleanErrorKind::ClassUnheld => "class_unheld",
        BooleanErrorKind::JoinDesync => "join_desync",
        BooleanErrorKind::Carve => "carve",
        BooleanErrorKind::LineageRow => "lineage_row",
        BooleanErrorKind::SplitLineage => "split_lineage_cycle",
        BooleanErrorKind::EdgeUndescribed => "edge_undescribed",
        BooleanErrorKind::MixedSeam => "mixed_seam",
        BooleanErrorKind::SeamUnspanned => "seam_unspanned",
        BooleanErrorKind::TornComponent => "torn_component",
        BooleanErrorKind::ShellWitnessExhausted => "shell_witness_exhausted",
        BooleanErrorKind::CoincidentShell => "coincident_shell",
        BooleanErrorKind::Containment => "containment",
        BooleanErrorKind::SeamOrientation => "seam_orientation",
        BooleanErrorKind::ZipCorrespondence => "zip_correspondence",
        BooleanErrorKind::Merge => "merge",
        BooleanErrorKind::ResultInvalid => "result_invalid",
        BooleanErrorKind::UnrepresentableResult => "unrepresentable_result",
        BooleanErrorKind::GraftRecertify => "graft_recertify",
        BooleanErrorKind::KnownRowUncertified => "known_row_uncertified",
        BooleanErrorKind::Pieces => "pieces",
        BooleanErrorKind::Revert => "revert",
        BooleanErrorKind::EdgeInFace => "edge_in_face",
        BooleanErrorKind::SlitLineCrossed => "slit_line_crossed",
        BooleanErrorKind::SlitFaceGlued => "slit_face_glued",
        BooleanErrorKind::CurvedFaceClosesAcrossSlit => "curved_face_closes_across_slit",
        BooleanErrorKind::RecordedEdgeUngluedFace => "recorded_edge_unglued_face",
        BooleanErrorKind::CutOutlineUndecided => "cut_outline_undecided",
        BooleanErrorKind::SlitFaceClosesMidSlit => "slit_face_closes_mid_slit",
        BooleanErrorKind::FaceCutApart => "face_cut_apart",
        BooleanErrorKind::CoincidentWedges => "coincident_wedges",
    }
}

/// The stable tag for the rigid-TRANSFORM op's refusal — the inner
/// arm of [`NodeErrorKind::Transform`].
pub fn transform_error_tag(err: &TransformError) -> &'static str {
    match err {
        TransformError::NoCarrier { .. } => "no_carrier",
        TransformError::Corrupt { .. } => "corrupt",
        TransformError::Band(_) => "band",
        TransformError::Unplaced { .. } => "unplaced",
        TransformError::PlacedOffItsRow { .. } => "placed_off_its_row",
    }
}

/// The stable tag for a placement's rigid motion refusing — the inner
/// arm of [`NodeErrorKind::Motion`].
pub fn rigid_motion_error_tag(err: &pncad::geom_core::RigidMotionError) -> &'static str {
    use pncad::geom_core::RigidMotionError as E;
    match err {
        E::NonFinite(_) => "non_finite",
    }
}

/// The stable tag for the SKIN construction's refusal — the inner arm
/// of [`NodeErrorKind::Skin`], and the one a loft's `skin` arm names
/// one level down.
pub fn skin_error_tag(err: &SkinError) -> &'static str {
    match err {
        SkinError::TooFewSections { .. } => "too_few_sections",
        SkinError::Match(refusal) => match_error_tag(refusal),
        SkinError::StrutsShareASlab { .. } => "struts_share_a_slab",
        SkinError::CornerRimDegree { .. } => "corner_rim_degree",
        SkinError::PlacementCount { .. } => "placement_count",
        SkinError::NotCompatible { .. } => "not_compatible",
        SkinError::Section { source, .. } | SkinError::Profile(source) => {
            profile_refusal_tag(source)
        }
        SkinError::DomainNotUnit { .. } => "domain_not_unit",
        SkinError::BadDegree { .. } => "bad_degree",
        SkinError::NoParameterStep { .. } => "no_parameter_step",
        SkinError::PathTangentVanishes { .. } => "path_tangent_vanishes",
        SkinError::PathStationsCoincide { .. } => "path_stations_coincide",
        SkinError::PathFoldsBack { .. } => "path_folds_back",
        SkinError::PathRollAlongTangent { .. } => "path_roll_along_tangent",
        SkinError::PathUndecided { .. } => "path_undecided",
        SkinError::StationNotFinite { .. } => "station_not_finite",
        SkinError::Band(_) => "band",
        SkinError::RowMotionUndecided { .. } => "row_motion_undecided",
        SkinError::ParametersInvalid { .. } => "parameters_invalid",
        SkinError::Fit(_) => "fit",
        SkinError::KnotAlgebra(_) => "knot_algebra",
        SkinError::Structure(_) => "structure",
    }
}

/// The stable tag for why a loft's match does not join its sections:
/// the inner arm of [`SkinError::Match`].
pub fn match_error_tag(err: &MatchError) -> &'static str {
    match err {
        MatchError::LoopCounts { .. } => "loop_counts",
        MatchError::VertexCounts { .. } => "vertex_counts",
        MatchError::VertexWithoutStrut { .. } => "vertex_without_strut",
        MatchError::EndCount { .. } => "strut_end_count",
        MatchError::NoSuchLoop { .. } => "no_such_loop",
        MatchError::NoSuchEnd { .. } => "no_such_strut_end",
        MatchError::EndNotWithin { .. } => "strut_end_not_within",
        MatchError::EndUndecided { .. } => "strut_end_undecided",
        MatchError::StrutTwice { .. } => "strut_twice",
        MatchError::WallsUndecided { .. } => "walls_undecided",
        MatchError::EndsUndecided { .. } => "strut_ends_undecided",
        MatchError::StrutsCross { .. } => "struts_cross",
        MatchError::WallsFold { .. } => "walls_fold",
        MatchError::NotParallel { .. } => "wrap_not_parallel",
        MatchError::ParallelUndecided { .. } => "wrap_parallel_undecided",
        MatchError::NotConvex { .. } => "wrap_not_convex",
        MatchError::ConvexUndecided { .. } => "wrap_convex_undecided",
        MatchError::FacingUndecided { .. } => "wrap_facing_undecided",
        MatchError::StationUndecided { .. } => "wrap_station_undecided",
        MatchError::HolesCross { .. } => "wrap_holes_cross",
        MatchError::HolesUndecided { .. } => "wrap_holes_undecided",
    }
}

/// The stable tag for why a strut of a loft's match has no place on its
/// sections' profiles ([`NodeErrorKind::LoftStrut`]).
pub fn strut_fault_tag(fault: &StrutFault) -> &'static str {
    match fault {
        StrutFault::NotDrawn { .. } => "strut_not_drawn",
        StrutFault::LoopsApart { .. } => "strut_loops_apart",
    }
}

/// The stable tag for one profile's refusal in a loft or path sweep —
/// the inner arm of [`SkinError::Section`] and [`SkinError::Profile`],
/// which a loft's section and a sweep's profile share. Each word says
/// what the profile is, never where it sits: the locus is the outer
/// arm's.
pub fn profile_refusal_tag(err: &ProfileRefusal) -> &'static str {
    match err {
        ProfileRefusal::Invalid(_) => "invalid_profile",
        ProfileRefusal::Empty => "empty_profile",
        ProfileRefusal::SeveralRegions { .. } => "several_regions",
        ProfileRefusal::Segment(inner) => segment_error_tag(inner),
    }
}

/// The stable tag for a segment's refusal to convert to a curve
/// (`sweep::segment_curve`), and the inner arm of
/// [`ProfileRefusal::Segment`].
pub fn segment_error_tag(err: &SegmentError) -> &'static str {
    match err {
        SegmentError::Degenerate { .. } => "degenerate_segment",
        SegmentError::ArcSweepUndecided { .. } => "arc_sweep_undecided",
        SegmentError::EllipseUnbuilt => "ellipse_unbuilt",
        SegmentError::Structure(_) => "segment_structure",
    }
}

/// The stable tag for why a loft's shape refuses at the edit door —
/// the fault `EditError::LoftShape` carries, published on
/// `inner_variant` beside the edit's own word.
pub fn loft_fault_tag(fault: &LoftFault) -> &'static str {
    match fault {
        LoftFault::TooFewSections { .. } => "too_few_sections",
        LoftFault::EmptyStation { .. } => "empty_station",
        LoftFault::StrutEnds { .. } => "strut_ends",
        LoftFault::StrutPiece { .. } => "strut_piece",
        LoftFault::StrutUndrawn { .. } => "strut_undrawn",
    }
}

/// The stable tag for the LOFT body assembly's refusal — the inner
/// arm of [`NodeErrorKind::Loft`].
pub fn loft_error_tag(err: &LoftError) -> &'static str {
    match err {
        LoftError::Band(_) => "band",
        LoftError::Skin(_) => "skin",
        LoftError::Euler(_) => "euler",
        LoftError::SectionRim { .. } => "section_rim",
        LoftError::SectionNotFinite { .. } => "section_not_finite",
        LoftError::ReversedStacking { .. } => "reversed_stacking",
        LoftError::DegenerateStacking { .. } => "degenerate_stacking",
        LoftError::FarSectionNotForward { .. } => "far_section_not_forward",
        LoftError::FarStackingEscalated { .. } => "far_stacking_escalated",
        LoftError::StackingEscalated { .. } => "stacking_escalated",
        LoftError::NotFinished { .. } => "not_finished",
        LoftError::PinnedCorner { .. } => "pinned_corner",
        LoftError::CornerRimFlat { .. } => "corner_rim_flat",
        LoftError::TurnUndecided { .. } => "turn_undecided",
        LoftError::CornerEscalated { .. } => "corner_escalated",
        LoftError::JointEscalated { .. } => "joint_escalated",
        LoftError::SectionsTouch { .. } => "sections_touch",
        LoftError::ClearanceUndecided { .. } => "clearance_undecided",
        LoftError::ClearanceFault { .. } => "clearance_fault",
    }
}

/// The stable tag for a path sweep's refusal — the inner arm of
/// [`NodeErrorKind::PathSweep`]: the document's own (a cusp, an
/// ellipse arc, a section not wholly outside a corner's bend), or the chain sweep's.
pub fn path_sweep_refusal_tag(err: &PathSweepRefusal) -> &'static str {
    match err {
        PathSweepRefusal::Cusp { .. } => "cusp",
        PathSweepRefusal::EllipseLeg { .. } => "ellipse_leg",
        PathSweepRefusal::Corner { .. } => "corner",
        PathSweepRefusal::Bend { .. } => "bend",
        PathSweepRefusal::Build { source, .. } => path_sweep_error_tag(source),
    }
}

/// The stable tag for where along its path a path sweep refused —
/// `PathPlace.variant`: a drawn leg, or the corner after one.
pub fn path_place_tag(place: &PathPlace) -> &'static str {
    match place {
        PathPlace::Leg { .. } => "leg",
        PathPlace::CornerAfter { .. } => "corner_after",
    }
}

/// The stable tag for the chain sweep's refusal (`sweep::path_sweep`),
/// the `Build` arm of [`path_sweep_refusal_tag`]. A turn whose section
/// reaches across its axis is `crosses_axis`; a turn's other refusals
/// are `turn`, its message carrying the revolve's own.
pub fn path_sweep_error_tag(err: &PathSweepError) -> &'static str {
    match err {
        PathSweepError::Band(_) => "band",
        PathSweepError::EmptyProfile => "empty_profile",
        PathSweepError::NoLegs => "no_legs",
        PathSweepError::Section { .. } => "section",
        PathSweepError::Line { .. } => "line",
        PathSweepError::Turn {
            source: RevolveError::VertexCrossesAxis { .. },
            ..
        } => "crosses_axis",
        PathSweepError::Turn { .. } => "turn",
        PathSweepError::TurnsBack { .. } => "turns_back",
        PathSweepError::TouchesAxis { .. } => "touches_axis",
        PathSweepError::NotPlanar { .. } => "not_planar",
        PathSweepError::PlanarUndecided { .. } => "planar_undecided",
        PathSweepError::CoaxialUndecided { .. } => "coaxial_undecided",
        PathSweepError::FullTurnLoop { .. } => "full_turn_loop",
        PathSweepError::JointUnstated { .. } => "joint_unstated",
        PathSweepError::SliverRim { .. } => "sliver_rim",
        PathSweepError::SmoothJoinRefuted { .. } => "smooth_join_refuted",
        PathSweepError::NotFinished { .. } => "not_finished",
        PathSweepError::Op { .. } => "op",
    }
}

/// The stable tag for the screw sweep's refusal (`sweep::screw_sweep`).
pub fn screw_sweep_error_tag(err: &ScrewSweepError) -> &'static str {
    match err {
        ScrewSweepError::Band(_) => "band",
        ScrewSweepError::EmptyProfile => "empty_profile",
        ScrewSweepError::SeveralRegions { .. } => "several_regions",
        ScrewSweepError::EllipseUnbuilt { .. } => "ellipse_unbuilt",
        ScrewSweepError::NotCertifying => "not_certifying",
        ScrewSweepError::Axis { .. } => "axis",
        ScrewSweepError::NoClimb => "no_climb",
        ScrewSweepError::NoRise => "no_rise",
        ScrewSweepError::NoLength => "no_length",
        ScrewSweepError::MeetsAxis => "meets_axis",
        ScrewSweepError::OutlineOpen => "outline_open",
        ScrewSweepError::DegenerateArc { .. } => "degenerate_arc",
        ScrewSweepError::Undecided { .. } => "undecided",
        ScrewSweepError::TurnsMeet { .. } => "turns_meet",
        ScrewSweepError::TurnsUndecided { .. } => "turns_undecided",
        ScrewSweepError::TurnsFault { .. } => "turns_fault",
        ScrewSweepError::Wall { .. } => "wall",
        ScrewSweepError::Turn(_) => "turn",
        ScrewSweepError::SeamStructure { .. } => "seam_structure",
        ScrewSweepError::NotFinished { .. } => "not_finished",
        ScrewSweepError::Op { .. } => "op",
    }
}

/// The stable tag for a classification band that could not be formed
/// — the inner arm of [`NodeErrorKind::Band`], and the arm a dozen
/// op refusals carry under their own `band` word one level down.
pub fn band_error_tag(err: &BandError) -> &'static str {
    match err {
        BandError::InvalidValue { .. } => "invalid_value",
        BandError::InvalidLeverArm { .. } => "invalid_lever_arm",
        BandError::Empty { .. } => "empty",
    }
}

/// The stable tag for what a shared-rim derivation found instead of the
/// one edge it asked for — the inner arm of [`NamingError::SharedRim`].
///
/// It crosses the way [`band_error_tag`] does rather than being folded
/// into one word: the discriminant IS the fact, and a caller that can
/// read only the sentence cannot branch on it.
pub fn rim_share_tag(found: &RimShare) -> &'static str {
    match found {
        RimShare::NotAdjacent => "shared_rim_not_adjacent",
        RimShare::Several => "shared_rim_several",
    }
}

/// The stable tag for the shape a seam vertex's edges met — the inner arm of
/// [`NamingError::UnsupportedSeamVertex`], crossing as
/// [`rim_share_tag`] does: each shape is a different construction, and
/// the tag is the variant's word and the shape's.
pub fn seam_vertex_shape_tag(shape: &SeamVertexShape) -> &'static str {
    match shape {
        SeamVertexShape::OneOperandSeam => "unsupported_seam_vertex_one_operand_seam",
        SeamVertexShape::FusedToolPoint => "unsupported_seam_vertex_fused_tool_point",
        SeamVertexShape::LineAcrossSeveralFaces => {
            "unsupported_seam_vertex_line_across_several_faces"
        }
        SeamVertexShape::NoEdgePair => "unsupported_seam_vertex_no_edge_pair",
    }
}

/// The stable tag for what a crossing's classes read — the inner arm of
/// [`NamingError::UnsupportedCrossingSenses`].
pub fn crossing_senses_shape_tag(shape: &CrossingSensesShape) -> &'static str {
    match shape {
        CrossingSensesShape::PiecesBothSides => "unsupported_crossing_senses_pieces_both_sides",
        CrossingSensesShape::NameReadsTwoSenses => {
            "unsupported_crossing_senses_name_reads_two_senses"
        }
    }
}

/// The stable tag for what the faces beside an edge are — the inner arm of
/// [`NamingError::UnsupportedSeamSides`].
pub fn seam_sides_shape_tag(shape: &SeamSidesShape) -> &'static str {
    match shape {
        SeamSidesShape::NotTwoFaces => "unsupported_seam_sides_not_two_faces",
        SeamSidesShape::NameSpellsTwoSeams => "unsupported_seam_sides_name_spells_two_seams",
        SeamSidesShape::WithinOneOperand => "unsupported_seam_sides_within_one_operand",
        SeamSidesShape::FusedToolEdge => "unsupported_seam_sides_fused_tool_edge",
        SeamSidesShape::InsideOneParent => "unsupported_seam_sides_inside_one_parent",
    }
}

/// The stable tag for what a joined edge's cover holds — the inner arm of
/// [`NamingError::UnsupportedJoin`].
pub fn join_shape_tag(shape: &JoinShape) -> &'static str {
    match shape {
        JoinShape::Outright => "unsupported_join_outright",
    }
}

/// The stable tag for what a union's name met — the inner arm of
/// [`NamingError::UnsupportedUnionName`].
pub fn union_name_shape_tag(shape: &UnionNameShape) -> &'static str {
    match shape {
        UnionNameShape::SeveralParents => "unsupported_union_name_several_parents",
        UnionNameShape::JunctionLinesCollide => "unsupported_union_name_junction_lines_collide",
    }
}

/// The stable tag for which way-along comparison decided zero — the inner arm of
/// [`NamingError::WayInZeroBand`].
pub fn way_shape_tag(shape: &WayShape) -> &'static str {
    match shape {
        WayShape::Carrier => "way_in_zero_band_carrier",
        WayShape::Line => "way_in_zero_band_line",
    }
}

/// The stable tag for which two band verdicts disagree — the inner arm of
/// [`NamingError::BandVerdictsDisagree`].
pub fn disagree_shape_tag(shape: &DisagreeShape) -> &'static str {
    match shape {
        DisagreeShape::VertexOffJoinedSet => "band_verdicts_disagree_vertex_off_joined_set",
        DisagreeShape::FlushSensesDisagree => "band_verdicts_disagree_flush_senses_disagree",
        DisagreeShape::PiecesAtOneVertex => "band_verdicts_disagree_pieces_at_one_vertex",
        DisagreeShape::JoinedEdgeOffMembers => "band_verdicts_disagree_joined_edge_off_members",
    }
}

/// The stable tag for a name-EMISSION refusal — the inner arm of
/// [`NodeErrorKind::Naming`].
pub fn naming_error_tag(err: &NamingError) -> &'static str {
    match err {
        NamingError::Duplicate { .. } => "duplicate",
        NamingError::EntityNamed { .. } => "entity_named",
        NamingError::KindMismatch { .. } => "kind_mismatch",
        NamingError::ShortTie { .. } => "short_tie",
        NamingError::Unnamed { .. } => "unnamed",
        NamingError::MissingUpstream { .. } => "missing_upstream",
        NamingError::PastWidth { .. } => "past_width",
        NamingError::Emission { .. } => "emission",
        NamingError::SplitLineage(_) => "split_lineage_cycle",
        NamingError::Settle(_) => "unsettled_vertex",
        // The MISSING-RULE arms, tagged apart from "emission": a caller
        // branching on this word is deciding whether to report a kernel
        // bug, and these are not one.
        NamingError::UnsupportedSeamVertex { shape, .. } => seam_vertex_shape_tag(shape),
        NamingError::SeamVertexPartners { .. } => "seam_vertex_partners",
        NamingError::ChordOffRim { .. } => "chord_off_rim",
        NamingError::MemberEdgeTied { .. } => "member_edge_tied",
        NamingError::CarrierUnplaced { .. } => "carrier_unplaced",
        NamingError::PartnerUnread { .. } => "partner_unread",
        NamingError::SharedRim { found, .. } => rim_share_tag(found),
        NamingError::UnsupportedCrossingSenses { shape, .. } => crossing_senses_shape_tag(shape),
        NamingError::UnsupportedSeamSides { shape, .. } => seam_sides_shape_tag(shape),
        NamingError::UnsupportedJoin { shape, .. } => join_shape_tag(shape),
        NamingError::UnsupportedUnionName { shape, .. } => union_name_shape_tag(shape),
        NamingError::HoldingsUnread { .. } => "holdings_unread",
        NamingError::LostRegionsUnread(_) => "lost_regions_unread",
        // The PRECISION-LIMIT arms: a lever the model holds, neither a
        // kernel bug nor a missing rule.
        NamingError::WayInZeroBand { shape, .. } => way_shape_tag(shape),
        NamingError::BandVerdictsDisagree { shape, .. } => disagree_shape_tag(shape),
        NamingError::Band(e) => band_error_tag(e),
        NamingError::Escalated { .. } => "escalated",
    }
}

/// The stable tag for the SHELL op's refusal — the inner arm of
/// [`NodeErrorKind::Shell`], which the node carries at its `f64`
/// witness.
pub fn shell_error_tag(err: &ShellError<f64>) -> &'static str {
    match err {
        ShellError::ModeNotBuilt { .. } => "mode_not_built",
        ShellError::Band { .. } => "band",
        ShellError::Thickness { .. } => "thickness",
        ShellError::NoSolid => "no_solid",
        ShellError::Roles { .. } => "roles",
        ShellError::Partition { .. } => "partition",
        ShellError::WallClearance { .. } => "wall_clearance",
        ShellError::ChartSenseMixed { .. } => "chart_sense_mixed",
        ShellError::OffsetsCross { .. } => "offsets_cross",
        ShellError::CavityCrosses { .. } => "cavity_crosses",
        ShellError::CavityUncertified { .. } => "cavity_uncertified",
        ShellError::Face { .. } => "face",
        ShellError::NoFlatEnd { .. } => "no_flat_end",
        ShellError::OpenFaceStale { .. } => "open_face_stale",
        ShellError::OpenFaceRepeated { .. } => "open_face_repeated",
        ShellError::OpenFacesExhaustShell { .. } => "open_faces_exhaust_shell",
        ShellError::OpenFacesDisconnect { .. } => "open_faces_disconnect",
        ShellError::OpenFaceChartPartial { .. } => "open_face_chart_partial",
        ShellError::Insert { .. } => "insert",
        ShellError::OpenFaceRimNotExpressible { .. } => "open_face_rim_not_expressible",
        ShellError::OpeningTouched { .. } => "opening_touched",
        ShellError::OpeningFilled { .. } => "opening_filled",
        ShellError::Rim { .. } => "rim",
        ShellError::Escalated { .. } => "escalated",
        ShellError::RimSeamMixed { .. } => "rim_seam_mixed",
        ShellError::Join { refusal } => join_refusal_tag(refusal),
        ShellError::Carry { .. } => "carry",
        ShellError::NotValid { .. } => "not_valid",
    }
}

/// The stable tag for the DRAFT op's refusal — the inner arm of
/// [`NodeErrorKind::Draft`], which the node carries at its `f64`
/// witness.
pub fn draft_error_tag(err: &DraftError<f64>) -> &'static str {
    match err {
        DraftError::Band { .. } => "band",
        DraftError::NoWalls => "no_walls",
        DraftError::WallStale { .. } => "wall_stale",
        DraftError::WallRepeated { .. } => "wall_repeated",
        DraftError::NotPlanar { .. } => "not_planar",
        DraftError::BlendSupport { .. } => "blend_support",
        DraftError::NeighbourNotPlanar { .. } => "neighbour_not_planar",
        DraftError::Angle { .. } => "angle",
        DraftError::ParallelToNeutral { .. } => "parallel_to_neutral",
        DraftError::PivotMissesWall { .. } => "pivot_misses_wall",
        DraftError::FacesPull { .. } => "faces_pull",
        DraftError::TooSteep { .. } => "too_steep",
        DraftError::MeetsNeutral { .. } => "meets_neutral",
        DraftError::WallInPart { .. } => "wall_in_part",
        DraftError::Corner { .. } => "corner",
        DraftError::SweptPast { .. } => "swept_past",
        DraftError::Interfere { .. } => "interfere",
        DraftError::Passes { .. } => "passes",
        DraftError::PassEachOther { .. } => "pass_each_other",
        DraftError::InterferenceUncertified { .. } => "interference_uncertified",
        DraftError::BoundaryUnread { .. } => "boundary_unread",
        DraftError::PassUnread { .. } => "pass_unread",
        DraftError::RecordedTouch { .. } => "recorded_touch",
        DraftError::SharedPoint { .. } => "shared_point",
        DraftError::Undecided { .. } => "undecided",
        DraftError::Restate { .. } => "restate",
        DraftError::Carry { .. } => "carry",
        DraftError::NotValid { .. } => "not_valid",
    }
}

/// The stable tag for a profile PROGRAM's refusal at an edit —  the
/// inner arm of `EditError::ProfileProgramRefused`.
pub fn program_refusal_tag(err: &ProgramRefusal) -> &'static str {
    match err {
        ProgramRefusal::Resolve { .. } => "resolve",
        ProgramRefusal::Transition { .. } => "transition",
        ProgramRefusal::Order { .. } => "order",
        ProgramRefusal::Geometry { .. } => "geometry",
        ProgramRefusal::Validate(_) => "validate",
        ProgramRefusal::Unminted => "unminted",
        ProgramRefusal::StepIds(_) => "step_ids",
        ProgramRefusal::Trace(_) => "trace",
        ProgramRefusal::FaceLoop(_) => "face_loop",
        ProgramRefusal::Unlisted { .. } => "unlisted",
        ProgramRefusal::NotAnIndex { .. } => "not_an_index",
        ProgramRefusal::StrayIndexRead { .. } => "stray_index_read",
        ProgramRefusal::NotAPath(_) => "not_a_path",
    }
}

/// The stable tag for why a program is not a path's — the payload of
/// [`program_refusal_tag`]'s `not_a_path` arm, published on
/// `EditError.path_fault`: a count of loops other than one, a
/// complete-loop form, a program drawn on a frame, a block, or a loop of
/// a face.
pub fn path_fault_tag(fault: &PathFault) -> &'static str {
    match fault {
        PathFault::LoopCount { .. } => "loop_count",
        PathFault::CompleteLoop => "complete_loop",
        PathFault::DrawnOn => "drawn_on",
        PathFault::Block => "block",
        PathFault::OfFace => "of_face",
    }
}

/// The stable tag for why a loop that a profile holds of the face it is
/// drawn on refused — the inner arm of a `face_loop` node refusal.
pub fn face_loop_fault_tag(fault: &pncad::document::FaceLoopFault) -> &'static str {
    use pncad::document::FaceLoopFault as F;
    match fault {
        F::NotOnAFace => "not_on_a_face",
        F::OtherBody => "other_body",
        F::Unevaluated => "unevaluated",
        F::OnTheOutline => "on_the_outline",
        F::NotOnTheFace => "not_on_the_face",
        F::SeveralLoops { .. } => "several_loops",
        F::PartlyOff => "partly_off",
        F::Unfollowed => "unfollowed",
        F::Curve { .. } => "curve",
        F::Unread(_) => "unread",
        F::Joint { .. } => "joint",
        F::Winding(_) => "winding",
        F::AllCusps => "all_cusps",
        F::AnotherWalk => "another_walk",
    }
}

/// The stable tag for why a profile step reading a face's trace
/// refused — the inner arm of a `trace` node refusal. A carrier that
/// could not be read along the piece says how
/// (`topo::boolean::trace::TraceFault`): no closed form, data that bounds
/// no region, a grazing or
/// on-carrier piece, a sign in the band, an uncertified root count, a
/// torus carrier its gate refused or left in band, a circle whose
/// stated axis and seam name no frame; or the face has no cover to lever
/// the piece over.
pub fn trace_step_fault_tag(fault: &pncad::document::TraceStepFault) -> &'static str {
    use pncad::document::TraceStepFault as F;
    use pncad::topo::boolean::trace::TraceFault as C;
    match fault {
        F::Undrawn => "undrawn",
        F::Unevaluated => "unevaluated",
        F::NoSuchFace { .. } => "no_such_face",
        F::NoPen => "no_pen",
        F::NoHeading => "no_heading",
        F::NotARun => "not_a_run",
        F::OffTrace => "off_trace",
        F::NoTrace => "no_trace",
        F::NoSuchCrossing { .. } => "no_such_crossing",
        F::NoTangent => "no_tangent",
        F::Carrier(C::Unsupported { .. }) => "unsupported_carrier",
        F::Carrier(C::Unbounded { .. }) => "unbounded_carrier",
        F::Carrier(C::Grazing) => "grazing",
        F::Carrier(C::Apex) => "apex",
        F::Carrier(C::OnCarrier) => "on_carrier",
        F::Carrier(C::Escalated(_)) => "escalated",
        F::Carrier(C::Unsettled(_)) => "unsettled",
        F::Carrier(C::Frame(_)) => "circle_frame",
        F::Uncovered(_) => "uncovered",
    }
}

/// The stable tag for a parameter box that could not bind an
/// environment — the inner arm of [`NodeErrorKind::ParamBox`].
pub fn param_box_error_tag(err: &ParamBoxError) -> &'static str {
    match err {
        ParamBoxError::UnknownParam { .. } => "unknown_param",
        ParamBoxError::AxisUnbound {
            why: SpanRefusal::Unrepresentable,
            ..
        } => "axis_unrepresentable",
        ParamBoxError::AxisUnbound {
            why: SpanRefusal::NeedsSession,
            ..
        } => "axis_needs_session",
        ParamBoxError::SymbolsOverABox => "symbols_over_a_box",
    }
}

/// The stable tag for an E4 seed that could not bind — the inner arm
/// of [`NodeErrorKind::Seed`].
pub fn seed_error_tag(err: &SeedError) -> &'static str {
    match err {
        SeedError::UnknownVar { .. } => "unknown_param",
        SeedError::CountVar { .. } => "count_param",
        SeedError::SeedOnNonFreeVar { .. } => "seed_on_non_free_var",
        SeedError::TangentUnrepresentable { .. } => "tangent_unrepresentable",
        SeedError::SlotUnrepresentable { .. } => "slot_unrepresentable",
    }
}
/// The stable tag for a mate-solve refusal. Each arm is
/// a different recourse: add the complementary mate, delete one of the
/// clashing pair, rebind the stranded head, author the missing
/// primitive, or move the geometry out of the band.
///
/// The word is the fault's class's ([`node_error_tag`] over
/// `NodeErrorClass::of_mate`), so `MateFault.kind`, the edit door's
/// mate refusals and `EvaluationError.kind` speak one word per fault.
pub fn mate_fault_tag(fault: &MateFault) -> &'static str {
    node_error_tag(NodeErrorClass::of_mate(fault))
}

/// The stable tag for why no one mate says what two say. A mate the
/// bundle's door refuses alone keeps the word [`mate_fault_tag`] gives that
/// refusal.
pub fn no_finer_mate_tag(refusal: &pncad::document::NoFinerMate) -> &'static str {
    use pncad::document::NoFinerMate as N;
    match refusal {
        N::KindsDiffer { .. } => node_error_tag(NodeErrorClass::MateKindsDiffer),
        N::Unoriented { .. } => node_error_tag(NodeErrorClass::MateUnoriented),
        N::Reversed { .. } => node_error_tag(NodeErrorClass::MateReversed),
        N::Unevaluated { .. } => node_error_tag(NodeErrorClass::MateSideUnevaluated),
        N::Unread { .. } => "mate_unread",
        N::NoFinerPose { .. } => "no_finer_pose",
        N::Unwritten { .. } => "one_mate_unwritten",
        N::OneSays { .. } => "one_mate_enough",
        N::Opposite => "mates_opposite",
        N::NotSquare => "axis_not_square",
        N::Misfit { .. } => "mates_misfit",
        N::Undecided { .. } => "mates_undecided",
    }
}

/// The stable tag for which freedom a value sets (`Coord`): a slide
/// along, or a spin about, the chart's `x`, `y` or `z`; the slide along
/// the mated direction; a slide along a read direction or a spin about
/// a read axis.
pub fn coord_tag(coord: &Coord<impl Sized>) -> &'static str {
    match coord {
        Coord::Slide(None) => "slide",
        Coord::SlideAlong(_) => "slide_along",
        Coord::SpinAbout(_) => "spin_about",
        Coord::Slide(Some(TargetAxis::X)) => "slide_x",
        Coord::Slide(Some(TargetAxis::Y)) => "slide_y",
        Coord::Slide(Some(TargetAxis::Z)) => "slide_z",
        Coord::Spin(None) => "spin",
        Coord::Spin(Some(TargetAxis::X)) => "spin_x",
        Coord::Spin(Some(TargetAxis::Y)) => "spin_y",
        Coord::Spin(Some(TargetAxis::Z)) => "spin_z",
    }
}

/// The stable tag for why a value's freedom has no chart — the `why`
/// of `mate_no_chart`.
pub fn no_chart_why_tag(why: NoChartWhy) -> &'static str {
    match why {
        NoChartWhy::SlideTurnsABall => "slide_turns_a_ball",
        NoChartWhy::SlidesDoNotSpan { .. } => "slides_do_not_span",
        NoChartWhy::ReadSlidesDoNotSpan => "read_slides_do_not_span",
        NoChartWhy::NoCarriedAxis => "no_carried_axis",
    }
}

/// The stable tag for why a frame could not be read off a copy's
/// geometry (`corner_frame`): the `EditError.variant`
/// `Doc.corner_frame` raises under.
pub fn pin_refusal_tag(refusal: &PinRefusal) -> &'static str {
    match refusal {
        PinRefusal::NoNode => "pin_no_node",
        PinRefusal::Unevaluated { .. } => "pin_unevaluated",
        PinRefusal::NotABody { .. } => "pin_not_a_body",
        PinRefusal::AlreadyPlaced { .. } => "pin_already_placed",
        PinRefusal::NoFrame { .. } => "pin_no_frame",
    }
}

/// The stable tag for a lever refusal — the inner arm of
/// [`mate_fault_tag`]'s `mate_unleverable`: why no lever could be
/// formed. A part's reach not in hand is spelled by the reach's own
/// map ([`reach_refusal_tag`]).
///
/// The map is exhaustive rather than a constant so a new way to
/// refuse a lever arrives here as a compile error.
pub fn lever_refusal_tag(refusal: &LeverRefusal) -> &'static str {
    match refusal {
        LeverRefusal::Reach { refusal, .. }
        | LeverRefusal::Shape { refusal, .. }
        | LeverRefusal::Carried { refusal, .. } => reach_refusal_tag(refusal),
        LeverRefusal::OutOfRange { .. } => "out_of_range",
        LeverRefusal::BelowZeroBand { .. } => "below_zero_band",
        LeverRefusal::PastRoundingReach { .. } => "past_rounding_reach",
    }
}

/// The stable tag for the reach's refusal of a part's extent, which a
/// [`LeverRefusal`] carries. Exhaustive, as every map here is.
pub fn reach_refusal_tag(refusal: &ReachRefusal) -> &'static str {
    match refusal {
        ReachRefusal::PartUnresolved { .. } => "part_unresolved",
        ReachRefusal::FaceUnbounded { .. } => "face_unbounded",
        ReachRefusal::FacePending { .. } => "face_pending",
        ReachRefusal::MalformedBody { .. } => "malformed_body",
        ReachRefusal::NoExtent => "no_extent",
        ReachRefusal::NoFiniteBound => "no_finite_bound",
    }
}

/// The stable tag for a document-seam resolution failure — the
/// vocabulary EVERY door that crosses the seam speaks.
///
/// Two doors cross it: evaluation, through [`node_error_tag`]'s
/// instantiation-seam classes, and `inline`, which resolves the referenced
/// document in order to splice it. A version not held is the same fact at
/// both, so it carries the same tag at both; the `part_` prefix names
/// the SEAM, not evaluation.
pub fn resolve_fault_tag(fault: &pncad::document::ResolveFault) -> &'static str {
    use pncad::document::ResolveFault as R;
    match fault {
        R::NotHeld => "part_not_held",
        R::EpsilonSeam => "part_epsilon_seam",
        R::Unresolved => "part_unresolved",
    }
}

/// The stable tag for a document-snapshot invariant refusal — the
/// inner arm of [`PersistError::Snapshot`].
///
/// One arm per invariant the parsed (or in-memory) snapshot can break,
/// each naming a different one. The arm's own payload is node ids,
/// names and counts the snapshot door owns; the word is what the
/// persistence door carries out.
///
/// Its variable-kind words are the ones [`edit_error_tag`] mints,
/// pinned by `tests::the_edit_and_snapshot_maps_agree_on_the_var_read_words`.
pub fn snapshot_error_tag(err: &SnapshotError) -> &'static str {
    match err {
        SnapshotError::NodeNotMinted { .. } => "node_not_minted",
        SnapshotError::StepIds { .. } => "step_ids",
        SnapshotError::SectionIds { .. } => "section_ids",
        SnapshotError::StrutIds { .. } => "strut_ids",
        SnapshotError::MintLogOrder { .. } => "mint_log_order",
        SnapshotError::NameReadNotMinted { .. } => "name_read_not_minted",
        SnapshotError::AppearanceReadNotABody { .. } => "appearance_read_not_a_body",
        SnapshotError::NameStepNotMinted { .. } => "name_step_not_minted",
        SnapshotError::OperandUnminted { .. } => "operand_unminted",
        SnapshotError::PlacementReadsNoSource { .. } => "placement_reads_no_source",
        SnapshotError::SourceReadKind { .. } => "source_read_kind",
        SnapshotError::SourceReadRank { .. } => "source_read_rank",
        SnapshotError::SelectionShape { .. } => "selection_shape",
        SnapshotError::SelectionBody { .. } => "selection_body",
        SnapshotError::PoseShape { .. } => "pose_shape",
        SnapshotError::Pose2Shape { .. } => "pose2_shape",
        SnapshotError::AxisLine { .. } => "axis_line",
        SnapshotError::PointElsewhere { .. } => "point_elsewhere",
        SnapshotError::ReadCycle { .. } => "read_cycle",
        SnapshotError::WitnessSite { .. } => "witness_site",
        SnapshotError::WitnessOnMissingNode { .. } => "witness_on_missing_node",
        SnapshotError::LabelOnMissingNode { .. } => "label_on_missing_node",
        SnapshotError::VarKind { .. } => "var_kind",
        SnapshotError::OutputSignature { .. } => "output_signature",
        SnapshotError::VarNotMinted { .. } => "var_not_minted",
        SnapshotError::NameOnMissingVar { .. } => "name_on_missing_var",
        SnapshotError::IndexSeat { .. } => "index_seat",
        SnapshotError::VarNameTwice { .. } => "var_name_twice",
        SnapshotError::TextIds { .. } => "text_ids",
        SnapshotError::ReaderOfUnmintedVar { .. } => "reader_of_unminted_var",
        SnapshotError::SlotVarKind { .. } => "slot_var_kind",
        SnapshotError::PayloadVarKind { .. } => "payload_var_kind",
        SnapshotError::AnonymousVarUnread { .. } => "anonymous_var_unread",
        SnapshotError::SharedVarNeedsName { .. } => "shared_var_needs_name",
        SnapshotError::ThreadsUnnamed { .. } => "threads_unnamed",
        SnapshotError::DefinitionReadsUnmintedVar { .. } => "definition_reads_unminted_var",
        SnapshotError::DefinitionVarKind { .. } => "definition_var_kind",
        SnapshotError::DefinitionCycle { .. } => "definition_cycle",
        SnapshotError::DefinitionTooLarge { .. } => "definition_too_large",
        SnapshotError::ProductRead { .. } => "product_read",
        SnapshotError::PickPath { .. } => "pick_path",
        SnapshotError::EpsilonInvalid { .. } => "epsilon_invalid",
        // A constraint whose id the mint log never minted, the
        // constraint's word for `node_not_minted`.
        SnapshotError::ConstraintNotMinted { .. } => "constraint_not_minted",
        SnapshotError::MateRefused { .. } => "mate_refused",
        SnapshotError::InputList { .. } => "input_list",
        SnapshotError::LoftShape { .. } => "loft_shape",
        SnapshotError::ObservedRead { .. } => "observed_read",
        SnapshotError::AssertionBound { .. } => "assertion_bound",
        SnapshotError::MetadataUnversioned { .. } => "metadata_unversioned",
    }
}

/// The stable tag for a persistence refusal (the v4
/// doors). `PersistError` DOES implement `Display`, so unlike the two
/// above the human message is real prose — the tag is still the
/// machine payload a caller branches on.
pub fn persist_error_tag(err: &PersistError) -> &'static str {
    match err {
        PersistError::NonFinite { .. } => "non_finite",
        PersistError::Distribution { .. } => "distribution",
        PersistError::DisplayUnit { .. } => "display_unit",
        PersistError::ProfileProgram { .. } => "profile_program",
        PersistError::Serialize { .. } => "serialize",
        PersistError::HeaderId { .. } => "header_id",
        PersistError::IdMismatch { .. } => "id_mismatch",
        PersistError::FileMissing { .. } => "file_missing",
        PersistError::FileMismatched { .. } => "file_mismatched",
        PersistError::FileUnnamed { .. } => "file_unnamed",
        PersistError::Parse { .. } => "parse",
        PersistError::Unreadable { .. } => "unreadable",
        // The document layer's own refusal, crossing whole: the word
        // here names the STAGE (a load refused), and WHICH dimension
        // check failed rides beside it as `inner_variant`, minted from
        // [`expr_dimension_error_tag`] — the same map the text door
        // draws `ParseError.kind` from. One vocabulary, three doors.
        PersistError::Dimension { .. } => "dimension",
        PersistError::IndexBeforeBinders { .. } => "index_before_binders",
        PersistError::Snapshot(_) => "snapshot",
        PersistError::ToleranceConflict { .. } => "tolerance_conflict",
        PersistError::ToleranceInvalid { .. } => "tolerance_invalid",
    }
}

/// The stable tag for a WORKSPACE refusal.
///
/// `WorkspaceError` implements `Display`, so the human message is the
/// store's own prose and this is the branchable discriminant — the
/// [`persist_error_tag`] treatment.
///
/// The four wrapping arms keep their own tag rather than carrying the
/// inner [`PersistError`]'s through: the STAGE is the discriminant a
/// caller branches on (a file whose header refused is a different
/// situation from one whose body did), and it is what would be lost
/// by flattening. A caller wanting the inner refusal reads it from
/// the message, exactly as before.
///
/// Exhaustive, per this module's rule, and here that rule is doing
/// real work: only one door raises a `WorkspaceError` into Python
/// today, and its message would be perfectly true under any label —
/// so a mislabelled variant is invisible from Python and invisible in
/// CI. The map is what makes the label a fact about the value instead
/// of a fact about which door happened to raise it.
pub fn workspace_error_tag(err: &WorkspaceError) -> &'static str {
    match err {
        WorkspaceError::Io { .. } => "io",
        WorkspaceError::DuplicateId { .. } => "duplicate_id",
        WorkspaceError::Header { .. } => "header",
        WorkspaceError::UnknownId { .. } => "unknown_id",
        WorkspaceError::Load { .. } => "load",
        WorkspaceError::Pin { .. } => "pin",
        WorkspaceError::NotHeld { .. } => "not_held",
        WorkspaceError::VersionHash { .. } => "version_hash",
        WorkspaceError::StoreFormat { .. } => "store_format",
        WorkspaceError::WouldDropHead { .. } => "would_drop_head",
        WorkspaceError::HeadMoved { .. } => "head_moved",
        WorkspaceError::Save { .. } => "save",
        WorkspaceError::SaveWouldDuplicateId { .. } => "save_would_duplicate_id",
        WorkspaceError::SaveWouldReplaceDocument { .. } => "save_would_replace_document",
        WorkspaceError::SaveTargetNotInStore { .. } => "save_target_not_in_store",
        WorkspaceError::RandomnessUnavailable { .. } => "randomness_unavailable",
        WorkspaceError::Update { .. } => "update",
    }
}

/// The stable tag for a STEP IMPORT refusal.
///
/// The human message is the importer's own prose naming the entity id
/// and line, rendered at the import door (`StepImportError::render`);
/// this is the branchable discriminant. Every arm is reachable through
/// `import_step` on some input, unlike [`workspace_error_tag`]'s door
/// — a caller distinguishing a malformed file from an unsupported
/// entity from a tier refusal has no other way to do it, because the
/// id and line live in prose. The arm COUNT is not
/// written here: it is this function's own arm list.
///
/// The nested arms keep their own tag rather than carrying the inner
/// refusal's through: what the caller branches on is which STAGE of
/// the import refused, and the inner error is in the message.
pub fn step_import_error_tag(err: &StepImportError) -> &'static str {
    match err {
        StepImportError::Syntax { .. } => "syntax",
        StepImportError::DanglingReference { .. } => "dangling_reference",
        StepImportError::WrongEntityType { .. } => "wrong_entity_type",
        StepImportError::MalformedRecord { .. } => "malformed_record",
        StepImportError::UnsupportedEntity { .. } => "unsupported_entity",
        StepImportError::UnsupportedUnit { .. } => "unsupported_unit",
        StepImportError::NothingToImport => "nothing_to_import",
        StepImportError::Structure { .. } => "structure",
        StepImportError::MissingUncertainty => "missing_uncertainty",
        StepImportError::InvalidEpsOverride { .. } => "invalid_eps_override",
        StepImportError::UnbandedUncertainty { .. } => "unbanded_uncertainty",
        StepImportError::MalformedReal { .. } => "malformed_real",
        StepImportError::Topology { .. } => "topology",
        StepImportError::Assembly { .. } => "assembly",
        StepImportError::Adoption { .. } => "adoption",
        StepImportError::WallColumnStructure { .. } => "wall_column_structure",
        StepImportError::RecognitionAmbiguous { .. } => "recognition_ambiguous",
        StepImportError::Join { .. } => "join",
        StepImportError::Merge { refusal, .. }
            if matches!(
                **refusal,
                pncad::topo::MergeCoplanarError::ClassUnheld { .. }
            ) =>
        {
            "class_unheld"
        }
        StepImportError::Merge { .. } => "merge",
        StepImportError::SingularityUndecided { .. } => "singularity_undecided",
        StepImportError::SingularitySideUndecided { .. } => "singularity_side_undecided",
        StepImportError::SingularityMeetUnread { .. } => "singularity_meet_unread",
        StepImportError::Interpretation { .. } => "interpretation",
        StepImportError::Placement { .. } => "placement",
        StepImportError::Instance { .. } => "instance",
        StepImportError::C0KnotUnsplit { .. } => "c0_knot_unsplit",
        StepImportError::NotYetSupported { .. } => "not_yet_supported",
        StepImportError::BuildEscalated { .. } => "build_escalated",
        StepImportError::BuildSpent { .. } => "build_spent",
        StepImportError::PlacementsCrossed { .. } => "placements_crossed",
        StepImportError::UsesUnplaced { .. } => "uses_unplaced",
        StepImportError::AssemblySpent { .. } => "assembly_spent",
        StepImportError::TierInvalid { .. } => "tier_invalid",
    }
}

/// The stable tag for the analytic kind a stage-1 recognition
/// estimator DECLINED on — what `StepImportError::RecognitionAmbiguous`
/// carries.
///
/// The carrier's arm does not forward to this one and that is the
/// decision, the `mesh_index` shape: `recognition_ambiguous` names
/// the CONDITION — no answer exists at the interpretation budget —
/// and a caller branching on the import's refusal ladder needs that
/// word to stay put. Which kind's estimator declined is a second
/// question, answered beside the tag rather than in place of it,
/// because the two lead different places: a plane that will not
/// certify is a flatness question at ε_in, a cylinder that will not is
/// an ill-conditioned axis and wants more of the patch.
///
/// The match is exhaustive, so a new promotable kind recognised
/// kernel-side stops this crate compiling instead of arriving under
/// one of these words. The face and surface entity ids and the
/// conditioning margin stay in the kernel's own `Display`, which is
/// where they already were.
pub fn promoted_kind_tag(kind: &PromotedKind) -> &'static str {
    match kind {
        PromotedKind::Plane => "plane",
        PromotedKind::Cylinder => "cylinder",
        PromotedKind::Cone => "cone",
        PromotedKind::Sphere => "sphere",
        PromotedKind::Torus => "torus",
    }
}

/// The stable tag for WHICH structure normalization a successful
/// import re-minted — `StructureNormalization::kind`, on the success
/// side of the same door.
///
/// The carrier is a value here rather than a refusal, and the rule is
/// the one that decided `promoted_kind_tag`: the payload's category
/// follows what its carrier does at the crossing. `ImportReport`
/// crosses the record as frozen rows projecting every field, so this
/// discriminant crosses as one of those fields — a word beside the
/// entity id and the two censuses, never in place of them.
///
/// `SurfacePromotion` does NOT fold its payload into the word. Which
/// analytic kind certified is [`promoted_kind_tag`]'s question and is
/// answered at `promoted_to` beside this one, so a caller reading
/// "the file's NURBS patch was adopted as an analytic surface" reads
/// one word whichever kind it was, and the residual that certifies it
/// is a number rather than a spelling.
///
/// The match is exhaustive, so a normalization minted kernel-side
/// stops this crate compiling instead of arriving under one of these
/// words. `chart_singularity_vertex` keeps its disposition beside the
/// word too ([`singularity_found_tag`]).
pub fn normalization_kind_tag(kind: &NormalizationKind) -> &'static str {
    match kind {
        NormalizationKind::EdgeFreeSphere => "edge_free_sphere",
        NormalizationKind::ChartSingularityVertex { .. } => "chart_singularity_vertex",
        NormalizationKind::SeamlessPeriodicBand => "seamless_periodic_band",
        NormalizationKind::SurfacePromotion { .. } => "surface_promotion",
        NormalizationKind::CollapsedSideMadeOne { .. } => "collapsed_side_made_one",
        NormalizationKind::JoinedEdges => "joined_edges",
        NormalizationKind::MergedFaces => "merged_faces",
        NormalizationKind::EdgeSplitAtC0Knot => "edge_split_at_c0_knot",
        NormalizationKind::FaceSplitAtC0Knot => "face_split_at_c0_knot",
        NormalizationKind::PlacementSnappedToIdentity { .. } => "placement_snapped_to_identity",
        NormalizationKind::PlacementReadAsStated { .. } => "placement_read_as_stated",
        NormalizationKind::OneRecord { .. } => "one_record",
        NormalizationKind::Snapped { .. } => "snapped",
        NormalizationKind::CurvePromoted { .. } => "curve_promoted",
        NormalizationKind::VertexBuilt { .. } => "vertex_built",
        NormalizationKind::CarrierBuilt { .. } => "carrier_built",
    }
}

/// The stable tag for the snap catalogue's relation whose construction
/// moved a surface — `NormalizationKind::Snapped`'s payload, at
/// `relation` beside the record's `kind` word.
///
/// The match is exhaustive, so a fourth relation stops this crate
/// compiling instead of arriving under one of these three words.
pub fn snap_relation_tag(relation: &SnapRelation) -> &'static str {
    match relation {
        SnapRelation::Coaxial => "coaxial",
        SnapRelation::Tangent => "tangent",
        SnapRelation::AxisNormal => "axis_normal",
    }
}

/// The stable tag for where a file put a chart singularity that import
/// made a vertex — `NormalizationKind::ChartSingularityVertex`'s
/// payload, which crosses at `singularity` beside the record's `kind`
/// word rather than folded into it, as `surface_promotion`'s does.
///
/// The match is exhaustive, so a third disposition stops this crate
/// compiling instead of arriving under one of these two words.
pub fn singularity_found_tag(found: &SingularityFound) -> &'static str {
    match found {
        SingularityFound::Interior => "interior",
        SingularityFound::InsideEdge => "inside_edge",
    }
}

/// The stable tag for the analytic kind a CURVE carrier was promoted
/// to — `CurvePromotion::kind`.
///
/// The exhaustive match is why it is a map rather than a literal:
/// the recognizer's kinds (the line's #388 follow-up landed, and open
/// arcs promote as `circle`; the named exclusions — ellipse, helix —
/// are still to come) each land here when their follow-up does, and
/// each stops this crate compiling until it has a word of its own.
pub fn promoted_curve_kind_tag(kind: &PromotedCurveKind) -> &'static str {
    match kind {
        PromotedCurveKind::Circle => "circle",
        PromotedCurveKind::Line => "line",
    }
}

/// The stable tag for why a shape was returned without a record that the
/// import passed over (`PassedOver::why`).
pub fn passed_over_tag(why: PassedOverWhy) -> &'static str {
    match why {
        PassedOverWhy::Restated => "restated",
        PassedOverWhy::Linked => "linked",
        PassedOverWhy::NoMaterial => "no_material",
        PassedOverWhy::NotThePartsShape => "not_the_parts_shape",
        PassedOverWhy::Unheld => "unheld",
        PassedOverWhy::StatesNoPlace => "states_no_place",
        PassedOverWhy::NoShapeRead => "no_shape_read",
        PassedOverWhy::PlacedMoreOften => "placed_more_often",
        PassedOverWhy::Unknown => "unknown",
    }
}

/// The stable tag for a document-layer export refusal
/// (`pncad::export::step_for_node`'s error).
pub fn export_error_tag(err: &pncad::export::ExportError) -> &'static str {
    use pncad::export::ExportError as E;
    match err {
        E::Standing(standing) => match standing {
            NodeStanding::NotInDocument { .. } => "unknown_node",
            NodeStanding::NotAsked { .. } => "node_not_evaluated",
            NodeStanding::Failed { .. } => "node_failed",
            NodeStanding::Poisoned { .. } => "poisoned",
            // A family of anything but bodies exports no body.
            NodeStanding::Members { .. } => "not_a_body",
        },
        E::NotABody { .. } => "not_a_body",
        E::EmptyBoolean { .. } => "empty_boolean",
        E::Compose(_) => "compose_refused",
        E::Step(_) => "step_refused",
        E::Product(inner) => product_error_tag(inner),
    }
}

/// The stable tag for a whole-document product refusal
/// (`editor_core::product`'s error).
pub fn product_error_tag(err: &pncad::document::ProductError) -> &'static str {
    use pncad::document::ProductErrorKind as K;
    match err.kind() {
        K::EvaluationOfAnotherDocument => "evaluation_of_another_document",
        K::UnknownNode => "unknown_node",
        K::ReadFailed => "read_failed",
        K::ReadPoisoned => "read_poisoned",
        K::ReadRefused => "read_refused",
        K::EmptyProduct => "empty_product",
        K::StrandedProduct => "stranded_product",
        K::ProductOutsideWorld => "product_outside_world",
        K::Frame => "frame_refused",
        K::Graft => "graft_refused",
        K::ProductInvalid => "product_invalid",
        K::ContactLineage => "contact_lineage",
    }
}

/// The stable tag for an expression-constructor refusal
/// (`Formula::literal`'s own error type, matched rather than
/// pre-checked).
pub fn expr_dimension_error_tag(err: &DimensionError) -> &'static str {
    match err {
        DimensionError::ThreadLengthOther { .. } => "thread_length_other",
        DimensionError::Mismatch { .. } => "mismatch",
        DimensionError::MulNeedsScalar { .. } => "mul_needs_scalar",
        DimensionError::DivNeedsScalarDivisor { .. } => "div_needs_scalar_divisor",
        DimensionError::TrigNeedsAngle { .. } => "trig_needs_angle",
        DimensionError::CountNeedsExplicitPromotion { .. } => "count_needs_explicit_promotion",
        DimensionError::NotCount { .. } => "not_count",
        DimensionError::LiteralCountIsInteger => "count_is_integer",
        DimensionError::NonFiniteLiteral => "non_finite",
        DimensionError::CountOutOfRange => "count_out_of_range",
        DimensionError::CountNotWhole => "count_not_whole",
        DimensionError::DisplayUnitMismatch { .. } => "display_unit_mismatch",
        DimensionError::UnknownDisplayUnit { .. } => "unknown_display_unit",
        DimensionError::NestedTooDeep { .. } => "nested_too_deep",
        DimensionError::ConstantOutOfRange { .. } => "constant_out_of_range",
        DimensionError::RatioNotReduced { .. } => "ratio_not_reduced",
    }
}

/// The stable tag for a display-formatter refusal (`Length.format` /
/// `Angle.format`).
///
/// One arm today, and the map exists anyway for the reason every
/// other one does: the tag is the branchable interface, and a SECOND
/// arm arriving must break this build rather than reach a caller
/// untagged. A one-arm `match` with no wildcard IS that alarm, at the
/// size this refusal happens to be.
///
/// The tag is `non_finite`, deliberately the same string
/// [`expr_dimension_error_tag`] uses for `NonFiniteLiteral`. Two
/// layers refuse the same fact — a float that is NaN or ±∞ — on
/// opposite doors (one on the way INTO a recipe, one on the way OUT
/// to a human), and a caller branching on the tag is asking what went
/// wrong, not which layer said so; the exception CLASS already
/// answers the second question.
pub fn fmt_quantity_error_tag(err: &FmtQuantityError) -> &'static str {
    match err {
        FmtQuantityError::NonFinite { .. } => "non_finite",
    }
}

/// The stable tag for an expression TEXT-door refusal (`parse_formula`).
///
/// The `Dimension` arm keeps a tag of its OWN rather than borrowing
/// the inner refusal's: what refused is the parse, at a byte offset
/// the inner `DimensionError` does not carry. The inner tag crosses
/// beside it as the exception's `kind`
/// ([`expr_dimension_error_tag`]), so a caller who wants to branch on
/// WHICH reduction was refused still can.
pub fn parse_error_tag(err: &ParseError) -> &'static str {
    match err {
        ParseError::UnexpectedChar { .. } => "unexpected_char",
        ParseError::UnexpectedEnd { .. } => "unexpected_end",
        ParseError::UnexpectedToken { .. } => "unexpected_token",
        ParseError::TrailingInput { .. } => "trailing_input",
        ParseError::MalformedNumber { .. } => "malformed_number",
        ParseError::IntegerOverflow { .. } => "integer_overflow",
        ParseError::RatioPartNotInteger { .. } => "ratio_part_not_integer",
        ParseError::UnknownUnit { .. } => "unknown_unit",
        ParseError::UnknownFunction { .. } => "unknown_function",
        ParseError::WrongArity { .. } => "wrong_arity",
        ParseError::UnknownSizeLength { .. } => "unknown_size_length",
        ParseError::UnknownParam { .. } => "unknown_param",
        ParseError::NoNumber { .. } => "no_number",
        ParseError::Dimension { .. } => "dimension",
    }
}

/// The stable tag for a name an expression door could not read against
/// its document (`Doc.eval` / `Doc.eval_count` lower a formula before
/// evaluating it): a name no variable holds, or one held at another
/// kind than the formula reads it at. Raised as `EvalError`, beside
/// [`eval_error_tag`]'s refusals, since it is the evaluation door that
/// refuses it.
pub fn name_fault_tag(fault: &pncad::document::NameFault) -> &'static str {
    match fault.why {
        pncad::document::Unlowered::Unheld => "unlowered_name",
        pncad::document::Unlowered::Kind { .. } => "var_kind_mismatch",
    }
}

/// The stable tag for a fresh-table read a formula makes outside the
/// edit whose table it reads: the edit door's own words for it
/// ([`edit_error_tag`]'s `fresh_unheld` and `fresh_kind`).
pub fn fresh_fault_tag(fault: &pncad::document::FreshFault) -> &'static str {
    match fault.held {
        None => "fresh_unheld",
        Some(_) => "fresh_kind",
    }
}

/// The stable tag for a formula that does not lower: a name
/// ([`name_fault_tag`]), a fresh-table read ([`fresh_fault_tag`]), or a
/// written quantity where nothing mints its variable.
pub fn lower_fault_tag(fault: &pncad::document::LowerFault) -> &'static str {
    match fault {
        pncad::document::LowerFault::Name(fault) => name_fault_tag(fault),
        pncad::document::LowerFault::Fresh(fault) => fresh_fault_tag(fault),
        pncad::document::LowerFault::Quantity { .. } => "quantity_unminted",
    }
}

/// The stable tag for an evaluation refusal (`eval` / `eval_count`).
///
/// Note what is NOT here: division by zero and out-of-domain trig.
/// The evaluator has no branches to hide a numeric domain behind, so
/// those follow the kernel's poison-value policy through the scalar
/// and reach a caller as `non_finite_result` — on the finished VALUE,
/// at the end of the evaluation, rather than at the operation.
pub fn eval_error_tag(err: &EvalError) -> &'static str {
    match err {
        EvalError::UnresolvedVar { .. } => "unresolved_var",
        EvalError::OutputRead { .. } => "output_read",
        EvalError::NoThread(_) => "no_thread",
        EvalError::ThreadLengthNotPositive { .. } => "thread_length_not_positive",
        EvalError::VarKindMismatch { .. } => "var_kind_mismatch",
        EvalError::DefinitionRefused { .. } => "definition_refused",
        EvalError::IndexOutsideMember { .. } => "index_outside_member",
        EvalError::ModByNonPositive(_) => "mod_by_non_positive",
        EvalError::CountExprInContinuousEval => "count_expr_in_continuous_eval",
        EvalError::ContinuousExprInCountEval { .. } => "continuous_expr_in_count_eval",
        EvalError::CountOverflow => "count_overflow",
        EvalError::CountToScalarOutOfRange(_) => "count_to_scalar_out_of_range",
        EvalError::NonFiniteResult => "non_finite_result",
        EvalError::Unlowered(fault) => lower_fault_tag(fault),
    }
}

/// The stable tag for a tessellation refusal.
///
/// Like every other map in this module the tag carries the branchable
/// discriminant beside the kernel's own `Display` prose, which is the
/// human message — the split [`persist_error_tag`] documents.
///
/// The arena keys the arms carry (`FaceKey`, `EdgeKey`) do NOT cross:
/// the whole curation exists to keep them unnameable, so the payload a
/// caller reads is the arms' NUMBERS and prose notes.
pub fn tessellate_error_tag(err: &TessellateError) -> &'static str {
    match err {
        TessellateError::InvalidChordalTolerance { .. } => "invalid_chordal_tolerance",
        TessellateError::UnsupportedNurbsFace { .. } => "unsupported_nurbs_face",
        TessellateError::UnsupportedCurve { .. } => "unsupported_curve",
        TessellateError::DomainUnread { .. } => "domain_unread",
        TessellateError::MissingEntity { .. } => "missing_entity",
        TessellateError::ResolutionOverflow { .. } => "resolution_overflow",
        TessellateError::StepNotPositive { .. } => "step_not_positive",
        TessellateError::CertificateExceeded { .. } => "certificate_exceeded",
        TessellateError::Triangulation { .. } => "triangulation",
        TessellateError::SelfTouchingTrimLoop { .. } => "self_touching_trim_loop",
        TessellateError::PinchWedge { .. } => "pinch_wedge",
        TessellateError::BoundaryBoundsNoRegion { .. } => "boundary_bounds_no_region",
        TessellateError::ChordedLoopsDoNotBoundFace { .. } => "chorded_loops_do_not_bound_face",
        TessellateError::OuterLoopEnclosesNoArea { .. } => "outer_loop_encloses_no_area",
        TessellateError::Band { .. } => "tolerance_band_unformable",
        TessellateError::TrimLoopOrientation { .. } => "trim_loop_orientation",
        TessellateError::FoldedTriangle { .. } => "folded_triangle",
        TessellateError::ChordLensUncut { .. } => "chord_lens_uncut",
        TessellateError::TieChainsApart { .. } => "tie_chains_apart",
        TessellateError::UnresolvedWinding { .. } => "unresolved_winding",
        TessellateError::SphereTrimShape { .. } => "sphere_trim_shape",
    }
}

/// The stable tag for an STL writer refusal.
pub fn stl_error_tag(err: &StlError) -> &'static str {
    match err {
        StlError::NoTriangles => "no_triangles",
        StlError::DegenerateTriangle { .. } => "degenerate_triangle",
        StlError::TooManyTriangles { .. } => "too_many_triangles",
        StlError::Io(_) => "io",
    }
}

/// The stable tag for a mesh the STL writers' door refuses
/// (`mesh::read_bounds`): what failed in the first solid that bounds no
/// region. One namespace with [`stl_error_tag`]'s, on the same class.
pub fn boundary_failure_tag(err: &pncad::mesh::Unbounded) -> &'static str {
    use pncad::mesh::BoundaryFailure as F;
    match err.failure {
        F::IndexOutOfRange { .. } => "index_out_of_range",
        F::NotFinite { .. } => "not_finite",
        F::Edge { .. } => "unbalanced_edge",
        F::Winding { .. } => "winding",
        F::Side { .. } => "triangle_side",
    }
}

/// The stable tag for an ASCII solid-name refusal.
///
/// One namespace with [`stl_error_tag`]'s: a Python caller passes the
/// name as a `str` keyword argument, so the newtype's refusal and the
/// writer's arrive on the same exception class and must stay
/// distinguishable. The `solid_name_` prefix is what keeps them so.
pub fn solid_name_error_tag(err: &SolidNameError) -> &'static str {
    match err {
        SolidNameError::Unrepresentable { .. } => "solid_name_unrepresentable",
    }
}

/// The stable tag for a binary-header refusal, in
/// [`stl_error_tag`]'s namespace for the same reason.
pub fn binary_header_error_tag(err: &BinaryHeaderError) -> &'static str {
    match err {
        BinaryHeaderError::TooLong { .. } => "binary_header_too_long",
        BinaryHeaderError::SniffsAscii => "binary_header_sniffs_ascii",
    }
}

/// The stable tag for why the at-rest check could not look
/// ([`AtRestEvidence`]): a finding, loud and refusing at no severity,
/// never an exception.
pub fn at_rest_evidence_tag(evidence: &AtRestEvidence) -> &'static str {
    match evidence {
        AtRestEvidence::NoLane(_) => "no_lane",
        AtRestEvidence::AddedUndecided { .. } => "added_undecided",
        AtRestEvidence::Malformed(_) => "malformed",
        AtRestEvidence::InsideArrival(_) => "inside_arrival",
        AtRestEvidence::NotGathered(_) => "not_gathered",
        AtRestEvidence::CapReached { .. } => "cap_reached",
        AtRestEvidence::Carried(_) => "carried",
    }
}

/// The stable tag for why an interference has no site.
pub fn unlocalized_tag(why: &Unlocalized) -> &'static str {
    match why {
        Unlocalized::Refused { .. } => "refused",
        Unlocalized::Empty => "empty",
        Unlocalized::Unnamed => "unnamed",
        Unlocalized::Lane => "lane",
        Unlocalized::Containment { .. } => "containment",
    }
}

/// The stable tag for a split refusal.
pub fn split_error_tag(err: &SplitError) -> &'static str {
    match err {
        SplitError::EmptyCut => "empty_cut",
        SplitError::UnknownCutNode { .. } => "unknown_cut_node",
        SplitError::PartIdCollides { .. } => "part_id_collides",
        SplitError::SeveredEdge { .. } => "severed_edge",
        SplitError::RemainderReadUncarried { .. } => "remainder_read_uncarried",
        SplitError::ProductReadSevered { .. } => "product_read_severed",
        SplitError::NamedReadUncarried { .. } => "named_read_uncarried",
        SplitError::CutsTheWorld => "cuts_the_world",
        SplitError::NoMaterial { .. } => "no_material",
        SplitError::UncutVarReference { .. } => "uncut_var_reference",
        SplitError::SpaceStraddlesCut { .. } => "space_straddles_cut",
        SplitError::DefinitionStraddlesCut { .. } => "definition_straddles_cut",
        SplitError::UnresolvedVarCrossesCut { .. } => "unresolved_var_crosses_cut",
        SplitError::PartNameReachesRemainder { .. } => "part_name_reaches_remainder",
        SplitError::NameStraddlesCut { .. } => "name_straddles_cut",
        SplitError::NameOnDroppedStep { .. } => "name_on_dropped_step",
        SplitError::NameOnDroppedSection { .. } => "name_on_dropped_section",
        SplitError::NameOnDroppedStrut { .. } => "name_on_dropped_strut",
        SplitError::LoftOnDroppedStep { .. } => "loft_on_dropped_step",
        SplitError::BodyNameCrossesCut { .. } => "body_name_crosses_cut",
        SplitError::NameOutsidePartWorld { .. } => "name_outside_part_world",
        SplitError::Pin { .. } => "split_pin",
        SplitError::PartEdit { .. } => "part_edit",
        SplitError::RemainderEdit { .. } => "remainder_edit",
        SplitError::Stopped(_) => "stopped",
    }
}

/// The stable tag for an inline refusal.
///
/// `Unresolved` delegates to the seam vocabulary [`node_error_tag`] reads
/// through [`resolve_fault_tag`]: inline crosses the SAME document
/// seam evaluation does, and a pin not held refused here is the pin
/// not held refused there. One vocabulary, so a caller who learned to
/// read `part_not_held` off an evaluation reads it here too.
pub fn inline_error_tag(err: &InlineError) -> &'static str {
    match err {
        InlineError::UnknownNode { .. } => "unknown_node",
        InlineError::NotAnInstance { .. } => "not_an_instance",
        InlineError::UnplaceablePart { .. } => "unplaceable_part",
        InlineError::Unresolved { failure } => resolve_fault_tag(&failure.fault),
        InlineError::EpsilonSeam { .. } => "epsilon_seam",
        InlineError::PartCarriesMetadata { .. } => "part_carries_metadata",
        InlineError::VarNameConflict { .. } => "var_name_conflict",
        InlineError::UnreadInPart { .. } => "unread_in_part",
        InlineError::UnreadUncarried { .. } => "unread_uncarried",
        InlineError::UnresolvedVarCrossesCut { .. } => "unresolved_var_crosses_cut",
        InlineError::SelectionSpansMembers { .. } => "selection_spans_members",
        InlineError::InstanceBodyNameReferenced { .. } => "instance_body_name_referenced",
        InlineError::StrandedPartName { .. } => "stranded_part_name",
        InlineError::StrandedPartRead { .. } => "stranded_part_read",
        InlineError::NameOnDroppedStep { .. } => "name_on_dropped_step",
        InlineError::NameOnDroppedSection { .. } => "name_on_dropped_section",
        InlineError::NameOnDroppedStrut { .. } => "name_on_dropped_strut",
        InlineError::LoftOnDroppedStep { .. } => "loft_on_dropped_step",
        InlineError::Edit { .. } => "inline_edit",
    }
}

/// The stable tag for why a `flatten` refactoring refused.
pub fn flatten_error_tag(err: &FlattenError) -> &'static str {
    match err {
        FlattenError::UnknownNode { .. } => "unknown_node",
        FlattenError::NotAPlacement { .. } => "not_a_placement",
        FlattenError::NotTheIdentity { .. } => "not_the_identity",
        FlattenError::NotANewSpace { .. } => "not_a_new_space",
        FlattenError::SpaceShared { .. } => "space_shared",
        FlattenError::ReadUncarried { .. } => "read_uncarried",
        FlattenError::SelectionSpansMembers { .. } => "selection_spans_members",
        FlattenError::BothNamed { .. } => "both_named",
        FlattenError::ProductOfMember { .. } => "product_of_member",
        FlattenError::PickOfMember { .. } => "pick_of_member",
        FlattenError::PickOfNoPiece { .. } => "pick_of_no_piece",
        FlattenError::MemberNameUncarried { .. } => "member_name_uncarried",
        FlattenError::AppearanceUncarried { .. } => "appearance_uncarried",
        FlattenError::UnreadUncarried { .. } => "unread_uncarried",
        FlattenError::Edit { .. } => "flatten_edit",
    }
}

/// The stable tag for a whole-document pin update's refusal.
pub fn update_error_tag(err: &UpdateError) -> &'static str {
    match err {
        UpdateError::NoSuchReference { .. } => "no_such_reference",
        UpdateError::AlreadyPinned { .. } => "already_pinned",
    }
}

/// The stable tag for the KERNEL half of a read-back refusal — the
/// carrier read itself, once a name has resolved.
///
/// `dangling_entity` is the caller's stale or foreign handle; a key a
/// live record names always resolves kernel-side (D2 row 4), so it is
/// the one dangling tag. The match is exhaustive, not `..`, so an arm
/// added kernel-side stops this crate compiling — the drift alarm
/// `ReadbackError` not being `#[non_exhaustive]` gives.
pub fn readback_error_tag(err: &ReadbackError) -> &'static str {
    match err {
        ReadbackError::Dangling { .. } => "dangling_entity",
        ReadbackError::NoCanonicalFrame { .. } => "no_canonical_frame",
        ReadbackError::NoCarrier => "no_carrier",
        ReadbackError::PendingSurface { .. } => "pending_surface",
    }
}

/// The stable tag for a read-back door's refusal.
///
/// The `Readback` arm forwards [`readback_error_tag`] rather than
/// wrapping it: a caller branches on which invariant broke, and
/// "the carrier stores no canonical frame" is that fact whether it
/// is reached through a name or through a key.
pub fn interrogate_error_tag(err: &InterrogateError) -> &'static str {
    match err {
        InterrogateError::Standing(standing) => node_standing_tag(standing),
        InterrogateError::NoSuchName => "no_such_name",
        InterrogateError::Ambiguous { .. } => "ambiguous",
        InterrogateError::WrongKind { .. } => "wrong_kind",
        InterrogateError::WholeBody => "whole_body",
        InterrogateError::NoBodies { .. } => "no_bodies",
        InterrogateError::NoSuchBody { .. } => "no_such_body",
        InterrogateError::SeveralOutputs { .. } => "several_outputs",
        InterrogateError::Readback(err) => readback_error_tag(err),
    }
}

/// **The stable tag for every `EvaluationError.reason`** — the whole
/// vocabulary of the evaluation door, in one exhaustive map.
///
/// The evaluation door has no kernel enum to match on: every other
/// map here keys off a refusal the kernel minted, and this one keys
/// off [`EvalReason`], which is this crate's own decision about what
/// "the node produced no value" can mean. The enum is declared beside
/// the error taxonomy in `crate::errors` and its map is here, which
/// splits one concept across two files — a constraint of the
/// INSTRUMENT rather than a claim about where the taxonomy belongs.
/// This file is read as DATA by the tag-table guard, whose recogniser
/// admits `use` items, `pub fn` tag maps and `pub const` tag words
/// and refuses everything else, so an `enum` written here stops that
/// guard dead. A `pub const fn` is refused too, and less legibly: the
/// reader strips `pub fn ` alone, so such a line is read as a `pub
/// const` and refused for not being a `&str`. Every map here is a
/// plain `pub fn` for that reason.
/// [`crate::errors::EvalReason`] says the rest.
///
/// **This map is the door's only mint.** The reason rides on the
/// CLASS — `errors::ErrorClass::Evaluation` carries an [`EvalReason`]
/// — so no raise of that class can be written without naming a
/// variant of the enum, and `py::typed_err` is what turns it into a
/// word. That is a property of the DOOR rather than of one function:
/// the three raise sites in `py/value.rs` and any raise written in a
/// file that does not exist yet reach this map the same way. What it
/// does not forbid is a site that ALSO passes a `reason` field of its
/// own; the minted word is attached last and wins, and a
/// `debug_assert` in `py::typed_err` names the site. So every word
/// the door can put on the wire is a literal on this page.
///
/// A node with no value answers through [`node_standing_tag`], except
/// the two words this door shipped before the ladder had one:
/// `unknown_node` for an id the document does not have, and
/// `poisoned`.
pub fn eval_reason_tag(reason: EvalReason) -> &'static str {
    match reason {
        EvalReason::WrongKind => "wrong_kind",
        EvalReason::EmptyBoolean => "empty_boolean",
        EvalReason::Standing(standing) => match standing {
            NodeStanding::NotInDocument { .. } => "unknown_node",
            NodeStanding::Poisoned { .. } => "poisoned",
            NodeStanding::NotAsked { .. }
            | NodeStanding::Members { .. }
            | NodeStanding::Failed { .. } => node_standing_tag(&standing),
        },
        // One word, whatever the run was doing: Python is handed a run at
        // its end, where a node that is owed was stopped before.
        EvalReason::Owed(Owed::Running | Owed::Waiting { .. } | Owed::Queued | Owed::Stopped) => {
            "node_not_evaluated"
        }
    }
}

/// The stable tag for a hit-test refusal — the ray door's own.
///
/// A standing answers [`node_standing_tag`]'s word.
///
/// `evaluation_of_another_document` is DI3's pairing refusal, the
/// same word the gather, the checks and the name-level edit door
/// already answer with: one fact — the index and the evaluation are
/// of two documents — so a caller that branches on it at one door
/// branches on it here. Its payload is two `DocumentId`s, which the
/// four projected fields do not carry and the message states, the
/// `product` door's convention.
///
/// `ambiguous` is the tie BETWEEN FACES: the front the run's band
/// leaves unordered names more than one face, so the door names them
/// all and chooses none. The word is the
/// one [`interrogate_error_tag`] already answers with for "this
/// denotes more than one thing" — one fact, one tag, whichever door a
/// caller meets it at — and its payload, the tied hits, crosses as
/// `hits` beside the tag.
///
/// `unnamed` is the BUG arm (spec D4): the node evaluated and the
/// entity has no name in its table. Its payload is an `EntityRef`,
/// which is an arena key plus a body index — the key does not cross
/// (G1), so what the Python side projects beside this tag is the
/// entity's KIND and its body index, which is the whole of the
/// diagnostic a bug report can act on.
pub fn hit_test_error_tag(err: &HitTestError) -> &'static str {
    match err {
        HitTestError::Standing(standing) => node_standing_tag(standing),
        HitTestError::EvaluationOfAnotherDocument { .. } => "evaluation_of_another_document",
        HitTestError::Ambiguous { .. } => "ambiguous",
        HitTestError::Unnamed { .. } => "unnamed",
        HitTestError::AcrossSpaces { .. } => "across_spaces",
    }
}

/// The stable tag for a node's standing, under the ladder's own words:
/// `node_not_evaluated`, `node_failed`, `node_poisoned`,
/// `node_members`.
///
/// The one spelling the hit test, the pick index, the name lookup and
/// the read-back doors answer with, so a caller that branches on a
/// failed node at one of them branches on it at every one. The
/// export, resolution, product and checks doors keep the words they
/// shipped with (`unknown_node`/`node_failed`/`poisoned`, `target_*`,
/// `unknown_node`/`piece_*`, `placement_without_value`) and map the same
/// standing onto them; the evaluation door reads this map except for
/// its own `unknown_node` and `poisoned` ([`eval_reason_tag`]).
///
/// `node_not_evaluated` is an id not in the document here, or a node that
/// a run of some nodes alone was not asked for. A run that
/// stopped before the node is refused before any of these doors, by the
/// evaluation door and under the same word ([`eval_reason_tag`]).
pub fn node_standing_tag(standing: &NodeStanding) -> &'static str {
    match standing {
        NodeStanding::NotInDocument { .. } => "node_not_evaluated",
        NodeStanding::NotAsked { .. } => "node_not_evaluated",
        NodeStanding::Members { .. } => "node_members",
        NodeStanding::Failed { .. } => "node_failed",
        NodeStanding::Poisoned { .. } => "node_poisoned",
    }
}

/// The stable tag for [`NameLookupError`], the name doors' refusal of
/// the whole call: the pairing word [`hit_test_error_tag`] answers
/// with, or the standing's.
pub fn name_lookup_error_tag(err: &NameLookupError) -> &'static str {
    match err {
        NameLookupError::EvaluationOfAnotherDocument(_) => "evaluation_of_another_document",
        NameLookupError::Standing(standing) => node_standing_tag(standing),
    }
}

/// The stable tag for a pick-index build refusal.
///
/// Two arms FORWARD rather than wrap, the
/// [`interrogate_error_tag`] convention: the
/// standing arrives under [`node_standing_tag`]'s words, and a
/// tessellation refusal arrives under the tessellator's own tag,
/// because "the chordal budget was not finite" is that fact whether it
/// is reached through `Body.tessellate` or through a pick index.
///
/// The `Index` arm does NOT forward, and that is a decision rather
/// than the absence one. `mesh_index` names which door's invariant
/// broke — the pick INDEX's, not the tessellator's and not the
/// evaluation's — and a caller branching on the standing ladder needs
/// that word to stay put. What the payload says underneath it is a
/// second question, answered beside the tag by
/// [`mesh_pick_error_tag`] rather than in place of it.
pub fn node_pick_error_tag(err: &NodePickError) -> &'static str {
    match err {
        NodePickError::Standing(standing) => node_standing_tag(standing),
        NodePickError::NotABody { .. } => "not_a_body",
        NodePickError::NoSuchBody { .. } => "no_such_body",
        NodePickError::Tessellate(err) => tessellate_error_tag(err),
        NodePickError::Index(_) => "mesh_index",
    }
}

/// The stable tag for the pick INDEX's own refusal — what
/// `NodePickError::Index` carries.
///
/// One arm today, and the map exists for the reason the header states
/// rather than for the branch it currently offers: the match is
/// exhaustive, so a second indexing invariant added kernel-side stops
/// this crate compiling instead of silently joining the first under
/// `mesh_index`. The carrier's word says WHICH door refused; this one
/// says which of that door's invariants broke.
///
/// The numbers the arm carries — patch, triangle and the out-of-range
/// position index — stay in the kernel's own `Display`, which is
/// where they already were.
pub fn mesh_pick_error_tag(err: &MeshPickError) -> &'static str {
    match err {
        MeshPickError::PositionOutOfRange { .. } => "position_out_of_range",
    }
}

/// The stable status tag of a resolution VERDICT — a stored name's
/// standing at the next evaluation.
///
/// Not a refusal, and the only entry in this file that is not: every
/// name asked gets exactly one of these three, never a raise. The tag
/// is here anyway for the reason the header states — it is the
/// discriminant a caller branches on, and this file compiles in
/// hosted CI where `py/resolve.rs` does not, so the exhaustive match
/// is where the drift alarm can actually fire.
///
/// **The three words carry the RECOURSE, which is the whole point of
/// keeping them three.** `resolved` needs none. `failed` means the
/// name does not denote in this evaluation and will not come back on
/// its own — the repair is an explicit rebind. `indeterminate` means
/// the NAME is fine and the RUN is not: the minting node failed, was
/// poisoned, or never evaluated, so the reference is unanswerable
/// right now and resolves again when that node does. Collapsing the
/// last two would tell a user to rebind a name that never broke.
///
/// Lower-case snake, the spelling every other tag in this file uses.
/// `Verdict.status` — the other value-carried discriminant in these
/// bindings — capitalizes instead; that divergence predates this and
/// is not repaired here, because a shipped tag value is an interface.
///
/// **What this tag does not reach is the failure's own arm**, and
/// that is a split rather than a gap: [`resolve_error_tag`] and
/// [`resolve_indeterminate_tag`] answer it, and the Python side
/// carries both words — the state on `status`, the arm on `variant`.
/// Keeping them apart is what keeps `status` a three-word vocabulary
/// a caller can exhaust.
pub fn resolution_status_tag(verdict: &Resolution) -> &'static str {
    match verdict {
        Resolution::Resolved(_) => "resolved",
        Resolution::Failed(_) => "failed",
        Resolution::Indeterminate(_) => "indeterminate",
    }
}

/// The stable tag for WHICH failure a stored name met — the arm
/// underneath a `failed` verdict.
///
/// The three words are three REPAIRS, which is the reason the kernel
/// keeps the arms three and the reason they cross. `vanished`: the
/// minting node still evaluates and no table derives the name any
/// more, so the repair is a rebind onto whatever replaced it.
/// `ambiguous`: the name is tie-marked and the kernel will not pick
/// among equally-admissible candidates, so the repair is a refinement
/// — and it is the one arm where a caller has something to CHOOSE.
/// `node_gone`: the minting node left the document, so there is
/// nothing to refine and the rebind is onto a different feature.
///
/// The arms' own names, snake-cased, because the kernel's vocabulary
/// is the one a bug report and a UI should share.
///
/// What does NOT cross beside these is the diagnosis, the tombstone
/// and the tie witness: they are the editor's re-evaluation
/// telemetry, they are not carried through the façade, and the
/// candidate NAMES a caller would refine among already cross as
/// `offers`.
pub fn resolve_error_tag(err: &ResolveError) -> &'static str {
    match err {
        ResolveError::Vanished { .. } => "vanished",
        ResolveError::Ambiguous { .. } => "ambiguous",
        ResolveError::ReadGone { .. } => "read_gone",
        ResolveError::NodeGone { .. } => "node_gone",
    }
}

/// The stable tag for a resolve the door refuses — a question with no
/// table to ask (`pncad::select::ResolveRefusal`), raised typed rather
/// than answered: `read_not_an_output` shares its word with the select
/// door's arm of the same meaning.
pub fn resolve_refusal_tag(err: &pncad::select::ResolveRefusal) -> &'static str {
    match err {
        pncad::select::ResolveRefusal::ReadNotAnOutput { .. } => "read_not_an_output",
        pncad::select::ResolveRefusal::NodeNotHeld { .. } => "node_not_held",
    }
}

/// The stable tag for WHY a stored name is unanswerable this run —
/// the arm underneath an `indeterminate` verdict.
///
/// The name is fine in all three and the RUN is not, so no repair
/// here is a rebind; what the three words say is which node to look
/// at. `target_failed`: the minting node failed on its own account.
/// `target_poisoned`: it was poisoned by an upstream failure, so the
/// repair is further up than the node that mints the name.
/// `target_not_evaluated`: the evaluated document does not hold it.
/// [`resolve_owed_tag`] answers the same word for a stopped run.
pub fn resolve_indeterminate_tag(cause: &ResolveIndeterminate) -> &'static str {
    match cause.standing {
        NodeStanding::Failed { .. } => "target_failed",
        NodeStanding::Poisoned { .. } => "target_poisoned",
        NodeStanding::Members { .. } => "target_members",
        NodeStanding::NotInDocument { .. } => "target_not_evaluated",
        NodeStanding::NotAsked { .. } => "target_not_evaluated",
    }
}

/// The stable tag for a name asked of a run that stopped: the run never
/// reached the node, and re-evaluating is the whole of the recourse.
pub fn resolve_owed_tag(owed: Owed) -> &'static str {
    match owed {
        Owed::Running | Owed::Waiting { .. } | Owed::Queued | Owed::Stopped => {
            "target_not_evaluated"
        }
    }
}

/// The stable tag for a refusal of the advisory-check registry ITSELF
/// (DISCIPLINES-DESIGN DS6) — the checks could not be run.
///
/// A check that ran and disagreed is a FINDING and never reaches this
/// map; [`check_evidence_tag`] is that vocabulary. Keeping the two
/// namespaces apart is the report/gate posture at the tag level:
/// "not checked" and "checked and wrong" are different answers.
///
/// The `Product` arm names the stage that refused, and the message
/// carries the gather's own prose.
pub fn checks_error_tag(err: &ChecksError) -> &'static str {
    match err {
        ChecksError::Placement { .. } => "placement_without_value",
        // Named for the FACT, as `product_unavailable` is: the pair is
        // not a pair. It mirrors `ProductError`'s own arm, and the two
        // tags stay distinct because the doors are — one is the
        // gather's refusal of a foreign evaluation, this is the
        // registry's refusal of a foreign evaluation or subject.
        ChecksError::EvaluationOfAnotherDocument { .. } => "evaluation_of_another_document",
        ChecksError::Product { .. } => "product_unavailable",
        ChecksError::Canceled(_) => "canceled",
    }
}

/// The stable tag for one finding's evidence.
///
/// A VALUE's discriminant rather than a refusal's, on the
/// [`mate_fault_tag`] precedent: what a caller
/// branches on is which fact was found, and `Display` prose is not a
/// stable interface for that. It lives here, beside the refusal maps
/// and not in the PyO3 layer, so the exhaustive match compiles — and
/// the drift alarm fires — on the default no-Python build.
pub fn check_evidence_tag(evidence: &CheckEvidence) -> &'static str {
    match evidence {
        CheckEvidence::Connectedness { .. } => "connectedness",
        CheckEvidence::NotAtRest { .. } => "not_at_rest",
        CheckEvidence::UnprovenCoincidence { .. } => "unproven_coincidence",
        CheckEvidence::Interference { .. } => "interference",
        CheckEvidence::CarriedInterference { .. } => "carried_interference",
        CheckEvidence::CarriedCoincidence { .. } => "carried_coincidence",
        CheckEvidence::AtRest { .. } => "at_rest",
        CheckEvidence::Unused { .. } => "unused",
    }
}

/// The stable tag for what a coincidence row decided between its two
/// cells ([`pncad::document::coincidence::Relation`]).
pub fn coincidence_relation_tag(relation: pncad::document::coincidence::Relation) -> &'static str {
    use pncad::document::coincidence::Relation as R;
    match relation {
        R::SameOriented => "same_oriented",
        R::SameOpposite => "same_opposite",
        R::OnCarrier => "on_carrier",
        R::CommonFoot => "common_foot",
        R::Tangent { aligned: true } => "tangent",
        R::Tangent { aligned: false } => "cusp",
        R::SurfaceTangent => "surface_tangent",
        R::RimJunction => "rim_junction",
        R::Coaxial => "coaxial",
        R::SameRadius => "same_radius",
        R::AxesMeet => "axes_meet",
        R::CoRuled => "co_ruled",
        R::Meet => "meet",
    }
}

/// The stable tag for where a coincidence row was decided
/// ([`pncad::document::coincidence::DecisionSite`]).
pub fn decision_site_tag(site: pncad::document::coincidence::DecisionSite) -> &'static str {
    use pncad::document::coincidence::DecisionSite as S;
    match site {
        S::PlaneLadder => "plane_ladder",
        S::CarrierLadder => "carrier_ladder",
        S::TangentWitness => "tangent_witness",
        S::RimJunction => "rim_junction",
        S::CoaxialSphere => "coaxial_sphere",
        S::SphereOnTorusAxis => "sphere_on_torus_axis",
        S::CoaxialCylinderTorus => "coaxial_cylinder_torus",
        S::CoaxialTori => "coaxial_tori",
        S::CrossingCylinders => "crossing_cylinders",
        S::SplitOn => "split_on",
        S::BatteryTurn => "battery_turn",
        S::BatteryJoint => "battery_joint",
        S::BatterySupportAxis => "battery_support_axis",
        S::VertexFusion => "vertex_fusion",
        S::MintedEdgesMeet => "minted_edges_meet",
        S::CarrierJoin => "carrier_join",
        S::CensusAtRest => "census_at_rest",
        S::ProfileJunction => "profile_junction",
        S::SmoothJoin => "smooth_join",
        S::ArcOnFace => "arc_on_face",
        S::LineOnFace => "line_on_face",
    }
}

/// The stable tag for the rung of the coincidence door that proved a
/// row ([`pncad::document::Rung`]).
pub fn coincidence_rung_tag(rung: pncad::document::Rung) -> &'static str {
    match rung {
        pncad::document::Rung::SameConstruction => "same_construction",
        pncad::document::Rung::CarrierVerdict => "carrier_verdict",
        pncad::document::Rung::MarginIdentity => "margin_identity",
    }
}

/// The stable tag for ONE validator finding — which
/// `ValidationError` arm the body failed on.
///
/// **The one map on this list whose word crosses in a SEQUENCE.** Every
/// other tag here answers a refusal that reports one fault, so its word
/// is a scalar attribute. A validator reports every fault it found in
/// one raise, so this word rides `ValidationFinding.variant`, one entry
/// per finding, and `ValidationError.failure_count` is that list's
/// length. The exception is argued by the door's shape and nowhere
/// else: it is the one door that reports MANY refusals at once.
///
/// Exhaustive over the kernel enum with no wildcard, like every map
/// here. `ValidationError` is closed and its own docs put the
/// obligation on the sites that CLASSIFY: a match mapping it onto a
/// smaller vocabulary must say what it does with each new failure
/// kind, because a wildcard answers for the new kind silently. This is
/// such a site, and the tag it mints is that answer.
pub fn validation_error_tag(err: &ValidationError) -> &'static str {
    match err {
        ValidationError::OutsideSessionBox { .. } => "outside_session_box",
        ValidationError::PastRoundingReach { .. } => "past_rounding_reach",
        ValidationError::SessionBoxUnshown { .. } => "session_box_unshown",
        ValidationError::SessionBoxUncovered { .. } => "session_box_uncovered",
        ValidationError::Band { .. } => "band",
        ValidationError::DanglingDescription { .. } => "dangling_description",
        ValidationError::UncertifiableSurface { .. } => "uncertifiable_surface",
        ValidationError::PoisonedSurfaceDescription { .. } => "poisoned_surface_description",
        ValidationError::ApproxCertification { .. } => "approx_certification",
        ValidationError::ScrewCertification { .. } => "screw_certification",
        ValidationError::ApproxLaneUnsupported { .. } => "approx_lane_unsupported",
        ValidationError::SheetApexReached { .. } => "sheet_apex_reached",
        ValidationError::PoisonedSurfaceDatum { .. } => "poisoned_surface_datum",
        ValidationError::PoisonedCurveDatum { .. } => "poisoned_curve_datum",
        ValidationError::CreasedSurface { .. } => "creased_surface",
        ValidationError::CreasedCurve { .. } => "creased_curve",
        ValidationError::EdgeCertification { .. } => "edge_certification",
        ValidationError::DescriptionNotAdjacent { .. } => "description_not_adjacent",
        ValidationError::PlanarFaceResidual { .. } => "planar_face_residual",
        ValidationError::PlanarFaceEscalated { .. } => "planar_face_escalated",
        ValidationError::PlanarBoundaryResidual { .. } => "planar_boundary_residual",
        ValidationError::PlanarBoundaryEscalated { .. } => "planar_boundary_escalated",
        ValidationError::SliverDihedral { .. } => "sliver_dihedral",
        ValidationError::MixedDihedral { .. } => "mixed_dihedral",
        ValidationError::EdgeTurnFolds { .. } => "edge_turn_folds",
        ValidationError::TurnFolds { .. } => "turn_folds",
        ValidationError::TurnUndecidedAtRest { .. } => "turn_undecided_at_rest",
        ValidationError::NoDihedralArm { .. } => "no_dihedral_arm",
        ValidationError::TransverseNotIntrinsic { .. } => "transverse_not_intrinsic",
        ValidationError::ScaffoldAtRest { .. } => "scaffold_at_rest",
        ValidationError::JoinableVertexAtRest { .. } => "joinable_vertex_at_rest",
        ValidationError::JoinUndecidedAtRest { .. } => "join_undecided_at_rest",
        ValidationError::MergeableFacesAtRest { .. } => "mergeable_faces_at_rest",
        ValidationError::MergeUndecidedAtRest { .. } => "merge_undecided_at_rest",
        ValidationError::TangentNotIntrinsic { .. } => "tangent_not_intrinsic",
        ValidationError::LaminaWedge { .. } => "lamina_wedge",
        ValidationError::LoopRoleInverted { .. } => "loop_role_inverted",
        ValidationError::LoopTurnUndecided { .. } => "loop_turn_undecided",
        ValidationError::LoopTurnUncertified { .. } => "loop_turn_uncertified",
        ValidationError::LoopEnclosesNothing { .. } => "loop_encloses_nothing",
        ValidationError::CurvedSenseInverted { .. } => "curved_sense_inverted",
        ValidationError::CurvedSideUnread { .. } => "curved_side_unread",
        ValidationError::SeamRegionOvercovered { .. } => "seam_region_overcovered",
        ValidationError::SeamRegionCoverUnresolved { .. } => "seam_region_cover_unresolved",
        ValidationError::TorusFaceOutsideItsLoops { .. } => "torus_face_outside_its_loops",
        ValidationError::ChartSingularityNotAVertex { .. } => "chart_singularity_not_a_vertex",
        ValidationError::ChartSingularityUndecided { .. } => "chart_singularity_undecided",
        ValidationError::WrapTipOffChartSingularity { .. } => "wrap_tip_off_chart_singularity",
        ValidationError::WrapTipUndecided { .. } => "wrap_tip_undecided",
        ValidationError::WrapTipWithoutChartSingularity { .. } => {
            "wrap_tip_without_chart_singularity"
        }
        ValidationError::NegativeVolume { .. } => "negative_volume",
        ValidationError::SliverInsideOut { .. } => "sliver_inside_out",
        ValidationError::VolumeUncomputable { .. } => "volume_uncomputable",
        ValidationError::Pcurve { .. } => "pcurve",
        ValidationError::RingMeetsOuter { .. } => "ring_meets_outer",
        ValidationError::RingContactEscalated { .. } => "ring_contact_escalated",
        ValidationError::RingContactUnread { .. } => "ring_contact_unread",
        ValidationError::RingOutsideOuter { .. } => "ring_outside_outer",
        ValidationError::RingMeetsRing { .. } => "ring_meets_ring",
        ValidationError::RingPairContactEscalated { .. } => "ring_pair_contact_escalated",
        ValidationError::RingPairContactUnread { .. } => "ring_pair_contact_unread",
        ValidationError::RingInsideRing { .. } => "ring_inside_ring",
        ValidationError::RingPairNestingUndecided { .. } => "ring_pair_nesting_undecided",
        ValidationError::PinchCornerCrossed { .. } => "pinch_corner_crossed",
        ValidationError::PinchCornerEscalated { .. } => "pinch_corner_escalated",
        ValidationError::LoopCrossesItself { .. } => "loop_crosses_itself",
        ValidationError::LoopSelfMeetingUndecided { .. } => "loop_self_meeting_undecided",
        ValidationError::TiedVertexUnread { .. } => "tied_vertex_unread",
        ValidationError::EdgeIntoCornerUnparted { .. } => "edge_into_corner_unparted",
        ValidationError::RingNestingUndecided { .. } => "ring_nesting_undecided",
        ValidationError::CycleOffFaceSide { .. } => "cycle_off_face_side",
        ValidationError::CycleSideUndecided { .. } => "cycle_side_undecided",
        ValidationError::FaceRegionUnbuilt { .. } => "face_region_unbuilt",
        ValidationError::RingWoundWithFace { .. } => "ring_wound_with_face",
        ValidationError::LoopsNotShownApart { .. } => "loops_not_shown_apart",
        ValidationError::LoopPlaceUnread { .. } => "loop_place_unread",
        ValidationError::EssentialCyclesUnpaired { .. } => "essential_cycles_unpaired",
        ValidationError::ShellWinding { .. } => "shell_winding",
        ValidationError::SolidOuterShells { .. } => "solid_outer_shells",
        ValidationError::VolumeSignUnresolved { .. } => "volume_sign_unresolved",
        ValidationError::OrientationUndecided { .. } => "orientation_undecided",
        ValidationError::ShellRoleUndecided { .. } => "shell_role_undecided",
        ValidationError::UnrecordedContact { .. } => "unrecorded_contact",
        ValidationError::StaleContactDeclaration { .. } => "stale_contact_declaration",
        ValidationError::ContactContradicted { .. } => "contact_contradicted",
        ValidationError::CensusEscalated { .. } => "census_escalated",
        ValidationError::CensusUnsupported { .. } => "census_unsupported",
        ValidationError::CensusLaneUnsupported { .. } => "census_lane_unsupported",
        ValidationError::CensusUndecidable { .. } => "census_undecidable",
        ValidationError::FaceThroughEdgeWedge { .. } => "face_through_edge_wedge",
        ValidationError::FaceThroughEdgeWedgeUndecided { .. } => {
            "face_through_edge_wedge_undecided"
        }
        ValidationError::CoincidentWedgesOverlap { .. } => "coincident_wedges_overlap",
        ValidationError::CoincidentWedgesOverlapUndecided { .. } => {
            "coincident_wedges_overlap_undecided"
        }
        ValidationError::BoundaryCrossesItself { .. } => "boundary_crosses_itself",
        ValidationError::BoundaryCrossesItselfUndecided { .. } => {
            "boundary_crosses_itself_undecided"
        }
        ValidationError::ArcEndOffCorner { .. } => "arc_end_off_corner",
        ValidationError::InstanceInterference { .. } => "instance_interference",
        ValidationError::SameSideInterference { .. } => "same_side_interference",
        ValidationError::TouchInterference { .. } => "touch_interference",
        ValidationError::CuspEdgesMissing { .. } => "cusp_edges_missing",
        ValidationError::MaterialOnBothSides { .. } => "material_on_both_sides",
        ValidationError::DanglingTopology { .. } => "dangling_topology",
        ValidationError::DanglingGeometry { .. } => "dangling_geometry",
        ValidationError::NextPrevMismatch { .. } => "next_prev_mismatch",
        ValidationError::LoopCycleOverrun { .. } => "loop_cycle_overrun",
        ValidationError::ParentLoopMismatch { .. } => "parent_loop_mismatch",
        ValidationError::UnreachableHalfEdge { .. } => "unreachable_half_edge",
        ValidationError::EdgeHalvesIdentical { .. } => "edge_halves_identical",
        ValidationError::EdgeSlotBackpointerMismatch { .. } => "edge_slot_backpointer_mismatch",
        ValidationError::HalfEdgeUnclaimed { .. } => "half_edge_unclaimed",
        ValidationError::HalfEdgeMultiplyClaimed { .. } => "half_edge_multiply_claimed",
        ValidationError::EdgeNotAntiparallel { .. } => "edge_not_antiparallel",
        ValidationError::EmanatingStartMismatch { .. } => "emanating_start_mismatch",
        ValidationError::EmptyLoopVertexWithEmanating { .. } => "empty_loop_vertex_with_emanating",
        ValidationError::LoneVertexWithIncidence { .. } => "lone_vertex_with_incidence",
        ValidationError::VertexOrbitOverrun { .. } => "vertex_orbit_overrun",
        ValidationError::OrbitForeignMember { .. } => "orbit_foreign_member",
        ValidationError::SplitVertexOrbit { .. } => "split_vertex_orbit",
        ValidationError::OuterListedAsRing { .. } => "outer_listed_as_ring",
        ValidationError::BackPointerMismatch { .. } => "back_pointer_mismatch",
        ValidationError::OrphanEntity { .. } => "orphan_entity",
        ValidationError::MultiplyOwned { .. } => "multiply_owned",
        ValidationError::OrphanGeometry { .. } => "orphan_geometry",
        ValidationError::Unmovable { .. } => "unmovable",
        ValidationError::SolidWithoutShells { .. } => "solid_without_shells",
        ValidationError::ShellWithoutFaces { .. } => "shell_without_faces",
        ValidationError::EdgeAcrossShells { .. } => "edge_across_shells",
        ValidationError::MissingProvenance { .. } => "missing_provenance",
        ValidationError::LeakedProvenance { .. } => "leaked_provenance",
        ValidationError::ScaffoldingEmptyLoop { .. } => "scaffolding_empty_loop",
        ValidationError::ScaffoldingStrutVertex { .. } => "scaffolding_strut_vertex",
        ValidationError::ShellDisconnected { .. } => "shell_disconnected",
        ValidationError::NoCarrierShared { .. } => "no_carrier_shared",
        ValidationError::LeakedNullFaceRecord { .. } => "leaked_null_face_record",
        ValidationError::StaleNullFaceLoop { .. } => "stale_null_face_loop",
        ValidationError::StaleNullFaceOwnership { .. } => "stale_null_face_ownership",
        ValidationError::NoCarrierAtRest { .. } => "no_carrier_at_rest",
        ValidationError::NullFaceAtRest { .. } => "null_face_at_rest",
    }
}

/// The stable tag for WHAT a census refusal is about: one entity, one
/// read to decide a pair, or the candidate face pair.
///
/// The word says which repair a caller makes. An `entity` subject is
/// one carrier outside the certifiable inventory, and the repair is
/// that carrier's: simplify it, or certify it through a supported lane.
/// A `cell_of_pair` is one carrier too, read to decide the pair that
/// the finding also names (`pair_kinds`). A `face_pair` is a candidate
/// CONTACT, and the repair is that pair's, not either face's: move the
/// geometry so the two faces separate. The pair is unordered as a
/// subject, so a caller resolving a refusal against its own records
/// matches the pair either way round.
pub fn census_subject_tag(subject: &CensusSubject) -> &'static str {
    match subject {
        CensusSubject::Entity(_) => "entity",
        CensusSubject::CellOfPair { .. } => "cell_of_pair",
        CensusSubject::FacePair(_, _) => "face_pair",
    }
}

/// The stable tag for an entity's KIND — the discriminant of the
/// arena reference a census subject names.
///
/// The KEY does not cross and this word is what stands in its place:
/// Python holds an opaque `Body` handle and no arena key, so the kind
/// is the whole of what a caller can read about the site. The key
/// itself is in the kernel's own `Display` prose on the joined
/// message, which is where it already was.
pub fn entity_id_tag(entity: &EntityId) -> &'static str {
    match entity {
        EntityId::Solid(_) => "solid",
        EntityId::Shell(_) => "shell",
        EntityId::Face(_) => "face",
        EntityId::Loop(_) => "loop",
        EntityId::HalfEdge(_) => "half_edge",
        EntityId::Edge(_) => "edge",
        EntityId::Vertex(_) => "vertex",
    }
}

/// The stable tag for WHICH coincidence the tier-3′ census found.
///
/// The stable tag for an in-plane crossing's side verdict
/// (`CensusContact::EdgeEdgeCross`'s `side`): a `same_side` crossing
/// is interpenetration, an `opposite_sides` one a contact, and
/// `undecided` neither.
pub fn crossing_side_tag(side: &CrossingSideVerdict) -> &'static str {
    match side {
        CrossingSideVerdict::OppositeSides => "opposite_sides",
        CrossingSideVerdict::SameSide => "same_side",
        CrossingSideVerdict::Undecided => "undecided",
    }
}

/// The arms are not one fact and the word is the difference between
/// two opposite recourses: an `edge_face_pierce` is interpenetration
/// and categorically undeclarable, while an `edge_edge_overlap` is
/// certifiable through the bounding-record reconstruction today. A
/// caller that cannot tell them apart cannot tell "declare this" from
/// "you cannot declare this".
pub fn census_contact_tag(contact: &CensusContact) -> &'static str {
    match contact {
        CensusContact::VertexVertex { .. } => "vertex_vertex",
        CensusContact::VertexOnFace { .. } => "vertex_on_face",
        CensusContact::VertexOnEdge { .. } => "vertex_on_edge",
        CensusContact::EdgeFacePierce { .. } => "edge_face_pierce",
        CensusContact::EdgeEdgeCross { .. } => "edge_edge_cross",
        CensusContact::EdgeEdgeOverlap { .. } => "edge_edge_overlap",
        CensusContact::EdgeFaceOverlap { .. } => "edge_face_overlap",
        CensusContact::FaceFaceTangent { .. } => "face_face_tangent",
        CensusContact::ConformalPatch { .. } => "conformal_patch",
    }
}

/// The stable tag for WHICH declared record lost its witness — the
/// granularity of the declaration the tier-3′ census could not
/// confirm.
///
/// The word decides which record a caller withdraws or re-seats. A
/// `vertex_vertex` or `vertex_on_face` record names entities, so the
/// repair is at those entities; an `edge_face` record names an edge
/// and the face it lies in, and a `patch` record was certified by a
/// trim overlap in a shared chart. Withdrawing the wrong granularity
/// leaves the refusal standing, which is what a caller reading only
/// `stale_contact_declaration` cannot avoid.
///
/// The record's KEYS stay in the kernel's own prose on the joined
/// message: no arena key crosses to a surface that holds names.
pub fn stale_declaration_tag(declaration: &StaleDeclaration) -> &'static str {
    match declaration {
        StaleDeclaration::VertexVertex { .. } => "vertex_vertex",
        StaleDeclaration::VertexOnFace { .. } => "vertex_on_face",
        StaleDeclaration::VertexOnEdge { .. } => "vertex_on_edge",
        StaleDeclaration::EdgeEdge { .. } => "edge_edge",
        StaleDeclaration::EdgeFace { .. } => "edge_face",
        StaleDeclaration::Patch { .. } => "patch",
    }
}

/// The stable tag for HOW a ring meets its face's own outer loop.
///
/// The word decides where the ring has to move: a `vertex_vertex`
/// contact is one shared position and a nudge of one vertex clears
/// it, a `vertex_on_edge` contact puts a ring vertex on the interior
/// of an outer edge (`vertex_on_ring_edge` is the mirror: an outer
/// vertex on a ring edge's interior), and an `edge_along_edge`
/// contact shares a positive-length arc — the two loops run together
/// rather than touching, and no single vertex move separates them.
/// `edge_edge_point` names a meeting no vertex carries: a ring edge
/// crossing or touching an outer edge.
///
/// The words are the census vocabulary's where the shape is the same
/// one ([`census_contact_tag`]), because a caller reading two contact
/// words off one finding should not have to learn two spellings for
/// one coincidence.
pub fn ring_contact_tag(contact: &RingContact) -> &'static str {
    match contact {
        RingContact::Vertex { .. } => "vertex_vertex",
        RingContact::VertexOnEdge { .. } => "vertex_on_edge",
        RingContact::Edge { .. } => "edge_along_edge",
        RingContact::OuterVertexOnEdge { .. } => "vertex_on_ring_edge",
        RingContact::EdgesMeet { .. } => "edge_edge_point",
    }
}

/// The stable tag for HOW two rings of one face meet: [`ring_contact_tag`]'s
/// words, the other ring read where that function reads the outer
/// loop, so one shape keeps one spelling. `vertex_on_ring_edge` is a
/// vertex of the other ring on the interior of this ring's edge.
pub fn ring_pair_contact_tag(contact: &RingPairContact) -> &'static str {
    match contact {
        RingPairContact::Vertex { .. } => "vertex_vertex",
        RingPairContact::VertexOnEdge { .. } => "vertex_on_edge",
        RingPairContact::Edge { .. } => "edge_along_edge",
        RingPairContact::OtherVertexOnEdge { .. } => "vertex_on_ring_edge",
        RingPairContact::EdgesMeet { .. } => "edge_edge_point",
    }
}

/// The stable tag for one act of maintenance an accepted edit
/// performed — a reference the edit stranded, or an anonymous variable
/// it removed.
///
/// The word decides which payload attributes carry: a `strand` the
/// surviving node and the name whose minting node the edit deleted,
/// and a `stranded_appearance` that same name with no carrying node,
/// because the appearance store is what carries it.
pub fn maintenance_tag(maintenance: &Maintenance) -> &'static str {
    match maintenance {
        Maintenance::Strand { .. } => "strand",
        Maintenance::StrandedRead { .. } => "stranded_read",
        Maintenance::StrandedAxis { .. } => "stranded_axis",
        Maintenance::StrandedStrut { .. } => "stranded_strut",
        Maintenance::StrandedAppearance { .. } => "stranded_appearance",
        Maintenance::StrandedSelection { .. } => "stranded_selection",
        Maintenance::StrandedSpace { .. } => "stranded_space",
        Maintenance::ProductOutsideWorld { .. } => "product_outside_world",
        Maintenance::ValueDropped { .. } => "value_dropped",
        Maintenance::ValueRemeasured { .. } => "value_remeasured",
        Maintenance::AnonymousVarRemoved { .. } => "anonymous_var_removed",
        Maintenance::YieldRemoved { .. } => "yield_removed",
        Maintenance::BoundDropped { .. } => "bound_dropped",
    }
}

/// The stable tag for what is wrong with a profile program's step ids
/// — the fault `EditError::StepIdsRefused` carries, published on
/// `inner_variant` beside the edit's own word.
pub fn step_id_fault_tag(fault: &StepIdFault) -> &'static str {
    match fault {
        StepIdFault::Preminted => "preminted",
        StepIdFault::LoopCount { .. } => "loop_count",
        StepIdFault::Shape { .. } => "shape",
        StepIdFault::NotThisProfiles { .. } => "not_this_profiles",
        StepIdFault::Repeated { .. } => "repeated",
        StepIdFault::NotMinted { .. } => "not_minted",
    }
}

/// The stable tag for what is wrong with a loft's section ids — the
/// fault `EditError::SectionIdsRefused` carries, published on
/// `inner_variant` beside the edit's own word.
pub fn section_id_fault_tag(fault: &SectionIdFault) -> &'static str {
    match fault {
        SectionIdFault::Preminted => "preminted",
        SectionIdFault::NotThisLofts { .. } => "not_this_lofts",
        SectionIdFault::Repeated { .. } => "repeated",
    }
}

/// The stable tag for what is wrong with the ids of a loft match's
/// struts, as [`section_id_fault_tag`] for its sections'.
pub fn strut_id_fault_tag(fault: &StrutIdFault) -> &'static str {
    match fault {
        StrutIdFault::Preminted => "preminted",
        StrutIdFault::NotThisLofts { .. } => "not_this_lofts",
        StrutIdFault::Repeated { .. } => "repeated",
    }
}

/// The stable tag for why a read is no product — the fault
/// `EditError::ProductRead` carries, published on `inner_variant`
/// beside the edit's own word.
pub fn product_read_fault_tag(fault: &ProductReadFault) -> &'static str {
    match fault {
        ProductReadFault::Unresolved => "unresolved",
        ProductReadFault::SourceBodyGone { .. } => "source_body_gone",
        ProductReadFault::Kind { .. } => "kind",
        ProductReadFault::Space { .. } => "space",
        ProductReadFault::Member => "member_at_product",
        ProductReadFault::PerMember => "per_member_at_product",
        ProductReadFault::Path { .. } => "pick_path",
    }
}

/// The stable tag for why an authored step handle does not bind
/// (`StepHandleError.variant`).
pub fn step_handle_refusal_tag(refusal: &StepHandleRefusal) -> &'static str {
    match refusal {
        StepHandleRefusal::OffProgram { .. } => "handle_off_program",
        StepHandleRefusal::Unminted => "unminted",
        StepHandleRefusal::StepIds(_) => "step_ids",
        StepHandleRefusal::RoleNotDrawn { .. } => "role_not_drawn",
        StepHandleRefusal::Repeated { .. } => "repeated_loop",
    }
}

/// The stable tag for a refused tolerance variable
/// (`ToleranceError.variant`).
pub fn tolerance_env_error_tag(err: &ToleranceEnvError) -> &'static str {
    match err.kind {
        ToleranceEnvErrorKind::Unparsable => "unparsable",
        ToleranceEnvErrorKind::Invalid { .. } => "invalid",
        ToleranceEnvErrorKind::BelowFloor { .. } => "below_floor",
        ToleranceEnvErrorKind::NoHeadroom { .. } => "no_headroom",
    }
}

/// The stable tag for WHAT crossed a split's cut — which kind of edge
/// had its two ends land on opposite sides.
///
/// One arm today, and the map is what says so: a crossing is whatever
/// kind of edge can span the cut, and a mate is the only kind there
/// is. A second kind arriving kernel-side stops this build.
pub fn interface_crossing_tag(crossing: &InterfaceCrossing) -> &'static str {
    match crossing {
        InterfaceCrossing::Mate { .. } => "mate",
    }
}

/// **A pose definition's shape fault, as Python spells it** — the inner
/// word of `pose_shape`.
pub fn pose_fault_tag(fault: &pncad::document::pose::PoseFault) -> &'static str {
    use pncad::document::pose::PoseFault as F;
    match fault {
        F::ReadKind { .. } => "read_kind",
        F::NoCut { .. } => "no_cut",
        F::DoubleFlip => "double_flip",
        F::Role { .. } => "role",
        F::Unminted { .. } => "unminted",
        F::ScalarKind { .. } => "scalar_kind",
        F::Kind { .. } => "kind",
        F::Cycle => "cycle",
        F::NotACopy { .. } => "not_a_copy",
    }
}

/// **Why a pose read off geometry found none**, as its word: the
/// `pose_read` refusal's detail.
pub fn pose_read_fault_tag(fault: &pncad::document::pose::PoseReadFault) -> &'static str {
    use pncad::document::pose::PoseReadFault as F;
    match fault {
        F::NotPlanar { .. } => "not_planar",
        F::NoAxis { .. } => "no_axis",
        F::NoCentre { .. } => "no_centre",
        F::NoPivot { .. } => "no_pivot",
        F::NotStraight { .. } => "not_straight",
        F::NotOfTheFace { .. } => "not_of_the_face",
        F::BothSides => "both_sides",
        F::Readback { .. } => "readback",
    }
}

/// **A selection's shape fault, as Python spells it** — the inner word
/// of `selection_shape`.
pub fn selection_fault_tag(fault: &pncad::document::SelectionFault) -> &'static str {
    use pncad::document::SelectionFault as F;
    match fault {
        F::NotASelection { .. } => "not_a_selection",
        F::Seat { .. } => "seat",
        F::Count { .. } => "name_count",
        F::NotCanonical { .. } => "not_canonical",
        // Not `kind`: that word is `pose_fault_tag`'s (a pose read
        // through a role of another kind), an unrelated fact. The edit
        // door raises this fault as its own arm, `selection_name_kind`;
        // the load door raises it here.
        F::Kind { .. } => "name_kind",
        F::Repeated { .. } => "repeated",
        F::OtherBody => "other_body",
        F::Input(fault) => input_fault_tag(fault),
        F::SideIndex { .. } => "side_index",
    }
}
