//! 2-D profile authoring: loops, vertices, sketch planes, the PATHS
//! authoring lattice, and the validation tiers — **curated**.
//!
//! The other kernel crates are re-exported whole from the façade root
//! (`pub use mesh;`, `pub use sweep;`, …): they carry geometry, and a
//! whole-crate re-export of geometry hands out nothing a caller should
//! not have. `profile` is one exception, and this module is why; `topo`,
//! whole but for its construction tier, is the other (`crate::topo`).
//!
//! # The boundary this module draws
//!
//! **Raw `ProfileLoop` construction is kernel vocabulary and stays
//! off the presented surface.** The types stay nameable — read-back hands back a
//! `ProfileLoop`, `ProfileError` payloads carry `SegmentRef`s,
//! `ValidatedProfile` is what every body operation consumes — but the
//! minting doors go.
//!
//! That is only enforceable because the minting doors are trait
//! methods, not inherent ones. `profile::RawLoop` carries `new` and
//! `polygon`; inherent methods would have travelled with the type
//! through any re-export that made it nameable, and the type must be
//! nameable. This module re-exports everything in `profile`'s root,
//! and `RawLoop` is not in that root to re-export: the trait is gated
//! behind `profile`'s `test-support` feature, so a build that is not
//! some crate's tests does not compile it at all.
//!
//! What this module removes is the *authoring tier*: the named,
//! documented, prelude-carried way to mint a loop from a coordinate
//! table without the lattice's junction classification. The COMPILER
//! is what makes the removal total — `ProfileLoop`'s fields are
//! private, so a struct literal is an E0451 privacy error in every
//! crate but `profile` itself (pinned by a `compile_fail` doctest on
//! the type). Naming the type, reading it through its accessors, and
//! matching on error payloads that carry it are all untouched; the two
//! surfaces are complementary, and the funnel is the pair.
//!
//! Stated honestly, because it is a crate boundary and not a module
//! one: `profile`'s own internals build loops directly and hold the
//! invariant by their sealed-verbs discipline, not by privacy.
//!
//! What a consumer willing to depend on `profile` directly reaches was
//! once the honest limit of this module's claim — the door was off the
//! PRESENTED surface, not out of existence, and `demos/tour` took that
//! route in one scene on purpose. Both halves of that sentence are
//! spent: the tour authors through the lattice in every scene and no
//! longer depends on `profile` at all, and the door is now gated out of
//! every shipped build, so a downstream crate cannot reach it however
//! it depends: in a build satisfying neither `test` nor `test-support`
//! the trait ITEM is declared `pub(crate)`, so there is no re-export of
//! it that compiles and nothing to reach.
//!
//! What says so, precisely, because an earlier draft of this sentence
//! overclaimed: `profile`'s `raw_door_census` suite reads source and
//! manifests — it compiles no downstream crate. The compiling
//! instruments are CI's wasm32 row, a non-dev `cargo check` of the
//! kernel and `editor-core` on every code run, and the E0365 a
//! re-export of the shut arm's trait now produces. A gate that compiles
//! a downstream witness was weighed and declined as not worth its CI
//! cost (`work/ciw/raw-door-compile-proof-needs-a-gate.md`, closed).
//!
//! Authoring goes through the lattice: [`start`], [`Start`], the
//! binders, [`circle`], [`circle_split`], [`ellipse`],
//! [`rectangle`].

// The submodules a caller reaches for by path. `path`'s own root
// re-exports are already listed
// below, but the module hop is what the lattice's program vocabulary
// (`profile::path::program::Step`) is spelled through.
pub use ::profile::{lift, path};

