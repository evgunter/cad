//! The **Band 4 model corpus** (M4 PR 8a spec D1) — the milestone's
//! proof-of-vocabulary.
//!
//! Every document here is a RECIPE authored through `DocEdit`s, never a
//! hand-built `Doc` value: built here an edit at a time from the empty
//! document, or, for `die_composed_tour`, authored by the demo tour and
//! loaded from the save file it writes. So each one is at once:
//!
//! - an evaluation fixture (green at every CI ε row and at the
//!   certified scalar — `m4_pr8_corpus.rs` / `..._interval.rs`),
//! - a persistence fixture (the PR 6 D6.1 row runs the whole corpus:
//!   `m4_pr6_roundtrip.rs`),
//! - a latency fixture (D2's full-rebuild + incremental-recompute
//!   reporting row, `m4_pr8_latency.rs`).
//!
//! The corpus is a CRATE-LEVEL TEST ASSET, not demo code: nothing in
//! `demos/` may depend on it, and it carries no rendering, no CLI, no
//! narration.
//!
//! Coverage is asserted, not asserted-by-comment:
//! `m4_pr8_corpus.rs::vocabulary_coverage_is_total` walks the corpus
//! and requires EVERY F4 node kind and EVERY `DocEdit` kind to be
//! exercised somewhere in it (the [`Vocab`] tally below is derived
//! from the documents themselves, so a new node/edit kind fails the
//! test until the corpus covers it).
//!
//! Exact oracles: dimensions are dyadic wherever an exact mass pin is
//! claimed, so `volume`/`surface_area` are asserted with `==` and the
//! derivation is written out at the pin's definition site. Documents
//! whose geometry is not dyadic (arcs) carry no mass pin and are
//! pinned on validity + counts instead.

#![allow(dead_code)]
// one instance per binary; no single consumer uses all of it
// Why a helper tree allows these: `crates/editor-core/tests/fixture/mod.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza

use std::collections::{BTreeMap, BTreeSet};

use editor_core::{
    BooleanValue, CancelToken, DocEdit, EvalOptions, Evaluation, Node, NodeStanding, ProfileDoc,
    ProfileProgram, RecipeNodeId, TubeWindow, ValuePayload, apply,
};
use geom_core::Decide;
use geom_core::Tol;
use topo::Body;

pub mod axis_projection;
pub mod blocks_on_one_floor;
pub mod boss;
pub mod boss_tangent_by_value;
pub mod cone_on_sphere;
pub mod cup;
pub mod cut_cylinder;
pub mod die;
pub mod die_chamfer;
pub mod die_composed;
pub mod die_composed_tour;
pub mod die_fillet;
pub mod die_pips;
pub mod die_tool;
pub mod drafted_box;
pub mod face_sketch;
pub mod heatsink;
pub mod heatsink_union;
pub mod hollow_tube_elbow;
pub mod hollow_tube_ring;
pub mod imported_cube;
pub mod islands;
pub mod kiss_carry;
pub mod loft_prism;
pub mod measured_web;
pub mod octant_turned_about_its_corner;
pub mod part_select;
pub mod path_sweeps;
pub mod pin_in_bore;
pub mod plate_param;
pub mod reshaped_rod;
pub mod revolves_on_one_axis;
pub mod shaft_and_bearing;
pub mod sink;
pub mod slots;
pub mod symmetric_plate;
pub mod table;
pub mod tangency;
pub mod tube_arc;
pub mod tube_ring;
pub mod vessel;

pub use super::fixture::Recorder;

/// **A body placed in the world where it stands, recorded**: the
/// placement and the identity bundle [`editor_core::stand`] writes (no
/// mate, and the constant `0` on every freedom), which the Python
/// bindings' `Doc.place(shapes)` writes too, so a corpus document and
/// its bound re-authoring are one log. The bundle reads nothing, so the
/// copy follows every variable its body reads.
pub trait PlacePart {
    /// **One copy of `body` in the world** (A10), placed where it
    /// stands. Returns the placement.
    fn place_part(&mut self, body: impl Into<editor_core::Operand>) -> RecipeNodeId;
}

impl PlacePart for Recorder {
    fn place_part(&mut self, body: impl Into<editor_core::Operand>) -> RecipeNodeId {
        self.place(body)
    }
}

