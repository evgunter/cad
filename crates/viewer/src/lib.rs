//! The viewer: layer 3 of the GUI/editor architecture
//! (`crates/viewer/GUI-DESIGN.md` G1) — interaction over the headless
//! `editor-core` document and the kernel below it.
//!
//! # What is a value here, and what is a widget
//!
//! G1's operations-are-API rule binds this crate: **every move a user
//! can make is a typed operation on a state value, callable with no
//! renderer present.** There are two such vocabularies, and between
//! them they are the crate:
//!
//! - **Navigating**: [`Camera`] is the value, [`CameraOp`] the moves,
//!   [`camera::apply`] the one function that performs them.
//! - **Editing a document**: [`DocSession`] is the value — an undo
//!   [`History`] of `Doc`s, a [`Selection`], the gesture in flight and
//!   the evaluation seam — [`SessionOp`] is the moves, and
//!   [`DocSession::perform`] is the one function that performs them.
//!   [`OpOutcome`] reports what each emitted, so a test asserts on the
//!   `DocEdit`s rather than on pixels.
//!
//! The rest is a view of those two: [`nodes`] turns a document plus its
//! evaluation into node rows with typed status badges, which the
//! recipe graph ([`graph`]) draws as boxes,
//! [`props`] turns a selected node into editable slot rows, [`docio`]
//! is `open`/`save` over the shipped persistence, [`evalseam`] is the
//! boundary evaluation runs behind (a background thread natively, and
//! nothing above it may assume one), and [`scene`] is the tessellation
//! the viewport draws.
//!
//! The toolkit's contribution is confined to two things it alone can
//! do: turning platform events into [`ViewportEvent`]s and
//! [`SessionOp`]s, and painting pixels. Everything between those two
//! ends has no `egui`, no `wgpu` and no window in sight, which is why
//! it is all exercised by `tests/` in ordinary headless CI.
//!
//! # The `app` feature
//!
//! The eframe application — windowing, the docked chrome, the wgpu
//! viewport — lives behind the non-default `app` feature
//! (`cargo run -p viewer --features app`). Without it this crate is
//! the renderer-free half above, and its dependency graph is the
//! kernel's. The manifest states why the feature is not on by
//! default; it is a CI-cost decision, not a statement about what the
//! deliverable is.
//!
//! # Chordal δ is the fidelity lever, never ε
//!
//! A view is drawn at a **display tolerance** ([`DisplayTolerance`]):
//! how far the triangles may sag from the exact surfaces. The kernel
//! tolerance ε — what the model *is* — is never touched by anything
//! in this crate (G4's ratified micro-decision in GUI-DESIGN, and
//! `mesh`'s own δ-is-not-ε contract).

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
/// **A refusal as the viewer shows it**: ended at rest
/// (`pncad::geom_brep::recourse::Ended`). The viewer draws and measures
/// a body it holds, so the one reading a nested ending takes here is
/// the at-rest one; this is that door's one spelling.
#[must_use]
pub fn shown(refusal: &impl pncad::geom_brep::recourse::Ended) -> String {
    refusal.ended(shown_at())
}

/// [`shown`], as the sentence a session refusal says, each node it
/// names a mention said by `by` (`frame::refusal_message`).
#[must_use]
pub fn shown_said(
    refusal: &session::Refusal,
    by: pncad::document::Speaker<'_>,
) -> pncad::document::Sentence {
    refusal.said(by, Some(shown_at()))
}

/// The reading [`shown`] and [`shown_said`] end a refusal at.
fn shown_at() -> pncad::geom_brep::recourse::ReadAt {
    // reads-at: at_rest — the viewer shows a body at rest
    pncad::geom_brep::recourse::Reading::AtRest.into()
}

pub mod axispick;
pub mod blend;
pub mod camera;
pub mod combine;
pub mod display;
pub mod docio;
pub mod drafttool;
pub mod evalseam;
pub mod facelist;
pub mod frame;
pub mod g1;
pub mod generation;
pub mod graph;
pub mod graph_layout;
pub mod group;
pub mod history;
pub mod idpass;
pub mod input;
pub mod layout;
pub mod lists;
pub mod loftmatch;
pub mod marks;
pub mod mouldtool;
pub mod narrowing;
pub mod nodes;
pub mod offer;
pub mod one_mate;
pub mod onface;
pub mod page;
pub mod parts;
pub mod pickcache;
pub mod pickindex;
pub mod placement;
pub mod platform;
pub mod prefs;
pub mod props;
pub mod readout;
pub mod recourse;
pub mod relations;
#[cfg(test)]
mod review_unclosed_chain;
pub mod scene;
pub mod screen;
pub mod seatclass;
pub mod seats;
pub mod session;
pub mod shelltool;
pub mod sketch;
pub mod spaces;
pub mod theme;
pub mod tools;
mod vocab;
pub mod world;

// Test fixtures, one home for the unit-test modules and `tests/`: the
// gate is this crate's `test-support` feature, which only its own
// self dev-dependency turns on. `doc(hidden)` because the rustdoc gate
// runs `--all-features`, which would otherwise publish a module whose
// docs say it is not API.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod test_support;