// The lattice: authoring states, targets, the closed-carrier verbs.
pub use ::profile::{
    ArcCarrierScalar, ArcData, ArcForm, ArcLeg, ArcLen, ArcMode, ArcSide, ArrivesTangent,
    AskedCorner, AtX, AtY, Bulge, Center, ChainShape, ClosedLoop, Closer, CoordinateAxis,
    CoordinateMissed, CornerReason, CornerRefusal, CornerWindow, Deferral, DirectionBoundBy,
    EllipseLeg, End, FormLowered, FormTarget, HalfTurnRadius, LegFit, LeveredTurn, LineTarget,
    OntoTarget, Open, OrderFault, PartialPath, PathError, PathErrorKind, PathLever,
    PathNoCornerReason, PenAt, Radius, ReadAs, Recourse, Refused, ReplayError, ReplayErrorKind,
    Schedule, Scheduled, Settles, ShapeFault, ShapeFaultKind, SpecForms, Start, Step, StepForm,
    StraightTarget, Stretched, Sweep, Takes, Target, TargetKind, TipState, TurnLever, Verb, Via,
    Vocabulary, arc_specs_at, chain_shape, chain_so_far, chain_states, circle, circle_split,
    ellipse, path_shape, rectangle, replay, start,
};
// A direction as `arc_onto`'s target writes it, and the target.
pub use ::profile::{DirectedTarget, Direction, StartArrives, angle, toward};
// The §2c family's traits and arrival builders: the admissibility
// matrix (one impl per admissible (state, mode) pair) and the states a
// spec that leaves binders free completes through.
pub use ::profile::path::{
    ArrivalSpec, DirectedIncoming, PointIncoming, RadiusArrival, RadiusArrivalAt, RadiusArrivalDir,
    TangentIncoming, ViaArrival, ViaArrivalStart,
};
// The one fillet verb's two sides, typed and as a step stores them.
pub use ::profile::{
    Ahead, Along, Arc, ArcArrival, ArrivingRadius, ArrivingVia, Curved, EndsAt, FilletArrival,
    FilletFrom, FilletIncoming, FilletTo, FromForm, Line, LineArrival, Rounding, Rounds, Straight,
    ToForm,
};
// A path: a chain that ends open at a leg end (`PartialPath::end`),
// the chain it lowers to and what that chain reads as, and its replay
// doors, plain, recording and guided as a loop's are.
pub use ::profile::{
    Course, Joint, JointKind, Leg, OpenPath, PlanarChain, replay_open, replay_open_drawn_recording,
    replay_open_guided, replay_open_recording,
};

// The data types (nameable, not mintable) and the bulge sugar that
// computes a single segment's parameter — sugar over ARITHMETIC, not a
// loop-minting door. `Segment` is what `ProfileLoop::segments` hands
// back.
pub use ::profile::{
    ArcSweep, FilletLegShape, Profile, ProfileLoop, Segment, SketchPlane, bulge_from_center,
    bulge_from_via,
};

// Validation: the gate, its typed refusals, and the canonical output,
// with `ValueNotAPoint`, the refusal of the canonical form's value
// channel (`ValidatedProfile::value_channel`).
// `BlendArc` and `DecidedJoint` (with its `JointCarriers`) are in this
// family because `ValidatedLoop::blend_arcs` and `decided_joints` hand
// them back — read-back doors on a type this list carries, whose return
// types a caller must be able to name.
pub use ::profile::{
    ArcCheck, BlendArc, ContactKind, DecidedJoint, EllipseCheck, EscalationSite, FilletLeg,
    FilletLegCarrier, JointCarriers, LoopRole, NoCornerReason, OverrunLegs, PairUnread,
    ProfileError, RegionLoops, SegmentKind, SegmentRef, ValidatedLoop, ValidatedProfile,
    ValidatedRegion, ValidatedSegment, ValueNotAPoint,
};
// A line's director and signed length, which `SegmentKind::Line` and
// `ConstructedSegment::Line` hold: a caller reading a validated or a
// constructed line's arm holds one, and reads it through its own doors
// (`director`, `length`, `end_from`).
pub use ::profile::Stride;
// The gate an escalation carries (`ProfileError::Escalated`,
// `PathError::Escalated`, a guided refusal's; its ending kind is
// `geom_core::EndingKind`), the path door's escalation site, and which
// read-back a constructed arc missed (`PathError::ArcMissesAuthoredPoint`
// and its sibling).
pub use ::profile::{ArcRead, EscalatedAt, Gate};

// **The structure record and the guided doors.** One vocabulary, and
// it is carried whole for a reason the split would break: a lifted
// evaluation hands a caller a refusal that NAMES the decision it could
// not confirm, so `StructureRefusal` and everything reachable from it
// is already in that caller's hands — and a caller who can match a
// refusal about a record but cannot name the record it refused about
// has half a door. The record types are also the driver's input: a
// bisecting lane records at f64 and replays guided at its own scalar
// through exactly these two functions, and validates what the guided
// replay built as a `ConstructedProfile` of its `ConstructedLoop`s,
// whose segments (`ConstructedSegment`) it reads back.
pub use ::profile::{
    CIRCLE_PIECES, CanonicalStructure, ConstructedLoop, ConstructedProfile, ConstructedSegment,
    CornerGate, Decision, DecisionValue, FilletDecision, LoopCanonical, Piece, PieceRole,
    ProfileStructure, RECTANGLE_PIECES, RadiusEmission, RadiusRole, ReplayStructure, RoleList,
    SegmentShape, StepSpan, StructureRefusal, StructureRefusalKind, carrier_pieces, replay_guided,
    replay_recording, structure,
};

// The lift door (recorded programs back to loops) and its verdicts.
pub use ::profile::{Fidelity, LiftOutcome, LiftRefusal, lift_checked};
// `lift` the FUNCTION shares its name with `lift` the module above; one
// `pub use` covers both namespaces.