/// **The world's motion turning a construction's own `z` onto the
/// world's `+y`**, its origin at the world's: `−turn/4` about `x`, so
/// its own `y` lies along the world's `−z` — the values of a bundle with
/// no mate ([`Recorder::in_world_by`]).
pub fn spun_about_y() -> Vec<(
    editor_core::Coord<editor_core::Operand>,
    editor_core::Formula,
)> {
    use editor_core::{Coord, Dimension, Formula, TargetAxis};
    let quarter = Formula::turn_over(4).expect("a quarter turn");
    let back = Formula::neg(quarter).expect("an angle negates");
    [TargetAxis::X, TargetAxis::Y, TargetAxis::Z]
        .into_iter()
        .map(|axis| (Coord::slide(axis), Formula::zero(Dimension::Length)))
        .chain([
            (Coord::Spin(Some(TargetAxis::X)), back),
            (
                Coord::Spin(Some(TargetAxis::Y)),
                Formula::zero(Dimension::Angle),
            ),
            (
                Coord::Spin(Some(TargetAxis::Z)),
                Formula::zero(Dimension::Angle),
            ),
        ])
        .collect()
}

/// **A meridian profile and its revolve** ([`revolved`]).
#[derive(Clone, Copy)]
pub struct Revolved {
    /// The meridian.
    pub profile: RecipeNodeId,
    /// The revolve.
    pub revolve: RecipeNodeId,
}

impl Revolved {
    /// **The wall the meridian's `k`-th step sweeps** (step 0 is the
    /// start): its first half, whose axis is the wall's.
    pub fn wall(self, r: &Recorder, k: usize) -> editor_core::StableName {
        let Some(Node::Profile(program)) = r.doc.node(self.profile) else {
            unreachable!("a meridian is a profile")
        };
        let leg = editor_core::ProfileEdgeRef::Piece {
            step: program.ids[0][k],
            role: editor_core::PieceRole::Leg,
            member: Vec::new(),
        };
        crate::fixture::fname(self.revolve, editor_core::RoleSeg::Band(leg.into()))
    }

    /// The revolve's body.
    pub fn body(self) -> editor_core::Operand {
        editor_core::Operand::output(self.revolve, 0)
    }

    /// The revolve's `axis` output.
    pub fn axis(self) -> editor_core::Operand {
        editor_core::Operand::output(self.revolve, 1)
    }
}

/// **`steps` as a one-loop profile revolved a full turn about the
/// profile's `y`**.
pub fn revolved(
    r: &mut Recorder,
    steps: Vec<editor_core::ProgramStep<editor_core::Formula>>,
) -> Revolved {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![editor_core::LoopProgram::Chain(steps).into()],
        ids: Vec::new(),
        on: None,
    }));
    let revolve = r.insert(crate::fixture::revolve_about(
        profile,
        (0.0, 0.0),
        crate::fixture::along_y(),
        crate::fixture::ang(std::f64::consts::TAU),
    ));
    Revolved { profile, revolve }
}

/// **A copy of `body` in the space `beside` is in**, placed by `placed`
/// (the identity bundle, [`editor_core::stand`], to stand it where its
/// numbers put it).
pub fn placed_in(
    r: &mut Recorder,
    beside: &editor_core::Operand,
    body: editor_core::Operand,
    placed: editor_core::Placed,
) -> RecipeNodeId {
    let space = r
        .doc
        .operand_space(beside)
        .expect("the body beside is in a space");
    let read = crate::fixture::body_read(&r.doc, body);
    r.insert(Node::place(
        editor_core::BodyRead::plain(read),
        editor_core::Operand::Var(space),
        placed.bundle(),
    ))
}

/// **A split's two halves placed in the world**, above then below:
/// each half is its port.
pub fn place_halves(r: &mut Recorder, split: RecipeNodeId) {
    r.place_part(editor_core::Operand::output(split, 0));
    r.place_part(editor_core::Operand::output(split, 1));
}

/// An exact mass-property oracle (dyadic dimensions only — see each
/// document's derivation comment).
#[derive(Debug, Clone, Copy)]
pub struct MassPin {
    /// The exact volume.
    pub volume: f64,
    /// The exact surface area, where it is also dyadic.
    pub area: Option<f64>,
}

/// One corpus document.
pub struct CorpusDoc {
    /// Stable identifier — the latency table's row key and the
    /// baseline JSON's map key. NEVER rename without refreshing the
    /// committed baseline.
    pub name: &'static str,
    /// One-line description (printed in the latency table).
    pub about: &'static str,
    /// The edits that authored `doc` from the empty document, as the
    /// corpus recorded them, or `None` for a document the corpus loads
    /// from a save file, which holds the state alone and records none.
    pub edits: Option<Vec<editor_core::DocEdit<ProfileProgram>>>,
    /// The document.
    pub doc: ProfileDoc,
    /// The node carrying the document's headline solid, if it has one
    /// (`None` for documents whose result is not a single body).
    pub result: Option<RecipeNodeId>,
    /// The exact mass oracle for `result`, where dyadic.
    pub pin: Option<MassPin>,
    /// D2's incremental-recompute probe: ONE parameter edit whose
    /// downstream cone is a PROPER subset of the document, so the run
    /// has something to reuse (asserted). It is a mid-DAG edit wherever
    /// the document has interior nodes; `declared_tangency` is two
    /// disjoint leaf chains and has none, so its bump edits a leaf and
    /// the reuse comes from the sibling chain.
    pub bump: DocEdit<ProfileProgram>,
    /// The node the bump edits — the root of the cone that must
    /// recompute (the test derives the cone independently from the
    /// DAG and asserts the counted reuse against it).
    pub bump_root: RecipeNodeId,
}