#[cfg(feature = "app")]
pub mod app;
#[cfg(feature = "app")]
pub mod drafts;
#[cfg(feature = "app")]
pub mod forms;
#[cfg(feature = "app")]
mod gpu;
#[cfg(feature = "app")]
mod loss;
#[cfg(feature = "app")]
pub mod pane;
#[cfg(feature = "app")]
pub mod widgets;

/// **Loud skip.** Every module this crate gates behind the `app`
/// feature, and every unit test inside them, is absent from a
/// default-feature build — the eframe/wgpu graph is not compiled
/// there, which is what keeps every `--workspace` job a kernel PR runs
/// off the toolkit — how many modules and how many rows those are is
/// `.github/workflows/ci.yml`'s to say. What that costs is stated here
/// rather than left to be inferred from a test count: those modules'
/// own rows, including the pipeline-creation smoke row, gate under
/// `cargo nextest run -p viewer --features app` (same file) and
/// nowhere else.
///
/// **This row closes no gate and cannot fail.** It is evidence, not a
/// check: its whole payload is its NAME appearing in the PASS list, so
/// a reader of a default-feature run meets the absence instead of
/// inferring it. It names the FEATURE and what the feature costs, and
/// nothing else — the roster is the `#[cfg(feature = "app")]` block
/// above, which the compiler keeps, so there is no hand-kept
/// enumeration here to go stale when that block gains or loses a
/// module. Only its NAME travels: every gating `cargo nextest run`
/// discards a passing test's stdout, so the line below is read on a
/// local run and nowhere else. Keep gating to the rows themselves.
#[cfg(all(test, not(feature = "app")))]
#[test]
fn app_lane_skipped_no_app_feature_coverage_here() {
    println!(
        "SKIPPED (no --features app): every module this crate gates behind the \
         `app` feature is absent from this build - their unit rows, including the \
         pipeline-creation smoke row (every `create_render_pipeline` call in the \
         viewport), run only where the `app` feature is built."
    );
}

pub use blend::{BlendEvent, BlendKindChoice, BlendTool, FREEZE_NOTE};
pub use camera::{Camera, CameraError, CameraOp, CameraOpError, cursor_projection};
pub use docio::DocIoError;
pub use evalseam::{
    DoorDone, DoorRequest, DoorService, EvalRequest, EvalSeen, EvalService, IndexDone,
    IndexRequest, IndexService, InlineEvaluator, InlineIndexer, InlineProver,
};
// The two seam lanes are meant to be interchangeable, so they are named
// the same way. `ThreadEvaluator` carries the `cfg` its module does.
pub use display::{
    AdmissionFault, DisplayFault, DisplayState, DisplayView, FrameKey, PruneReport, Withdrawn,
    frame_check, free_move_check,
};
#[cfg(not(target_family = "wasm"))]
pub use evalseam::{SpawnError, ThreadEvaluator, ThreadIndexer, ThreadProver, Worker};
pub use generation::Generation;
pub use history::{History, HistoryId};
pub use input::{
    Action, Binding, Held, InputMap, Navigation, PickAction, PointerButton, ViewportEvent,
    ViewportSize,
};
pub use marks::{EdgeOverlay, Highlight, edge_id_segments, edge_overlay, edge_segments, highlight};
pub use narrowing::Narrow;
pub use nodes::{NodeRow, RowStatus};
pub use parts::{PartChooser, PartEntry, Unpickable};
pub use pickcache::{NotIndexed, unindexed};
pub use pickindex::{
    Aim, EDGE_PICK_RADIUS_PX, EdgeId, EdgeNameFault, EdgeNames, EdgeNamesRefused, EdgePick, IdMap,
    IdMapError, PatchId, PatchNameFault, PickError, PickIndex, PickIndexError, PickKinds,
    SEAT_VERTEX_PICK_RADIUS_PX, UndrawnBody, VERTEX_PICK_RADIUS_PX, VertexNameFault,
};
pub use placement::{
    MATE_KINDS, MatePick, MateRow, MateSeat, PlaceDoor, PlacementChoice, PlacementEditor,
    PlacementError, PlacementEvent, PlacementProposal, ProposedMate, ValueFrom, ValueRow,
};
pub use prefs::{Notice, Prefs, PrefsError, PrefsStore, StoreError, Unusable};
pub use props::{MemberFault, MemberValues, Reading, SlotDriver, SlotFault, SlotRow, SlotValue};
pub use scene::{DisplayTolerance, SceneDocError, SceneError, SceneMesh, ScenePart, SceneStats};
pub use seats::{EdgeRole, Seat, SeatError, SeatEvent, Seats, seat_line};
pub use session::{
    DocSession, EdgeSelection, FaceSelection, GestureFrameFault, Hovered, Landing, NodeKindWanted,
    OpOutcome, PatternDirection, PatternRuleSpec, Refusal, Selection, SessionOp, Standing,
    VertexSelection,
};
pub use theme::{Mark, MixFraction, Polarity, Safety, Theme};
pub use tools::{ToolKind, ToolNotice, Tools};

/// Review only: whether the mutant `name` is switched on by `MUT`.
#[doc(hidden)]
pub fn mutant(name: &str) -> bool {
    std::env::var("MUT").is_ok_and(|on| on == name)
}