impl CorpusDoc {
    /// The document's node count.
    pub fn len(&self) -> usize {
        self.doc.len()
    }

    /// Whether the document is empty (never, in this corpus).
    pub fn is_empty(&self) -> bool {
        self.doc.is_empty()
    }

    /// The bumped document (the incremental-recompute probe's input).
    pub fn bumped(&self) -> ProfileDoc {
        apply(&self.doc, &self.bump, Tol::witness())
            .expect("corpus bump edit must apply")
            .doc
    }
}

/// The corpus, in a stable order.
pub fn documents() -> Vec<CorpusDoc> {
    vec![
        die::document(),
        table::document(),
        heatsink::document(),
        slots::document(),
        islands::document_105(),
        islands::document_106_depth1(),
        islands::document_106_depth2(),
        tangency::document(),
        sink::document(),
        cut_cylinder::document(),
        // M10-2: the measurement vocabulary, so the Dual/Interval
        // digests' Measure and Assertion arms are REACHED rather than
        // merely present.
        measured_web::document(),
        boss::document(),
        // `die_fillet` IS registered, as of the PR 12 gate fix
        // `5c8540f`. It was held out while the fillet battery's
        // clearance screen seeded a gap with
        // `T::from_f64(f64::INFINITY)` — NaI at the Interval scalar,
        // so the document was green at `f64` and refused at the
        // Interval scalar, which registry membership requires.
        // That sentinel is gone; the document runs the Interval lane
        // like every other row. It stays additionally pinned at both
        // scalars by `m5_pr12_fillet_node.rs`.
        die_fillet::document(),
        // `die_chamfer` (LIB-G16): `die_fillet`'s recipe with the
        // blend swapped, so the chamfer node carries the full registry
        // battery — every ε, the Interval lane, persistence, latency —
        // and the two documents are comparable at every row.
        die_chamfer::document(),
        die_pips::document(),
        // LIB-PLACEDUNION's two register payoffs, each the grouped
        // TWIN of a document already here (`heat_sink`; the die tour's
        // pip tool): the ungrouped originals stay, so the two are
        // asserted against each other rather than against a re-derived
        // oracle (`lib_placedunion.rs`).
        heatsink_union::document(),
        die_tool::document(),
        // `face_sketch` (DOCM-1): a boss sketched ON the box's top face,
        // placed by a plane mate naming that face, so the placement
        // carries the standard rows
        // (every ε, the Interval lane under DM1c, persistence, latency).
        face_sketch::document(),
        // `part_select` (DOCM-2): a split's two halves read by port and
        // a row's middle member read as `row[1]` and placed, each
        // consumed downstream, so every standard row (every ε, the
        // Interval lane, persistence, latency) runs both.
        part_select::document(),
        // `symmetric_plate`: a mirror is a construction, and a symmetric
        // part is a body unioned with its mirror across its own face.
        symmetric_plate::document(),
        // `loft_prism` (M6-3): R5 shape (iii)'s loft body — the
        // Band 4 corpus's first NURBS-walled solid. Standard rows
        // (every ε, interval lane, persistence, latency) for free by
        // membership; the derived-volume bracket pin lives with the
        // builder's acceptance suite.
        loft_prism::document(),
        // `die_composed` (M6 unit 1, registered by M6-5): the
        // composition surgery as a recipe — box blends, octants and
        // the pip-rim TORUS BAND behind ONE `Node::Fillet`. It sat
        // BESIDE this registry for a milestone, with its refusal
        // pinned: `Node::Fillet` was every-edge, and every pipped body
        // carries cap MERIDIAN edges (two half-caps on one sphere, no
        // wedge) the battery then refused. M6-5
        // gave the node a SELECTION and the surgery a naming emitter,
        // so the fourteen edges that do have wedges can be named and
        // the two that do not can be left out. The flipped pin and the
        // selection's provenance live in `m6_composed_node.rs`.
        die_composed::document(),
        // `die_composed_tour` (LIB-CORPUS-DIE): the same surgery at the
        // size the demo tour renders it — 21 pips fused by ONE n-ary
        // union into one grouped tool, 12 box edges and 42 rim arcs
        // behind member-keyed names. It is the ONE document here the
        // registry does not
        // author: the demo tour is its single authoring site and the
        // document crosses as committed bytes, because `demos/tour` is
        // a detached workspace this crate must not depend on. The
        // module docs carry the regeneration line, how the file is read
        // at every ε row, and which of the tour's three fillets the
        // document leaves out.
        die_composed_tour::document(),
        plate_param::document(),
        // `kiss_carry` (SEAT-5): the one corpus boolean whose result
        // carries NON-EMPTY surviving contacts — the discovered
        // corner kiss, then the same record carried from the operand
        // into the next union. Registered so a pin can
        // tell a lowering that carries the tier-3′ records from one
        // that drops them.
        kiss_carry::document(),
        // LIB-TUBE's two-by-two, WHOLE. It began as the DIAGONAL —
        // `tube_ring` (solid, full) against `hollow_tube_elbow`
        // (hollow, windowed) — chosen because a pair sharing a window
        // or a kind would leave half the vocabulary with no registry
        // battery. That pair covers each term and separates neither:
        // varying both axes at once, nothing here could tell "the
        // solid door works" from "the full window works".
        //
        // The other two corners close that. `tube_arc` holds the kind
        // and moves the window; `hollow_tube_ring` holds the window
        // and moves the kind. Each axis is now varied with the other
        // held, and the fourth corner earns its place twice over: a
        // CLOSED hollow tube is the only one of the four whose body is
        // TWO shells in one solid — the inner wall closes on itself
        // into a sealed void — which is a topology no other corner of
        // this square produces.
        //
        // All four stay `die_chamfer`-sized, two and two nodes, and
        // none is a transcription of a tour stop.
        tube_ring::document(),
        tube_arc::document(),
        hollow_tube_elbow::document(),
        hollow_tube_ring::document(),
        // `reshaped_rod` (EDIT-PROGRAM): the one document whose log
        // holds a `SetProgram` — a rod's section on a block, its
        // crease filleted, then the block's program reshaped under
        // the fillet with the crease's name rebound by the door. The
        // registry battery is what makes the reshaping's rewrite a
        // persisted, loaded, name-digested fact rather than a row's.
        reshaped_rod::document(),
        // INTENT stage 6's scenes that every lane evaluates; the rest
        // stand beside the registry ([`stage6_beside_the_registry`]).
        pin_in_bore::document(),
        axis_projection::document(),
        blocks_on_one_floor::document(),
        revolves_on_one_axis::document(),
        // A path sweep along an L and along an S, so `Sweep` and `Path`
        // carry the standard rows.
        path_sweeps::document(),
    ]
}

/// **INTENT stage 6's scenes beside the registry**: most are short of
/// registry membership, which requires every node green at every lane, and
/// `coincidence_door.rs` pins where they stop, or (the press fit written
/// over two equal variables) one is a variant read for the census only.
/// `shaft_and_bearing`, its one-radius variant and `boss_tangent_by_value`
/// are green at `f64` and their unions escalate at `Interval`;
/// `cone_on_sphere` is green at `f64` and `Interval` at every ε and its
/// union refuses at a dual, which certifies no tangency's witness.
/// `shaft_and_bearing::with_a_ball` (green at `f64`, certifying at
/// `Interval` at every ε) and `shaft_and_bearing::rounded_mouth` (green
/// at every lane and ε) meet the bar and stay here by choice:
/// `coincidence_door.rs` already pins each at every ε, and [`documents`]
/// would spend the whole registry battery on them on every PR that
/// selects editor-core.
/// The per-row door census reads them beside [`documents`], so the rows
/// they reach are counted.
pub fn stage6_beside_the_registry() -> Vec<CorpusDoc> {
    vec![
        pin_in_bore::two_variables(),
        shaft_and_bearing::document(),
        shaft_and_bearing::one_radius(),
        boss_tangent_by_value::document(),
        shaft_and_bearing::rounded_mouth(),
        shaft_and_bearing::with_a_ball(),
        cone_on_sphere::document(),
    ]
}

/// The transitive downstream cone of `root` (inclusive) over the
/// recipe DAG's input edges — computed independently of the
/// evaluator, so the counted-reuse assertions have a real oracle.
pub fn cone(doc: &editor_core::ProfileDoc, root: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
    let mut set = BTreeSet::new();
    set.insert(root);
    // The corpus writes no forward read, so one sweep in insertion
    // order suffices.
    for id in doc.ids() {
        if doc.upstream(id).iter().any(|i| set.contains(i)) {
            set.insert(id);
        }
    }
    set
}

/// Evaluates a document at scalar `T` with default options.
pub fn eval<T: editor_core::test_support::AnyEvaluate>(doc: &ProfileDoc) -> Evaluation<T> {
    editor_core::test_support::evaluate_any::<T>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

/// The per-node failure report of an evaluation (empty when green).
pub fn failures<T: topo::AtRestPolicy + Decide>(ev: &Evaluation<T>) -> Vec<String> {
    ev.stands()
        .filter_map(|(id, r)| match r {
            Ok(_) => None,
            Err(NodeStanding::Failed { .. }) => Some(format!(
                "{id:?} FAILED: {:?}",
                ev.node_error(id).expect("a failed node's own error")
            )),
            Err(NodeStanding::Poisoned { through, .. }) => {
                Some(format!("{id:?} poisoned through {through:?}"))
            }
            Err(other) => unreachable!("a held entry stands as {other:?}"),
        })
        .collect()
}

/// The single body a node evaluated to (`Body` payload, a boolean's
/// nonempty body, or an instance's copies read as its part product),
/// where it stands in its space.
pub fn body_of<T: Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, id: RecipeNodeId) -> Body<T> {
    match &ev.value(id).expect("node evaluated to a value").payload {
        ValuePayload::Body(b) => crate::fixture::in_space(b),
        ValuePayload::Boolean(BooleanValue::Body { body, .. }) => crate::fixture::in_space(body),
        other => panic!("expected a single body, got {}", other.kind_name()),
    }
}

/// **The finished body node `id` holds, with its records**, in its own
/// coordinates: for a reader of what is frame-free (its volume, its
/// entity counts), which a body re-finished without its records cannot
/// stand for.
pub fn finished_of<T: Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> std::sync::Arc<T::Finished> {
    let held = match &ev.value(id).expect("node evaluated to a value").payload {
        ValuePayload::Body(b) | ValuePayload::Boolean(BooleanValue::Body { body: b, .. }) => {
            b.holding()
        }
        other => panic!("expected a single body, got {}", other.kind_name()),
    };
    held.finished(geom_core::Tol::witness())
        .unwrap_or_else(|e| panic!("the node's body is finished: {e:?}"))
}

/// The single body a read holds: its output's body
/// ([`Evaluation::read_body`] at 0), a split's port that half, a
/// family's member 0, where it stands in its space.
pub fn read_body<T: Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    doc: &ProfileDoc,
    read: editor_core::VarId,
) -> Body<T> {
    assert!(
        doc.var(read).and_then(|var| var.def().output()).is_some(),
        "a read of a live output"
    );
    // A family's read holds its members' bodies, member 0 at body 0
    // (`Evaluation::read_body`, through the one door).
    crate::fixture::in_space(
        ev.read_body(read, 0)
            .unwrap_or_else(|standing| panic!("node evaluated: {standing}"))
            .unwrap_or_else(|e| panic!("the read holds one body: {e}")),
    )
}

/// **The node kinds no document can evaluate to a value** — the
/// evaluation frontier, read by every suite that requires each kind
/// evaluated somewhere (`m4_pr8_corpus`, `names_verbatim_edge_evaluator`).
///
/// - `World` and `Space`: each defines one `Space` variable, which
///   holds nothing, and is scheduled nowhere (`eval::schedule`); a
///   placement reads it as its target and a constraint the world as a
///   side, never as a value.
///
/// Each reader holds its entries in both directions, so a kind that
/// starts evaluating reds until it is removed here.
pub const NEVER_EVALUATES: [&str; 2] = ["World", "Space"];

/// **The node kinds that evaluate, but only in documents beside this
/// registry** — so [`documents`] cannot cover them while
/// [`NEVER_EVALUATES`] does not list them.
///
/// - `Shell`: its documents ([`cup`], [`vessel`]) evaluate, and
///   `lib_g17_shell_node.rs` runs them, but registry membership requires
///   `Dual64`, and a dual has no shell door (`lib_g17_shell_node.rs`
///   pins the typed refusal). It leaves this list when the registry's
///   dual row can name a document whose lowering has no dual lane, or
///   when the door gains one.
/// - `Draft`: the same, for the same reason: a dual has no draft door
///   (`a_draft_is_a_document_node.rs` pins the refusal). Its document is
///   [`drafted_box`].
/// - `Import`: the same: a dual has no import door
///   (`an_import_is_a_document_node.rs` pins the refusal). Its document
///   is [`imported_cube`].
pub const BESIDE_THE_REGISTRY: [&str; 3] = ["Shell", "Draft", "Import"];

/// The node kinds a document exercises (the coverage tally's domain).
///
/// Hand-written, not welded to `Node`, and without `InstantiatePart`,
/// `Datum` or `Mate`: `work/vigil/corpus-node-kinds-roster-is-hand-written.md`.
pub const NODE_KINDS: [&str; 24] = [
    "Profile",
    "Path",
    "Extrude",
    "Revolve",
    // M5 PR 12's constant-radius rolling-ball fillet — COVERED, by
    // the registered `die_fillet` document (the Interval-scalar
    // blocker that once held it out of the registry is gone; see
    // `documents()`).
    "Fillet",
    // LIB-G16's twin — COVERED, by the registered `die_chamfer`
    // document.
    "Chamfer",
    "Split",
    "Mirror",
    // The three booleans are three nodes: a union and an intersect over
    // a `Bodies` argument, a subtract over its binary `from`/`tool`.
    "Union",
    "Intersect",
    "Subtract",
    // D′3's fourth operator — COVERED, by every document whose product
    // reads several world copies.
    "Assemble",
    // M5 PR 10's definitional feature nodes: `Loft` is covered by
    // `loft_prism`, and `Sweep` by `path_sweeps`.
    "Loft",
    "Sweep",
    // LIB-TUBE's pair — COVERED, by four registered documents now
    // (`tube_ring`, `tube_arc`, `hollow_tube_elbow`,
    // `hollow_tube_ring`): the whole two-by-two rather than its
    // diagonal. Two kinds because the two
    // artifacts differ (RECIPE-DOORS D4 as revised), so they are two
    // tally rows and not one.
    "Tube",
    "HollowTube",
    // The hollowing door. Its two documents, `cup` and `vessel`, sit
    // BESIDE this registry rather than in it (their module docs: a
    // dual has no shell door, and membership requires every document
    // green at `Dual64`), so the row is listed and reported UNCOVERED
    // by `vocabulary_coverage_is_total`'s frontier rather than
    // pretending coverage.
    "Shell",
    // Beside the registry, as `Shell` is ([`BESIDE_THE_REGISTRY`]).
    "Draft",
    "Import",
    // M10-2's measurement sinks. Listed because `measured_web` now
    // registers them: the hold-out that kept them off this roster was
    // correct only while no corpus document carried one, and a
    // listed-but-uncovered kind fails the tally in the other
    // direction.
    "Measure",
    "Assertion",
    // The placement: every document's product is its copies.
    "Place",
    // The world: in every document, authored by none, so it reads zero
    // here and is exempt through `NEVER_EVALUATES`.
    "World",
    // A `new_space()`: it holds nothing and is scheduled nowhere, and
    // no corpus document places into one, so it reads zero here and is
    // exempt through `NEVER_EVALUATES`.
    "Space",
];

/// The edit kinds the corpus is required to exercise — the coverage
/// tally's DOMAIN, not the `DocEdit` vocabulary.
///
/// It is a SUBSET, deliberately and visibly: `SetMembers`,
/// `SetLoftSections`, `RemoveConstraint`, `RemoveConstraints`,
/// `RenameVar`, `DeleteVar`, `UpdateReference`, `SetBoundShape`,
/// `ReplaceImportFile` and `SetImportUncertainty` are
/// arms of `DocEdit` that no corpus document authors, and listing them
/// here would report ten permanent misses
/// rather than covering anything. `AddConstraint` is not listed
/// either: no corpus document authors one, its placements being
/// written whole.
/// `SetConstraints` is listed: a placement's bundle is written whole.
/// `SetProduct` is listed: every document says its product.
/// `SetYields` is listed: every document with a pattern says what its
/// binder yields (D10 `[repetition]`).
/// `SetProgram` is
/// listed: `reshaped_rod` authors one, the first persisted in the
/// tree. What guards the
/// vocabulary itself is not this list but [`edit_kind`]'s match, which
/// is exhaustive with no wildcard: a further `DocEdit` arm fails the
/// BUILD there and its author then decides whether the corpus should
/// exercise it, rather than the arm slipping in unnamed.
///
/// `m4_pr8_corpus`'s `vocabulary_coverage_is_total` reads this list and
/// the tally in both directions, so a kind listed and never exercised
/// is as red as a kind exercised and never listed.
pub const EDIT_KINDS: [&str; 23] = [
    "InsertNode",
    "DeleteNode",
    "SetProgram",
    "SetParam",
    "SetStructuralParam",
    "SetExpression",
    "DeclareVar",
    "DefineVar",
    "SetVarValue",
    "SetVarUnit",
    "SetVarDistribution",
    "Rebind",
    "ReWitness",
    "ReWitnessBulk",
    "SetAppearance",
    "ClearAppearance",
    "SetTolerance",
    "SetAppearanceMeta",
    "ClearAppearanceMeta",
    "SetLabel",
    "SetConstraints",
    "SetProduct",
    "SetYields",
];

/// The SUB-kinds the corpus must also cover in full: a document that
/// repeats by an index, and every tube window.
pub const SUB_KINDS: [&str; 5] = [
    // An index declared (D10 `[repetition]`): the registry's families.
    "Var::Index",
    // LIB-TUBE's two-by-two, all four corners. `lib_tube_node.rs`
    // still exercises each directly and keeps `HollowTube::Full`'s
    // cavity closed-form row; the registry battery reaches them too.
    "Tube::Full",
    "Tube::Arc",
    "HollowTube::Arc",
    "HollowTube::Full",
];

/// The sub-kind tally names a node contributes (possibly none).
pub fn sub_kinds<P, S: editor_core::Slot>(node: &Node<P, S>) -> Vec<&'static str> {
    match node {
        Node::Union { .. }
        | Node::Intersect { .. }
        | Node::Assemble { .. }
        | Node::Subtract { .. } => Vec::new(),
        // EXHAUSTIVE on purpose (review MIN-2): no wildcard arm, so a
        // new `Node` variant is a COMPILE error here rather than a
        // silently uncovered sub-kind, matching the compile-time totality
        // `node_kind`/`edit_kind` already have.
        // A tube's WINDOW is a sub-kind on the same footing as a
        // pattern's rule: it decides the body's whole topology (a
        // closed ring against a capped elbow, and for the hollow kind
        // a cavity against an annular section), so a corpus that
        // covered only one of the two would read as covering "tube".
        Node::Tube { window, .. } => vec![match window {
            TubeWindow::Full => "Tube::Full",
            TubeWindow::Arc { .. } => "Tube::Arc",
        }],
        Node::HollowTube { window, .. } => vec![match window {
            TubeWindow::Full => "HollowTube::Full",
            TubeWindow::Arc { .. } => "HollowTube::Arc",
        }],
        Node::Profile(_)
        | Node::Path(_)
        | Node::Extrude { .. }
        | Node::Revolve { .. }
        | Node::Fillet { .. }
        | Node::Chamfer { .. }
        // A shell's SEALED form (an empty `open`) and its OPENED form
        // are one node kind and one door (`shell_open` with an empty
        // designation IS `shell`); the sub-kind axis would name a
        // payload's emptiness, which no other kind counts either.
        | Node::Shell { .. }
        | Node::Draft { .. }
        | Node::Split { .. }
        | Node::Mirror { .. }
        | Node::Place { .. }
        | Node::Datum { .. }
        | Node::World
        | Node::Space
        | Node::Loft { .. }
        | Node::Sweep { .. }
        | Node::Import { .. }
        | Node::Measure { .. }
        | Node::Assertion(_)
        | Node::InstantiatePart { .. } => Vec::new(),
    }
}

/// The node kind's tally name: one per [`Node`] VARIANT, which is what
/// the census counts. Not `editor_core::node_kind_noun`, whose words
/// split a kind where this tally's sub-kind half (`sub_kinds`) already
/// counts on its own.
pub fn node_kind<P, S: editor_core::Slot>(node: &Node<P, S>) -> &'static str {
    match node {
        Node::Profile(_) => "Profile",
        Node::Path(_) => "Path",
        Node::Extrude { .. } => "Extrude",
        Node::Revolve { .. } => "Revolve",
        Node::Fillet { .. } => "Fillet",
        Node::Chamfer { .. } => "Chamfer",
        Node::Shell { .. } => "Shell",
        Node::Draft { .. } => "Draft",
        Node::Tube { .. } => "Tube",
        Node::HollowTube { .. } => "HollowTube",
        Node::Split { .. } => "Split",
        Node::Mirror { .. } => "Mirror",
        Node::Union { .. } => "Union",
        Node::Assemble { .. } => "Assemble",
        Node::Intersect { .. } => "Intersect",
        Node::Subtract { .. } => "Subtract",
        Node::Place { .. } => "Place",
        Node::Datum { .. } => "Datum",
        Node::World => "World",
        Node::Space => "Space",
        Node::Loft { .. } => "Loft",
        Node::Sweep { .. } => "Sweep",
        Node::Import { .. } => "Import",
        Node::Measure { .. } => "Measure",
        Node::Assertion(_) => "Assertion",
        Node::InstantiatePart { .. } => "InstantiatePart",
    }
}

/// The edit kind's tally name.
pub fn edit_kind(edit: &DocEdit<ProfileProgram>) -> &'static str {
    match edit {
        DocEdit::InsertNode { .. } => "InsertNode",
        DocEdit::DeleteNode { .. } => "DeleteNode",
        DocEdit::SetMembers { .. } => "SetMembers",
        DocEdit::SetProduct { .. } => "SetProduct",
        DocEdit::SetYields { .. } => "SetYields",
        DocEdit::SetLoftSections { .. } => "SetLoftSections",
        DocEdit::ReplaceImportFile { .. } => "ReplaceImportFile",
        DocEdit::SetImportUncertainty { .. } => "SetImportUncertainty",
        DocEdit::SetProgram { .. } => "SetProgram",
        DocEdit::SetDrawnOn { .. } => "SetDrawnOn",
        DocEdit::SetShellOpen { .. } => "SetShellOpen",
        DocEdit::SetParam { .. } => "SetParam",
        DocEdit::SetStructuralParam { .. } => "SetStructuralParam",
        DocEdit::SetExpression { .. } => "SetExpression",
        DocEdit::DeclareVar { .. } => "DeclareVar",
        DocEdit::DefineVar { .. } => "DefineVar",
        DocEdit::SetVarValue { .. } => "SetVarValue",
        DocEdit::SetVarUnit { .. } => "SetVarUnit",
        DocEdit::SetVarDistribution { .. } => "SetVarDistribution",
        DocEdit::RenameVar { .. } => "RenameVar",
        DocEdit::DeleteVar { .. } => "DeleteVar",
        DocEdit::Rebind { .. } => "Rebind",
        DocEdit::ReWitness { .. } => "ReWitness",
        DocEdit::ReWitnessBulk { .. } => "ReWitnessBulk",
        DocEdit::SetAppearance { .. } => "SetAppearance",
        DocEdit::ClearAppearance { .. } => "ClearAppearance",
        DocEdit::SetTolerance { .. } => "SetTolerance",
        DocEdit::SetAppearanceMeta { .. } => "SetAppearanceMeta",
        DocEdit::ClearAppearanceMeta { .. } => "ClearAppearanceMeta",
        DocEdit::AddConstraint { .. } => "AddConstraint",
        DocEdit::RemoveConstraint { .. } => "RemoveConstraint",
        DocEdit::RemoveConstraints { .. } => "RemoveConstraints",
        DocEdit::SetConstraints { .. } => "SetConstraints",
        DocEdit::UpdateReference { .. } => "UpdateReference",
        DocEdit::SetLabel { .. } => "SetLabel",
        DocEdit::SetBoundShape { .. } => "SetBoundShape",
    }
}

/// A kind-name -> covering-document-names tally.
pub type Tally = BTreeMap<&'static str, Vec<&'static str>>;

/// The corpus-wide vocabulary tallies (node kinds, node sub-kinds,
/// edit kinds), derived from the documents themselves.
///
/// Node kinds come from the INSERTED nodes (the recorded edits, where a
/// document has them) as well as the document's DAG, so a node the
/// corpus inserts and later deletes — the `DeleteNode` arm needs one —
/// still counts as exercised.
pub fn vocabulary() -> (Tally, Tally, Tally) {
    let mut nodes: Tally = BTreeMap::new();
    let mut subs: Tally = BTreeMap::new();
    let mut edits: Tally = BTreeMap::new();
    for d in documents() {
        let mut seen_n = BTreeSet::new();
        let mut seen_s = BTreeSet::new();
        let note = |n: &editor_core::Node<editor_core::ProfileProgram>,
                    seen_n: &mut BTreeSet<&'static str>,
                    seen_s: &mut BTreeSet<&'static str>| {
            seen_n.insert(node_kind(n));
            seen_s.extend(sub_kinds(n));
        };
        for id in d.doc.ids() {
            note(
                d.doc.node(id).expect("ordered node exists"),
                &mut seen_n,
                &mut seen_s,
            );
        }
        let mut seen_e = BTreeSet::new();
        for e in d.edits.iter().flatten().chain(std::iter::once(&d.bump)) {
            seen_e.insert(edit_kind(e));
            if let DocEdit::InsertNode { node, .. } = e {
                seen_n.insert(node_kind(node));
                seen_s.extend(sub_kinds(node));
            }
            if let DocEdit::DeclareVar {
                def: editor_core::VarDecl::Index { .. },
                ..
            } = e
            {
                seen_s.insert("Var::Index");
            }
        }
        for k in seen_n {
            nodes.entry(k).or_default().push(d.name);
        }
        for k in seen_s {
            subs.entry(k).or_default().push(d.name);
        }
        for k in seen_e {
            edits.entry(k).or_default().push(d.name);
        }
    }
    (nodes, subs, edits)
}
