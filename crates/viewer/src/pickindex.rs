//! The pick index, and what is under the cursor.
//!
//! [`PickIndex`] is built once per (evaluation generation, δ) — the
//! tessellations the picture is drawn from, the addresses into them,
//! and the queries that turn a cursor into a name, up to and
//! including what a pick MEANS.
//!
//! What a frame MARKS because of a pick is not here: that is
//! [`crate::marks`], which takes a built index as an argument, reads
//! it through the public doors below only, and answers *what should
//! be lit* for a different set of consumers (`gpu`, `blend`,
//! `app`, and [`crate::pane::viewport`] alongside the cursor paths,
//! which are [`crate::pane::viewport`]'s alone).
//!
//! # What is under the cursor
//!
//! - the **ray path** — [`PickIndex::pick_for`] (and its
//!   display-view-less wrapper [`PickIndex::pick`]) un-projects
//!   nothing itself; it takes a ray (from
//!   [`crate::Camera::ray_through`]) and hands it to the shipped
//!   `pick_face` service, whose answer is a `StableName`;
//! - the **screen path** — [`PickIndex::edge_at_for`] and the
//!   priority door [`PickIndex::hovered_for`] above it. An edge has no
//!   area on screen, so it cannot be found by a ray; this half
//!   projects the drawn edge polylines and measures PIXELS, seeded by
//!   the ray path's own answer;
//! - the **id map** — [`PickIndex::ids`], the pure pair
//!   `id ↔ (node, body, patch)` that the GPU id-buffer pass writes and
//!   reads back;
//! - the **drawn mesh** — [`PickIndex::parts`] are the very
//!   tessellations the picture is built from, so what is drawn and
//!   what is picked are one tessellation rather than two that agree
//!   most of the time;
//! - **what a pick MEANS** — [`PickIndex::op_for`] and
//!   [`PickIndex::op_under`] turn a [`PickAction`] into a
//!   [`SessionOp`], including the miss rule, and
//!   [`PickIndex::hovered_for`] carries the priority rule that an edge
//!   or a committed profile's outline within [`EDGE_PICK_RADIUS_PX`]
//!   beats the face behind it. **The
//!   picking POLICY is here**, in the one door hovering and clicking
//!   both read, so the two cannot disagree.
//!
//! # Why the index holds `NodePick`s and not meshes
//!
//! Arena keys collide numerically across sibling nodes, so a pick
//! index paired with the wrong `(node, body)` answers a plausible,
//! confidently wrong name instead of an error (issue #1098, and
//! `PickTarget`'s own contract). `NodePick` establishes that pairing
//! by construction and offers no other constructor, so the pairing
//! cannot drift as this structure grows a field. **Nothing here
//! re-pairs a mesh with a node by hand, and this type offers no door
//! through which it could** — and neither does anything below it: the
//! raw mints are behind `editor-core`'s `test-support` feature, which
//! no consumer's manifest enables, so this is the local half of a claim
//! the whole stack now makes (`pncad::select`'s own docs).
//!
//! # Staleness is by picture, and it is a discard
//!
//! The key is [`PictureKey`] — the session's evaluation generation and
//! the δ the copies were tessellated at, as one value because it is one
//! question. A [`PickIndex`] built for one picture is never repaired
//! against another: [`PickIndex::current_for`] answers whether the
//! index still describes the picture on screen, and a stale one is
//! dropped and rebuilt whole. Re-pairing by hand is the failure #1098
//! exists to name. WHEN a rebuild is asked for, and what is done with
//! the answer, is not this module's: that is
//! [`crate::pickcache::PickCache`] over the index seam.
//!
//! Module kind: **vocabulary** (`crates/viewer/README.md`, Module
//! boundaries). It names no driver type and no `app`-only crate.

use pncad::document::say;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use editor_core::resolve::RimNameFault;
use pncad::document::{
    Doc, Evaluation, Frame, ProfileProgram, RecipeNodeId, Said, Say, Sentence, Speaker, VarId,
};
use pncad::geom_core::{Affine3, Point3, Tol};
use pncad::prelude::StableName;
use pncad::select::{
    HitTestError, NameLookupError, NodePick, NodePickError, PickHit, PickMemo, PickTarget, Ray,
    UnnamedEntity, pick_face,
};
// The kernel's band order over the front and a mark beside it: a
// DIRECT edge rather than a re-export on the façade's root, the ruling
// `pncad`'s own crate docs state for a door the façade does not carry.
use editor_core::resolve::{Mark, mark_in_front, pick_front};

use crate::camera::{Camera, CameraError};
use crate::display::DisplayView;
use crate::generation::Generation;
use crate::input::{PickAction, ViewportSize};
use crate::nodes::DrawnBody;
use crate::scene::{DisplayTolerance, SceneError, SceneMesh, ScenePart};
use crate::session::{
    EdgeSelection, FaceSelection, Hovered, Selection, SessionOp, VertexSelection,
};
use crate::world::Shown;

/// One drawn face patch, addressed the way selection speaks: the node
/// whose body carries it, which output body, and the patch's position
/// in that body's tessellation.
///
/// The patch position is a position in a `Mesh`'s patch list — a
/// display coordinate, valid for one tessellation — and NOT an arena
/// key. It never leaves the generation it was minted under, which is
/// what [`IdMap`] is keyed by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PatchId {
    /// The node whose evaluated body carries the patch.
    pub node: RecipeNodeId,
    /// The output body index within that node's value.
    pub body: u32,
    /// The patch's position in that body's tessellation.
    pub patch: usize,
}

/// One drawn edge polyline, addressed the way selection speaks: the
/// node whose body carries it, which output body, and the polyline's
/// position in that body's tessellation.
///
/// The boundary position is a position in a `Mesh`'s boundary list —
/// a display coordinate, valid for one tessellation — and NOT an arena
/// key, for exactly the reason [`PatchId`] is not one. **This is what
/// keeps the edge hit test on the legal side of G1**: the geometry of
/// the test (project the polyline, measure pixels) is layer-3 work,
/// and the only thing that crosses back down is a position, which
/// `NodePick::boundary_names` inverts to a [`StableName`]. The
/// `topo::EdgeKey` behind it never leaves editor-core.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EdgeId {
    /// The node whose evaluated body carries the edge.
    pub node: RecipeNodeId,
    /// The output body index within that node's value.
    pub body: u32,
    /// The polyline's position in that body's tessellation.
    pub boundary: usize,
}

crate::vocab::vocabulary! {
    /// Which entity kinds a pick may answer with — the caller's half of
    /// the priority rule.
    ///
    /// **Why a tool gets a say at all.** Edge-beats-face is a rule about
    /// what the user is AIMING at, and it is right for a bare cursor. It
    /// is wrong for a tool that can only use one kind: the placement editor takes
    /// faces, and on a real part whole faces are within
    /// [`EDGE_PICK_RADIUS_PX`] of their own boundary everywhere — a narrow
    /// shelf, a small hole's cylindrical wall — so with edges always
    /// winning those faces became unpickable while the tool was open.
    ///
    /// **The blend tool is the mirror case and the second data point.**
    /// It consumes edges and nothing else, so a click that lands on a
    /// face is a click the tool cannot use: unfiltered, a cursor eight
    /// pixels off an edge silently re-selects the wall behind it and the
    /// user's click does nothing they can see. [`PickKinds::EdgesOnly`]
    /// makes that miss a MISS — nothing is picked, exactly as a cursor
    /// over the background picks nothing — so the answer is either an
    /// edge the tool takes or an honest empty.
    ///
    /// **A profile is the third.** A committed profile's outline is
    /// pickable, and most tools' seats read none; a tool handed one
    /// it cannot use drops it (the placement editor) or seats a node its door
    /// refuses. So the outline answers under [`PickKinds::Any`], the bare
    /// cursor's rule, and under [`PickKinds::OutlinesOnly`], a tool's
    /// whose every seat reads one, and every other rule leaves it out
    /// ([`PickKinds::admits`]).
    ///
    /// **This is deliberately not a filter vocabulary.** Each variant is
    /// one answer to the one question the shipped tools actually ask, one
    /// per shape of tool the GUI has shipped, threaded through the one
    /// door that decides priority so a tool cannot get a different rule by
    /// re-implementing it; the enum is exhaustively matched at that door.
    /// Which filters are offered where — a general "kinds admitted" set, a
    /// per-tool cursor hint — is GQ7's open clause and issue #1379, which
    /// now carries two concrete tools rather than one; nothing here
    /// forecloses it.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum PickKinds {
        /// The bare cursor's rule: an edge or a committed profile's
        /// outline within [`EDGE_PICK_RADIUS_PX`] beats the face behind
        /// it.
        #[default]
        Any,
        /// The bare cursor's rule less profiles: what a tool that reads
        /// bodies through their faces and edges picks with, and a mate
        /// kind that reads a face or an edge.
        FacesAndEdges,
        /// Faces only: the edge test is not run, so the answer is the
        /// ray path's face or nothing.
        FacesOnly,
        /// Faces and datums' squares: what a seat reading a plane picks
        /// with — a face's, or a datum's through its role.
        FacesAndDatums,
        /// Edges only: the edge test runs, and a cursor that no edge wins
        /// answers NOTHING rather than the face the ray met.
        EdgesOnly,
        /// Profiles' and paths' outlines only: what a tool whose every
        /// seat is filled by one picks with, so a body beside the outline
        /// is not taken for it.
        OutlinesOnly,
        /// Faces and edges with vertices beating edges: the edge that
        /// wins answers its end within [`VERTEX_PICK_RADIUS_PX`] where
        /// there is one — what a tool reading a point off a vertex picks
        /// with.
        WithVertices,
    }

    /// Every rule.
    pub const ALL;
}

crate::vocab::vocabulary! {
    /// **What a pick can answer with**: an entity of a drawn body, or a
    /// committed profile by its drawn outline. The subject of
    /// [`PickKinds::admits`], the one table that says which rule takes
    /// which.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PickedKind {
        /// A face of a drawn body.
        Face,
        /// An edge of a drawn body.
        Edge,
        /// A vertex of a drawn body.
        Vertex,
        /// A committed profile or path, by its outline.
        Outline,
        /// A datum, by its drawn square (D10 `[placement.datums]`): a
        /// mate's far side of any kind but a direction, and a mirror's or
        /// a split's plane, read it through a role of its frame.
        Datum,
    }

    /// Every kind.
    pub const ALL;
}

impl PickedKind {
    /// **The pick kind a body entity is**; `None` for a whole body,
    /// which no cursor picks.
    #[must_use]
    pub fn of(entity: pncad::select::EntityKind) -> Option<Self> {
        use pncad::select::EntityKind as E;
        match entity {
            E::Face => Some(Self::Face),
            E::Edge => Some(Self::Edge),
            E::Vertex => Some(Self::Vertex),
            E::Body => None,
        }
    }
}

impl PickKinds {
    /// **Whether a cursor under this rule may answer `kind`** — the one
    /// table; the cursor walk ([`PickIndex::hovered_for`]) and every
    /// tool's rule read it and nothing else.
    #[must_use]
    pub fn admits(self, kind: PickedKind) -> bool {
        use PickedKind as K;
        match (self, kind) {
            (Self::Any, K::Face | K::Edge | K::Outline | K::Datum)
            | (Self::FacesAndEdges, K::Face | K::Edge | K::Datum)
            | (Self::FacesOnly, K::Face)
            | (Self::FacesAndDatums, K::Face | K::Datum)
            | (Self::EdgesOnly, K::Edge)
            | (Self::OutlinesOnly, K::Outline)
            | (Self::WithVertices, K::Face | K::Edge | K::Vertex | K::Datum) => true,
            (Self::Any, K::Vertex)
            | (Self::FacesAndEdges, K::Vertex | K::Outline)
            | (Self::FacesOnly, K::Edge | K::Vertex | K::Outline | K::Datum)
            | (Self::FacesAndDatums, K::Edge | K::Vertex | K::Outline)
            | (Self::EdgesOnly, K::Face | K::Vertex | K::Outline | K::Datum)
            | (Self::OutlinesOnly, K::Face | K::Edge | K::Vertex | K::Datum)
            | (Self::WithVertices, K::Outline) => false,
        }
    }

    /// **What a cursor that met none of these kinds met**, in the words
    /// a miss is said in: under an edges-only rule a face's material is
    /// no edge, not nothing.
    #[must_use]
    pub fn nothing(self) -> &'static str {
        match self {
            Self::Any | Self::FacesAndEdges | Self::WithVertices => "nothing",
            Self::FacesOnly => "no face",
            Self::FacesAndDatums => "no face or datum",
            Self::EdgesOnly => "no edge",
            Self::OutlinesOnly => "no profile or path",
        }
    }
}

/// **How close a cursor must come to a drawn edge for the edge to
/// beat the face behind it**, in physical pixels.
///
/// GQ7 leaves pick-priority — "which entity wins when a click hits
/// several" — a GUI question, and this is its first concrete
/// instance: a face fills the pixel an edge only borders, so an edge
/// is unreachable without a rule that lets it win near its own
/// boundary. The rule is *proximity in the picture*, because that is
/// the thing the user is aiming with, and the constant lives here —
/// one place, named — so a later instance of the same question can
/// cite it rather than inventing a second radius.
///
/// Six pixels is a cursor's-width aim: wide enough to hit a
/// hairline-thin edge on a dense model without a steady hand, narrow
/// enough that clicking the middle of a face still selects the face.
///
/// **It is a PHYSICAL-pixel radius, and that is a known cost rather
/// than a benefit.** The viewport hands this crate physical pixels
/// (`crate::input`'s screen convention), so on a hi-dpi screen six
/// pixels is a physically smaller ring around the edge and the aim is
/// strictly harder — the same hand movement covers more of them. What
/// keeps it acceptable is that a hi-dpi cursor is drawn at the same
/// physical size and lands with the same physical precision; what
/// would fix it is scaling by the pane's points-per-pixel, which is a
/// number this layer is not handed today. Recorded, not solved.
pub const EDGE_PICK_RADIUS_PX: f64 = 6.0;

/// **How close a cursor must come to an end of the edge it won for the
/// vertex there to beat the edge**, in physical pixels — the edge
/// radius's rule one step further: a vertex is a point an edge only
/// ends at, so it is reached near its edge's end, and only where the
/// edge already won ([`PickKinds::WithVertices`]).
pub const VERTEX_PICK_RADIUS_PX: f64 = EDGE_PICK_RADIUS_PX;

/// **How close a cursor must come to a vertex the open seat asks for**
/// ([`Aim::vertices`]), in physical pixels: wider than the edge radius,
/// because such a vertex is drawn and is what the pick is for, and
/// reached with no body behind the cursor. Narrowed on a short edge
/// ([`PickIndex::hovered_for`]), whose middle stays pickable.
pub const SEAT_VERTEX_PICK_RADIUS_PX: f64 = 16.0;

/// **What a cursor may answer**: the kinds the open tool admits, and
/// the vertices its empty seat asks for, each picked from further off
/// ([`SEAT_VERTEX_PICK_RADIUS_PX`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct Aim<'a> {
    kinds: PickKinds,
    vertices: &'a [VertexSelection],
}

impl<'a> Aim<'a> {
    /// The kinds `kinds` admits, `vertices` asked for: none of them where
    /// `kinds` admits no vertex.
    #[must_use]
    pub fn asking(kinds: PickKinds, vertices: &'a [VertexSelection]) -> Self {
        let vertices = if kinds.admits(PickedKind::Vertex) {
            vertices
        } else {
            &[]
        };
        Self { kinds, vertices }
    }
}

impl From<PickKinds> for Aim<'_> {
    fn from(kinds: PickKinds) -> Self {
        Self::asking(kinds, &[])
    }
}

/// The GPU id-buffer's alphabet: a bijection between the u32 an
/// offscreen pass can write into a pixel and the [`PatchId`] it names.
///
/// **A pure function pair, and the reason it is a value.** The GPU
/// half of picking cannot be tested without a GPU; this half can, and
/// it is the half where a wrong answer is silent — an id that inverts
/// to the wrong patch selects the wrong face with no error anywhere.
/// So the mapping is lifted out of the render code entirely and tested
/// for round-trip and collision-freedom in ordinary headless CI, and
/// what is left on the GPU is a pass that writes a number this table
/// gave it.
///
/// [`IdMap::NOTHING`] is reserved: an id buffer is cleared to it, so
/// "the cursor is over no geometry" is a value the pass produces
/// rather than a case the readback has to distinguish some other way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdMap {
    /// Entry `i` is the patch of id `i + 1` — see [`IdMap::NOTHING`].
    entries: Vec<PatchId>,
    /// The inverse. Built once, because the forward direction is what
    /// the draw call needs per patch and a linear scan there is
    /// quadratic in the patch count.
    reverse: BTreeMap<PatchId, u32>,
}

impl IdMap {
    /// The id of "no geometry here". The id buffer's clear value.
    pub const NOTHING: u32 = 0;

    /// Assign ids to `keys`, in the order given.
    ///
    /// Duplicate keys are refused rather than deduplicated: two ids
    /// for one patch would make the round trip lossy in the direction
    /// nobody checks, and a caller that produced one has a pairing bug
    /// worth hearing about.
    ///
    /// # Errors
    ///
    /// [`IdMapError::Duplicate`] for a repeated key, and
    /// [`IdMapError::TooManyPatches`] when the count would exhaust the
    /// `u32` an id buffer pixel holds.
    pub fn build(keys: impl IntoIterator<Item = PatchId>) -> Result<Self, IdMapError> {
        let entries: Vec<PatchId> = keys.into_iter().collect();
        if u32::try_from(entries.len()).is_err() || entries.len() >= u32::MAX as usize {
            return Err(IdMapError::TooManyPatches {
                patches: entries.len(),
            });
        }
        let mut reverse = BTreeMap::new();
        for (index, key) in entries.iter().enumerate() {
            // `index + 1` cannot overflow: the length check above bounds
            // it below `u32::MAX`.
            let id = index as u32 + 1;
            if reverse.insert(*key, id).is_some() {
                return Err(IdMapError::Duplicate { key: *key });
            }
        }
        Ok(Self { entries, reverse })
    }

    /// The id naming `key`, or `None` when this map does not hold it.
    pub fn id_of(&self, key: PatchId) -> Option<u32> {
        self.reverse.get(&key).copied()
    }

    /// The patch `id` names, or `None` for [`IdMap::NOTHING`] and for
    /// any id this map did not assign.
    pub fn key_of(&self, id: u32) -> Option<PatchId> {
        let index = usize::try_from(id.checked_sub(1)?).ok()?;
        self.entries.get(index).copied()
    }

    /// How many patches carry an id.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing is addressable.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every assigned id, ascending — the ids a round-trip check walks.
    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        (1..=self.entries.len()).map(|i| i as u32)
    }
}

/// An id assignment that is not a bijection (closed enum, D4 ¶3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdMapError {
    /// One patch was offered twice.
    Duplicate {
        /// The repeated patch.
        key: PatchId,
    },
    /// More patches than a `u32` id buffer can address.
    TooManyPatches {
        /// How many were offered.
        patches: usize,
    },
}

/// Why a pick index could not be built as a whole (closed enum, D4
/// ¶3): a fault of the index itself, never an editing state. A drawn
/// copy that cannot be drawn is not here — the index holds it as an
/// [`UndrawnBody`] and draws the rest.
#[derive(Clone, Debug, PartialEq)]
pub enum PickIndexError {
    /// The patch ids did not form a bijection.
    Ids(IdMapError),
    /// The picture was given up before it was built: the run it is of has
    /// got further, and a later one is asked for
    /// ([`PickIndex::build_in_steps`]). No window hears it, which has asked
    /// for that one.
    GivenUp,
    /// Two parts claimed one (node, body). Each drawn body owns one
    /// window of each entity kind, and a second part for the same
    /// address would leave one of them answering for the other's
    /// entities — a plausible, confidently wrong name rather than a
    /// failure. `NodePick::build_all` enumerates a node's bodies once
    /// so this is unreachable; it is a refusal rather than an
    /// assumption because of what it would cost to be wrong.
    DrawnTwice {
        /// The node drawn twice.
        node: RecipeNodeId,
        /// The output body drawn twice.
        body: u32,
    },
    /// A part's name doors refused the evaluation this index is being
    /// built against — the pairing refusal, forwarded.
    ///
    /// Unreachable ON THIS PATH, and the condition is worth stating
    /// rather than the conclusion: every part here is built from the
    /// evaluation it is then read against, and the memo the build goes
    /// through refuses a prior of another document (the row is
    /// `editor_core`'s `edit_pair_apply_names::the_memo_refuses_a_prior_of_another_document`),
    /// so no part of another document can reach this loop. It is a
    /// refusal rather than an assumption for
    /// [`PickIndexError::DrawnTwice`]'s reason, and because a future
    /// caller that assembled parts elsewhere would otherwise get the
    /// wrong document's names in window order.
    Names(NameLookupError),
}

impl Say for IdMapError {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Duplicate { key } => say!(
                f,
                format_args!("patch {} of ", key.patch),
                Said(&DrawnBody::new(key.node, key.body), by),
                " was offered twice; an id assignment is a bijection"
            ),
            Self::TooManyPatches { patches } => write!(
                f,
                "{patches} patches is more than a 32-bit id buffer can address"
            ),
        }
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for IdMapError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

impl core::error::Error for IdMapError {}

impl Say for PickIndexError {
    /// The arms that carry somebody else's refusal forward to its own
    /// `Display`: the layer that raised a failure names it, and this
    /// one does not restate it. The layout arm is this layer's own
    /// finding and says so itself.
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Ids(error) => error.say(f, by),
            Self::GivenUp => f.write_str("a later picture is being built"),
            Self::DrawnTwice { node, body } => say!(
                f,
                Said(&DrawnBody::new(*node, *body), by),
                " is drawn by two parts; one drawn body is one part"
            ),
            Self::Names(error) => error.say(f, by),
        }
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for PickIndexError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

impl core::error::Error for PickIndexError {}

/// **A drawn body the index holds without a picture**, and why: the
/// node building it and its own build's refusal, unaltered.
///
/// One body's refusal takes away that body's picture and picks and no
/// other's, so it is data on the index rather than a refusal of it
/// ([`PickIndex::undrawn`]).
#[derive(Clone, Debug, PartialEq)]
pub struct UndrawnBody {
    node: RecipeNodeId,
    error: NodePickError,
}

impl UndrawnBody {
    /// The node whose body is not drawn.
    #[must_use]
    pub fn node(&self) -> RecipeNodeId {
        self.node
    }

    /// Why: no value, no body, or a tessellation or indexing refusal.
    #[must_use]
    pub fn error(&self) -> &NodePickError {
        &self.error
    }
}

impl Say for UndrawnBody {
    /// The node is this layer's contribution; why is the payload's to
    /// say.
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        say!(
            f,
            by.node_as(self.node, "node"),
            " is not drawn: ",
            Said(&self.error, by.about(self.node))
        )
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for UndrawnBody {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

/// One kind of drawn entity, for [`PartWindows`]: where a part's names
/// of that kind come from, and how one of them is addressed.
///
/// **This parameterises the WINDOW, not the ADDRESS.** The two shipped
/// kinds address themselves differently on purpose. A patch's id is
/// GLOBAL — assigned `1, 2, 3, …` across every part, so
/// [`PickIndex::name_of`] is a flat lookup with no window to check and
/// none needed. An edge's address is the `(node, body, boundary)`
/// triple [`EdgeId`], whose position counts from the start of ITS OWN
/// body, so [`PickIndex::edge_name_of`] must check the window: without
/// it a boundary past the end of one body reads the NEXT body's name,
/// a plausible and confidently wrong answer (#1098). [`Self::address`]
/// is handed both coordinates and takes the one its kind speaks, which
/// is where that difference is stated once instead of being spread
/// across two parallel implementations.
trait DrawnKind {
    /// How one drawn entity of this kind is addressed.
    type Id: Copy + PartialEq + core::fmt::Debug;

    /// One part's names of this kind, in position order.
    ///
    /// **The window's length is the length of THIS list**, for both
    /// kinds — the window indexes into the names, so the names are
    /// what say how long it is. Pairing the kind with its own name
    /// source here is also what stops a caller handing patch names to
    /// the edge window.
    ///
    /// # Errors
    ///
    /// [`NameLookupError`] when the part is not of `eval`'s document, or
    /// its node has no table there — the door's own refusal of the
    /// call, verbatim. A slot holds a name or the lookup's one refusal,
    /// [`UnnamedEntity`].
    fn names_of(
        part: &NodePick,
        eval: &Evaluation<f64>,
    ) -> Result<Vec<Result<StableName, UnnamedEntity>>, NameLookupError>;

    /// The address of the entity at `position` in the part drawing
    /// `(node, body)`, which is at `flat` in the whole index.
    fn address(node: RecipeNodeId, body: u32, position: usize, flat: usize) -> Self::Id;
}

/// **The share of a drawn body's box diagonal a vertex mark's arm
/// spans** — large enough to see on the body, small enough to sit on
/// the vertex rather than across its faces.
const VERTEX_MARK_ARM: f64 = 0.02;

/// A drawn vertex of [`Vertices`].
#[derive(Clone, Copy, Debug)]
struct DrawnVertex {
    /// Its tessellated position, in its part's own coordinates.
    at: Point3<f64>,
    /// The arm its mark is drawn at.
    arm: f64,
    /// Whether it only divides one curve
    /// ([`NodePick::boundary_ends_dividing`]).
    divides: bool,
}

/// **The drawn vertices**: each named end of a drawn edge, by the drawn
/// body and name; and, by the drawn body, the naming layer's refusal for
/// each vertex its table could not name, in boundary order.
#[derive(Debug, Default)]
struct Vertices {
    marks: BTreeMap<(RecipeNodeId, u32, StableName), DrawnVertex>,
    unnamed: BTreeMap<(RecipeNodeId, u32), Vec<UnnamedEntity>>,
}

impl Vertices {
    /// One end of a drawn edge of `(node, body)`: its mark where it is
    /// named, its refusal kept once a vertex where not.
    fn push(
        &mut self,
        node: RecipeNodeId,
        body: u32,
        name: Result<StableName, UnnamedEntity>,
        drawn: Option<DrawnVertex>,
    ) {
        match (name, drawn) {
            (Ok(name), Some(drawn)) => {
                self.marks.insert((node, body, name), drawn);
            }
            (Ok(_), None) => {}
            (Err(refusal), _) => {
                let refused = self.unnamed.entry((node, body)).or_default();
                if !refused.contains(&refusal) {
                    refused.push(refusal);
                }
            }
        }
    }
}

/// **One part's drawn vertices, into `out`** ([`Vertices`]). A vertex
/// the table does not name is counted, not drawn — the pick door says
/// so loudly for the one under the cursor ([`VertexNameFault::Unnamed`])
/// and [`PickIndex::vertex_names_refused`] for the body — and the door's
/// refusal of the call is the index's.
fn drawn_vertices(
    part: &NodePick,
    eval: &Evaluation<f64>,
    out: &mut Vertices,
) -> Result<(), PickIndexError> {
    let mesh = part.mesh();
    let Some(diagonal) = bvh::Aabb::from_points(mesh.positions.iter().copied()).map(|aabb| {
        (Point3::new(aabb.max_x, aabb.max_y, aabb.max_z)
            - Point3::new(aabb.min_x, aabb.min_y, aabb.min_z))
        .norm()
    }) else {
        return Ok(());
    };
    let arm = diagonal * VERTEX_MARK_ARM;
    let dividing = part
        .boundary_ends_dividing(eval)
        .map_err(PickIndexError::Names)?;
    for (position, (boundary, divides)) in mesh.boundaries.iter().zip(dividing).enumerate() {
        let Some(names) = part
            .boundary_end_names(eval, position)
            .map_err(PickIndexError::Names)?
        else {
            continue;
        };
        let ends = [boundary.points.first(), boundary.points.last()];
        for ((name, end), divides) in names.into_iter().zip(ends).zip(divides) {
            let drawn = end
                .and_then(|&i| mesh.positions.get(i as usize))
                .map(|&at| DrawnVertex { at, arm, divides });
            out.push(part.node(), part.body(), name, drawn);
        }
    }
    Ok(())
}

/// The drawn face patches — addressed by the GLOBAL id an id buffer
/// holds.
#[derive(Debug)]
struct Patches;

impl DrawnKind for Patches {
    type Id = u32;

    fn names_of(
        part: &NodePick,
        eval: &Evaluation<f64>,
    ) -> Result<Vec<Result<StableName, UnnamedEntity>>, NameLookupError> {
        // standing-read: admitted — a `PickIndexError::Names` refuses the whole index, and
        // `frame::index_badge` says it Actionable in its own words: louder than the graph, never
        // quieter
        part.patch_names(eval)
    }

    fn address(_node: RecipeNodeId, _body: u32, _position: usize, flat: usize) -> u32 {
        // The ids are `1..=n` in flat order — the assignment
        // [`IdMap::build`] makes, taken here so the id map and the
        // windows cannot disagree about which id is which patch.
        // The cast cannot lose an id that anyone sees: `IdMap::build`
        // refuses a count a `u32` cannot address, and it runs on these
        // same windows before the index is returned.
        flat as u32 + 1
    }
}

/// The drawn edge polylines — addressed by the per-body triple.
#[derive(Debug)]
struct Edges;

impl DrawnKind for Edges {
    type Id = EdgeId;

    fn names_of(
        part: &NodePick,
        eval: &Evaluation<f64>,
    ) -> Result<Vec<Result<StableName, UnnamedEntity>>, NameLookupError> {
        // standing-read: admitted — a `PickIndexError::Names` refuses the whole index, and
        // `frame::index_badge` says it Actionable in its own words: louder than the graph, never
        // quieter
        part.boundary_names(eval)
    }

    fn address(node: RecipeNodeId, body: u32, position: usize, _flat: usize) -> EdgeId {
        EdgeId {
            node,
            body,
            boundary: position,
        }
    }
}

/// One part's run of one entity kind, in the flat list.
#[derive(Clone, Copy, Debug)]
struct PartWindow {
    /// The node the part draws for.
    node: RecipeNodeId,
    /// Which output body of it.
    body: u32,
    /// Where the run starts in the flat list.
    start: usize,
    /// How long the run is.
    len: usize,
}

/// Why a per-part window answers no name at an address — the kind-free
/// half of [`EdgeNameFault`], which is this plus the address asked for.
#[derive(Clone, Debug, PartialEq)]
enum WindowFault {
    /// No part draws that (node, body).
    NotDrawn,
    /// The position is past the end of a window that IS drawn.
    OutOfRange {
        /// How many entities that window holds.
        drawn: usize,
    },
    /// The entity is drawn but its node's table has no name for it.
    Unnamed(UnnamedEntity),
}

/// **Where one part's window of drawn entities lives** — the parts in
/// order, each part's contiguous run of entity `K`, the flat names
/// parallel to it, and the `(node, body)` narrowing.
///
/// One structure, instantiated once per entity kind, because the
/// layout is the same idea each time and the failure it prevents is
/// the same failure: every door below is TOTAL, so a window that
/// reaches one entity too far does not fail, it answers the next
/// body's name (#1098). Two hand-parallel copies of that reasoning
/// are two chances to get it wrong and one place to notice.
///
/// **What this deliberately does not own.** The addresses stay
/// different (see [`DrawnKind`]). So does the marking — a face is
/// tinted by id and an edge is drawn as geometry, which is a renderer
/// difference and not a window one. So does [`IdMap`]: the id buffer's
/// bijection is the GPU's business, and this hands it its keys rather
/// than becoming it.
#[derive(Debug)]
struct PartWindows<K: DrawnKind> {
    /// The windows in part order — the order the parts are laid out
    /// in, so a reader of one can predict the other.
    windows: Vec<PartWindow>,
    /// Which window each drawn (node, body) has, as a position in
    /// [`Self::windows`]. One part per (node, body): `push` refuses a
    /// second rather than overwriting the first.
    by_target: BTreeMap<(RecipeNodeId, u32), usize>,
    /// Every drawn entity, part by part.
    entities: Vec<K::Id>,
    /// Every drawn entity's name, parallel to [`Self::entities`] —
    /// `Err` for the loud unnamed-entity bug report, which is one
    /// entity's problem and not the index's.
    names: Vec<Result<StableName, UnnamedEntity>>,
    /// The inverse of [`Self::names`], across every part. A name can
    /// be drawn under several (node, body) pairs, which is why the
    /// value is a list and why [`Self::of_target`] narrows it.
    by_name: BTreeMap<StableName, Vec<K::Id>>,
}

impl<K: DrawnKind> PartWindows<K> {
    /// An index over no parts at all.
    fn new() -> Self {
        Self {
            windows: Vec::new(),
            by_target: BTreeMap::new(),
            entities: Vec::new(),
            names: Vec::new(),
            by_name: BTreeMap::new(),
        }
    }

    /// Append one part's run, in part order.
    ///
    /// # Errors
    ///
    /// [`PickIndexError::DrawnTwice`] when a part for that
    /// (node, body) is already here; [`PickIndexError::Names`] when
    /// the part is not of `eval`'s document.
    fn push(&mut self, part: &NodePick, eval: &Evaluation<f64>) -> Result<(), PickIndexError> {
        let names = K::names_of(part, eval).map_err(PickIndexError::Names)?;
        self.push_names(part.node(), part.body(), names)
    }

    /// [`Self::push`] over a name list directly — the seam a row can
    /// hand a run of any length, including none.
    fn push_names(
        &mut self,
        node: RecipeNodeId,
        body: u32,
        names: Vec<Result<StableName, UnnamedEntity>>,
    ) -> Result<(), PickIndexError> {
        if self.by_target.contains_key(&(node, body)) {
            // Two parts drawing one (node, body) would leave the
            // second silently answering for the first's entities.
            // `NodePick::build_all` enumerates each node's bodies
            // once, so this cannot happen — said as a refusal rather
            // than as an assumption, because the cost of it being
            // wrong is a confidently wrong name.
            return Err(PickIndexError::DrawnTwice { node, body });
        }
        let start = self.entities.len();
        for (position, name) in names.into_iter().enumerate() {
            let flat = start + position;
            let id = K::address(node, body, position, flat);
            if let Ok(name) = &name {
                self.by_name.entry(name.clone()).or_default().push(id);
            }
            self.entities.push(id);
            self.names.push(name);
        }
        self.by_target.insert((node, body), self.windows.len());
        self.windows.push(PartWindow {
            node,
            body,
            start,
            len: self.entities.len() - start,
        });
        Ok(())
    }

    /// The window one (node, body) draws, or `None` when none does.
    fn window(&self, node: RecipeNodeId, body: u32) -> Option<&PartWindow> {
        self.windows.get(*self.by_target.get(&(node, body))?)
    }

    /// Every entity one (node, body) draws, in position order.
    fn in_target(&self, node: RecipeNodeId, body: u32) -> &[K::Id] {
        self.laid_out(node, body).0
    }

    /// Every entity one (node, body) draws beside its name slot, in
    /// position order — [`Self::in_target`] and the names in one read,
    /// so nothing addresses into the window.
    fn named_in(
        &self,
        node: RecipeNodeId,
        body: u32,
    ) -> impl Iterator<Item = (K::Id, &Result<StableName, UnnamedEntity>)> {
        let (entities, names) = self.laid_out(node, body);
        // One range cut from both lists, so the two are the same length
        // and the zip drops nothing.
        entities.iter().copied().zip(names)
    }

    /// **One (node, body)'s window, cut from the entities and the
    /// names**: both empty for a body no part draws.
    ///
    /// A window that runs past either list is not an answer this
    /// structure can give. [`Self::push_names`] appends the entities,
    /// the names and the window in one pass, so every window is a range
    /// of both. It panics rather than answering an empty run, because
    /// an empty run here reads downstream as "this body draws no
    /// edges" — the confidently wrong answer the window exists to
    /// prevent — and there is no refusal arm to carry it: no caller
    /// supplied the address.
    fn laid_out(
        &self,
        node: RecipeNodeId,
        body: u32,
    ) -> (&[K::Id], &[Result<StableName, UnnamedEntity>]) {
        let Some(window) = self.window(node, body) else {
            return (&[], &[]);
        };
        let range = window.start..window.start + window.len;
        match (
            self.entities.get(range.clone()),
            self.names.get(range.clone()),
        ) {
            (Some(entities), Some(names)) => (entities, names),
            // An internal invariant's panic, not a sentence the chrome
            // says, so it spells the address raw rather than as a drawn
            // body (`DrawnBody`).
            _ => unreachable!(
                "the window of body {body} of node {} is {range:?}, past the {} entities or the \
                 {} names laid out with it",
                node,
                self.entities.len(),
                self.names.len()
            ),
        }
    }

    /// Every entity one NODE draws, across all its output bodies.
    ///
    /// A node's windows are consecutive — the parts are laid out in
    /// placement-then-payload order — but this collects rather than
    /// slicing, because "consecutive across bodies" is a property of
    /// the build walk rather than a documented postcondition of the
    /// layout, and a highlight is not worth resting on it.
    fn of_node(&self, node: RecipeNodeId) -> Vec<K::Id> {
        self.by_target
            .iter()
            .filter(|((drawn, _), _)| *drawn == node)
            .flat_map(|(&(node, body), _)| self.in_target(node, body))
            .copied()
            .collect()
    }

    /// The name at a FLAT position — the door a GLOBAL address reads
    /// through, which is why it takes no window.
    fn name_at(&self, flat: usize) -> Option<&Result<StableName, UnnamedEntity>> {
        self.names.get(flat)
    }

    /// The name at a position WITHIN one part's window, or the typed
    /// reason there is none — the door a PER-BODY address reads
    /// through, and the window check is the whole point of it.
    fn name_in(
        &self,
        node: RecipeNodeId,
        body: u32,
        position: usize,
    ) -> Result<&StableName, WindowFault> {
        let window = self.window(node, body).ok_or(WindowFault::NotDrawn)?;
        if position >= window.len {
            return Err(WindowFault::OutOfRange { drawn: window.len });
        }
        match self.names.get(window.start + position) {
            Some(Ok(name)) => Ok(name),
            Some(Err(error)) => Err(WindowFault::Unnamed(*error)),
            // Unreachable: the window is a range of `names`, and the
            // two are filled in one pass. Reported as the address
            // fault it would be rather than degraded to a miss.
            None => Err(WindowFault::OutOfRange { drawn: window.len }),
        }
    }

    /// Replace the name at a position within a drawn window with the
    /// naming layer's refusal, taking the entity out of the name
    /// inverse with it.
    #[cfg(test)]
    #[allow(clippy::expect_used)] // A fixture's failure mechanism (workspace lint note).
    fn unname(&mut self, node: RecipeNodeId, body: u32, position: usize, error: UnnamedEntity) {
        let window = *self.window(node, body).expect("a drawn (node, body)");
        assert!(position < window.len, "a position inside the window");
        let flat = window.start + position;
        let id = self.entities[flat];
        if let Ok(name) = &self.names[flat]
            && let Some(ids) = self.by_name.get_mut(name)
        {
            ids.retain(|drawn| *drawn != id);
        }
        self.names[flat] = Err(error);
    }

    /// **A layout that disagrees with its part, planted**: the first
    /// window is one entity short.
    #[cfg(test)]
    fn cut_short(&mut self) {
        for window in self.windows.iter_mut().take(1) {
            window.len -= 1;
        }
    }

    /// Every entity a name is drawn as, across every part.
    fn of_name(&self, name: &StableName) -> &[K::Id] {
        self.by_name.get(name).map_or(&[], Vec::as_slice)
    }

    /// The entities a name denotes ON ONE (node, body) — the
    /// narrowing a selection means.
    ///
    /// **At most one**, by the name table's bidirectionality (N4) —
    /// but answered as a list rather than an `Option` so a caller
    /// reads the narrowing rather than trusting it, and so a
    /// naming-emission bug that broke the bijection shows as a wider
    /// answer instead of a silently chosen one.
    fn of_target(&self, node: RecipeNodeId, body: u32, name: &StableName) -> Vec<K::Id> {
        let scope = self.in_target(node, body);
        self.of_name(name)
            .iter()
            .copied()
            .filter(|id| scope.contains(id))
            .collect()
    }
}

impl PartWindows<Patches> {
    /// The `PatchId` of every drawn patch, in id order — [`IdMap`]'s
    /// input, derived from the windows themselves so the id map cannot
    /// disagree with them about which patch is where.
    fn patch_keys(&self) -> Vec<PatchId> {
        self.windows
            .iter()
            .flat_map(|window| {
                (0..window.len).map(|patch| PatchId {
                    node: window.node,
                    body: window.body,
                    patch,
                })
            })
            .collect()
    }
}

/// **The drawn edges that are one circle**: each closed rim of two or
/// more arcs among a drawn body's edges, by (node, body), as the names
/// of its arcs in rim order.
///
/// A rim is `NodePick::boundary_rims`' answer, `topo::query::rim_of`
/// spoken in names: the closed chain of circle arcs between one pair of
/// surfaces. The picture draws such a chain as one circle, and a body
/// whose circle a boolean or a split cut into arcs holds it as several
/// edges, so without this table one click on the circle means part of
/// it.
///
/// An edge on no rim of two or more is absent, and stands for itself.
/// An edge whose rim the door could not answer holds its
/// [`RimNameFault`], which [`PickIndex::whole_edge`] answers in place of
/// a guess: a half pick taken silently is the defect this table exists
/// to remove.
///
/// **What it costs, measured** (debug, PR 6129's review): the corpus's
/// index builds moved within noise, and a memo-hit rebuild of a
/// rim-dense full revolve went from 3.1 ms to 6.2 ms, because the walk
/// runs on every build and is not memoised with the `NodePick`.
#[derive(Debug, Default)]
struct Rims {
    rims: Vec<Vec<StableName>>,
    of: BTreeMap<(RecipeNodeId, u32), BTreeMap<StableName, Result<usize, RimNameFault>>>,
}

impl Rims {
    /// One drawn part's rims, read beside its window's names: the two
    /// doors walk the same boundary polylines in the same order.
    fn push(
        &mut self,
        part: &NodePick,
        eval: &Evaluation<f64>,
        names: &[Result<StableName, UnnamedEntity>],
    ) -> Result<(), PickIndexError> {
        let rims = part.boundary_rims(eval).map_err(PickIndexError::Names)?;
        let mut found: BTreeMap<StableName, Result<usize, RimNameFault>> = BTreeMap::new();
        // An internal invariant's panic, its address raw (`DrawnBody`
        // is the chrome's sentence for a body, not a panic's).
        assert_eq!(
            names.len(),
            rims.len(),
            "body {} of {:?}: `boundary_names` answered {} polylines and `boundary_rims` {}; \
             both walk the same boundaries",
            part.body(),
            part.node(),
            names.len(),
            rims.len()
        );
        for (name, rim) in names.iter().zip(rims) {
            // An unnamed edge is the window's loud arm already
            // (`PickIndex::edge_names_in`), and no pick can name it.
            let Ok(name) = name else {
                continue;
            };
            match rim {
                Ok(None) => {}
                Ok(Some(_)) if found.contains_key(name) => {}
                Ok(Some(arcs)) => {
                    for arc in &arcs {
                        found.insert(arc.clone(), Ok(self.rims.len()));
                    }
                    self.rims.push(arcs);
                }
                Err(fault) => {
                    found.insert(name.clone(), Err(fault));
                }
            }
        }
        if !found.is_empty() {
            self.of.insert((part.node(), part.body()), found);
        }
        Ok(())
    }

    fn rim_holding(&self, edge: &EdgeSelection) -> Option<Result<&[StableName], RimNameFault>> {
        let held = self.of.get(&(edge.node, edge.body))?.get(&edge.name)?;
        Some(match held {
            // Every id in `of` was minted by `push` as the index of the
            // rim it pushed next, so one past the end is a broken table,
            // and an empty whole would fix a blend target holding nothing.
            Ok(rim) => Ok(self.rims.get(*rim).map_or_else(
                || {
                    // An internal invariant's panic, its address raw.
                    unreachable!(
                        "rim id {rim} of {:?} body {} is past the {} rims recorded",
                        edge.node,
                        edge.body,
                        self.rims.len()
                    )
                },
                Vec::as_slice,
            )),
            Err(fault) => Err(*fault),
        })
    }
}

/// **One outline the picture draws**: its node, whether it is a datum's
/// square, and its loops in world coordinates, where the display view
/// draws them.
type DrawnOutline<'a> = (RecipeNodeId, bool, Cow<'a, [Vec<Point3<f64>>]>);

/// **A committed profile's drawn outline**: the loops
/// [`crate::sketch::committed`] draws for one profile node, each as
/// [`crate::sketch::PreviewLoop::drawn_on`] places it, at the picture's
/// δ — the polylines the viewport's profile lane is drawn from, so a
/// pick is measured against the line on screen.
///
/// A profile is 2-D and has no tessellated face, so nothing else in
/// the index holds it; it is picked by screen distance to these lines
/// ([`PickIndex::near`]).
#[derive(Debug)]
struct Outline {
    node: RecipeNodeId,
    /// A profile's loops, in its space; empty for a datum.
    loops: Vec<Vec<Point3<f64>>>,
    /// A datum's drawing ([`PickedKind::Datum`]), which is sized on
    /// screen where it is measured ([`crate::sketch::ShownDatum`]);
    /// `None` for a profile's outline.
    datum: Option<crate::sketch::CommittedOutline>,
    /// The picture it is drawn in
    /// ([`crate::sketch::CommittedOutline::frame`]).
    frame: crate::display::FrameKey,
    /// The copy carrying it there
    /// ([`crate::sketch::CommittedOutline::copy`]).
    copy: Option<RecipeNodeId>,
    /// Where a failed profile's failing place is, in its space
    /// ([`crate::sketch::StandIn::site_on`]); `None` for an outline
    /// that stands in for nothing, or whose refusal lights nothing.
    site: Option<Point3<f64>>,
}

impl Outline {
    fn of(profile: crate::sketch::CommittedOutline) -> Self {
        use crate::sketch::OutlineDrawing;
        let drawn = |profile: &crate::sketch::CommittedOutline| {
            (profile.loops.iter())
                .map(|lp| lp.drawn_on(&profile.plane))
                .collect()
        };
        let (loops, site) = match &profile.kind {
            OutlineDrawing::Whole(_) => (drawn(&profile), None),
            // A stand-in is picked where it is drawn, and its failure's
            // callout stands on the place its refusal names.
            // A lit point is picked as a segment of no length, which
            // measures as the point.
            OutlineDrawing::StandIn(mark) | OutlineDrawing::Unfinished(mark) => {
                let mut loops: Vec<Vec<Point3<f64>>> = drawn(&profile);
                loops.extend(mark.points().map(|[x, y]| {
                    let at = profile.plane.to_world(pncad::geom_core::Point2::new(x, y));
                    vec![at, at]
                }));
                let failed = matches!(profile.kind, OutlineDrawing::StandIn(_));
                (loops, mark.site_on(&profile.plane).filter(|_| failed))
            }
            // A datum's loops are sized where it is measured, so none
            // are kept in metres here.
            OutlineDrawing::Datum => (Vec::new(), None),
        };
        let datum = matches!(profile.kind, OutlineDrawing::Datum);
        Self {
            node: profile.node,
            loops,
            frame: profile.frame,
            copy: profile.copy,
            site,
            datum: datum.then_some(profile),
        }
    }
}

/// **Which lines a cursor walk offers** ([`PickIndex::near`]): the
/// edges of the bodies the front set names, the committed profiles'
/// outlines, or both.
#[derive(Clone, Copy)]
struct Lines<'a> {
    front: &'a [PickHit],
    edges: bool,
    outlines: bool,
    /// Whether datums' squares are in the contest.
    datums: bool,
}

/// A chord point and its pixel, or `None` where it has no pixel.
type Projected = Option<(Point3<f64>, [f64; 2])>;

/// **One line a walk offers**, by its place: a body's in the walk's
/// body list, an outline's in the index's. The declaration order is the
/// tie-break's: at one distance a body edge sorts before an outline.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Line {
    Edge(usize),
    Outline(usize),
}

/// The line a cursor walk answers with.
enum Near {
    Edge(EdgePick),
    Outline(OutlinePick),
    Datum(RecipeNodeId),
}

/// **What a picture IS**: the landed generation an index describes,
/// the δ its copies were tessellated at, and the bodies the author's
/// toggles show beyond the default ([`Shown`]): a show draws a body the
/// default leaves out, which the index must hold to draw and pick it.
///
/// **One value because it is one question.** *Is this the same
/// picture?* is asked at every step of an index's life — by the cache
/// deciding whether to rebuild ([`crate::pickcache::PickCache::sync`]),
/// by the seam deciding whether a waiting request supersedes the answer
/// in hand, by the pane deciding whether the index it holds minted the
/// ids on screen ([`PickIndex::current_for`]) — and each part alone
/// answers a different question. A δ typed while the document stands
/// rebuilds the index at the SAME generation over a different
/// tessellation, so a generation-only comparison reads as co-identity
/// while checking something else; and a δ is a tessellation OF a
/// generation, so a δ-only comparison has no subject at all.
///
/// **The parts are compared together because there is no way to
/// compare them apart.** [`PictureKey::of`] is the only door and takes
/// all three, `PartialEq` is over them, and every site that asks the
/// question holds one of these rather than three fields — so the
/// comparison a site means is the comparison it can write. Reading a
/// part ([`PictureKey::generation`], [`PictureKey::delta`],
/// [`PictureKey::shown`]) is for USING it: tessellating at the δ,
/// naming the run, drawing the shows. No read answers *the same
/// picture?*, and the two sites in this crate that
/// legitimately key on less than a picture do not go through this type
/// at all.
///
/// **Two neighbours are NOT this key**, and both are worth naming here
/// because a reader meeting them will see this shape:
///
/// - [`crate::evalseam::FitRequest`] carries `(generation, requested)`
///   and is spelled identically. A fit's δ is the δ somebody ASKED for
///   — the question the budget is being paid to answer — not the δ a
///   picture was built at, so the two values mean different things and
///   an answer for one is no answer for the other.
/// - [`crate::idpass::IdSubject`] carries the scene revision and the
///   index's generation, with no δ. That is not half of this key; it
///   is a different key over a different pair, and its own doc holds
///   the argument for both of its halves.
///
/// `PartialEq` and not `Eq`: [`DisplayTolerance`] is a float, so the
/// key inherits its equivalence and nothing here strengthens it. `Clone`
/// and not `Copy`: the shows are a set, shared rather than copied.
///
/// A run shown as it goes is a picture for each state of it
/// ([`Self::in_part`]), and one state is several while its bodies are
/// tessellated ([`Self::on_the_way`]).
#[derive(Clone, Debug, PartialEq)]
pub struct PictureKey {
    generation: Generation,
    delta: DisplayTolerance,
    shown: Shown,
    /// Which landing of the generation it is of
    /// ([`crate::session::LandedRun::part`]).
    part: u32,
    /// Which index handed out on the way to this picture's own it is;
    /// `None` for its own.
    step: Option<u32>,
}

impl PictureKey {
    /// The picture a run at `generation`, tessellated at `delta`, drawing
    /// `shown` beside the default, is.
    #[must_use]
    pub fn of(generation: Generation, delta: DisplayTolerance, shown: Shown) -> Self {
        Self {
            generation,
            delta,
            shown,
            part: 0,
            step: None,
        }
    }

    /// This picture, of landing `part` of its generation.
    #[must_use]
    pub fn in_part(self, part: u32) -> Self {
        Self { part, ..self }
    }

    /// The `step`th picture on the way to this one: what of it is
    /// tessellated by then.
    #[must_use]
    pub fn on_the_way(self, step: u32) -> Self {
        Self {
            step: Some(step),
            ..self
        }
    }

    /// The picture this is on the way to, itself where it is on the way to
    /// none.
    #[must_use]
    pub fn wanted(&self) -> Self {
        Self {
            step: None,
            ..self.clone()
        }
    }

    /// Whether this is a picture of landing `part` of `generation`, and not
    /// one on the way to it.
    pub(crate) fn is_of(&self, generation: Generation, part: u32) -> bool {
        self.generation == generation && self.part == part && self.step.is_none()
    }

    /// Whether this is another picture of `other`'s run: of the same
    /// generation, tessellation and shows.
    #[must_use]
    pub fn same_run(&self, other: &Self) -> bool {
        self.wanted().in_part(0) == other.wanted().in_part(0)
    }

    /// Where this stands among the pictures of one document, a later one
    /// after an earlier.
    #[must_use]
    pub fn turn(&self) -> (Generation, u32, u32) {
        let step = self.step.unwrap_or(u32::MAX);
        (self.generation, self.part, step)
    }

    /// The shows part — what the picture draws beyond the default.
    #[must_use]
    pub fn shown(&self) -> &Shown {
        &self.shown
    }

    /// Whether this is the picture `later` is, of an earlier run: the same
    /// tessellation and shows.
    #[must_use]
    pub fn is_before(&self, later: &Self) -> bool {
        (self.generation, self.part) < (later.generation, later.part)
            && self.delta == later.delta
            && self.shown == later.shown
    }

    /// The run half — what the index was built from.
    #[must_use]
    pub fn generation(&self) -> Generation {
        self.generation
    }

    /// The tessellation half — what the copies were built at.
    #[must_use]
    pub fn delta(&self) -> DisplayTolerance {
        self.delta
    }
}

/// The newest result with a body that a run finished of each node, and the run it is of.
pub(crate) type Finished =
    std::sync::Arc<BTreeMap<RecipeNodeId, (Generation, std::sync::Arc<Evaluation<f64>>)>>;

/// **The last body drawn of each node of a document**, for a run that has
/// not got to the node yet: what stands in its place meanwhile
/// ([`PickIndex::held`]). Shared: the meshes are the picture's it is of.
#[derive(Clone, Debug, Default)]
pub struct LastDrawn {
    bodies: std::sync::Arc<BTreeMap<RecipeNodeId, (Generation, Vec<NodePick>)>>,
    /// **What a run before finished of a node and nothing has drawn yet**,
    /// each the newest there is: an index draws it in the place of an older
    /// body ([`Self::tessellated`]).
    finished: Finished,
    /// Whether the run it is handed with goes on: what a run that has
    /// stopped did not get to, nothing works out.
    goes_on: bool,
}

impl LastDrawn {
    /// What `index` draws: its own bodies, and the ones held.
    pub fn by(index: &PickIndex) -> Self {
        let mut last: BTreeMap<RecipeNodeId, (Generation, Vec<NodePick>)> = BTreeMap::new();
        let own = (index.parts.iter()).map(|part| (part, index.generation()));
        let held =
            (index.held.iter()).filter_map(|part| Some((part, *index.held_of.get(&part.node())?)));
        for (part, of) in own.chain(held) {
            let (_, bodies) = last.entry(part.node()).or_insert((of, Vec::new()));
            bodies.push(part.clone());
        }
        Self {
            bodies: std::sync::Arc::new(last),
            finished: Finished::default(),
            goes_on: false,
        }
    }

    /// This, and what runs before have `finished`.
    #[must_use]
    pub(crate) fn with_finished(self, finished: Finished) -> Self {
        Self { finished, ..self }
    }

    /// What runs before finished that may not be drawn yet.
    pub(crate) fn finished(&self) -> &Finished {
        &self.finished
    }

    /// The run that finished a body of `node`, where that is newer than the
    /// one drawn.
    fn older(&self, node: RecipeNodeId) -> Option<(Generation, &Evaluation<f64>)> {
        let (of, run) = self.finished.get(&node)?;
        (self.run_of(node).is_none_or(|drawn| drawn < *of)).then_some((*of, &**run))
    }

    /// The bodies of the picture `key` of `eval` that a run before finished
    /// and nobody has drawn: each node, the run and which of its bodies.
    fn older_in<'a>(
        &'a self,
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
        shown: &Shown,
    ) -> Vec<(RecipeNodeId, Generation, &'a Evaluation<f64>, Vec<u32>)> {
        if self.finished.is_empty() {
            return Vec::new();
        }
        let picture = crate::world::Picture::showing(doc, &self.standing(doc, eval), shown);
        (picture.nodes().into_iter())
            .filter(|&node| crate::world::is_owed(eval, node))
            .filter_map(|node| {
                let (of, run) = self.older(node)?;
                let wanted = picture.indices(doc, node);
                let bodies = (NodePick::bodies(run, node).into_iter())
                    .map(|(body, _)| body)
                    .filter(|body| wanted.as_ref().is_none_or(|wanted| wanted.contains(body)))
                    .collect();
                Some((node, of, run, bodies))
            })
            .collect()
    }

    /// Only what is drawn.
    fn drawn_alone(&self) -> Self {
        self.clone().with_finished(Finished::default())
    }

    /// **This with the `older` runs' bodies in it** ([`Self::older_in`]). One
    /// that does not tessellate leaves the one before it.
    fn tessellated(
        &self,
        older: &[(RecipeNodeId, Generation, &Evaluation<f64>, Vec<u32>)],
        delta: f64,
        tol: Tol,
        memo: &mut PickMemo,
    ) -> Self {
        let mut last = self.drawn_alone();
        for (node, of, run, bodies) in older {
            let built: Result<Vec<_>, _> = (bodies.iter())
                .map(|&body| NodePick::build_with(run, *node, body, delta, tol, memo))
                .collect();
            if let Ok(built) = built
                && !built.is_empty()
            {
                std::sync::Arc::make_mut(&mut last.bodies).insert(*node, (*of, built));
            }
        }
        last
    }

    /// This, for a run that goes on.
    #[must_use]
    pub fn while_it_goes_on(self) -> Self {
        Self {
            goes_on: true,
            ..self
        }
    }

    /// The standing of `eval`, a run of `doc`, with this drawn beside it.
    pub(crate) fn standing(
        &self,
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
    ) -> crate::world::RunStanding {
        if self.goes_on {
            crate::world::RunStanding::in_part(doc, eval, |node| self.pictures(node))
        } else {
            crate::world::RunStanding::of(eval)
        }
    }

    /// Whether there is some body of `node` to draw.
    pub(crate) fn pictures(&self, node: RecipeNodeId) -> bool {
        self.bodies.contains_key(&node) || self.finished.contains_key(&node)
    }

    /// These, and `newer`'s of each node that has one there.
    #[must_use]
    pub fn under(&self, newer: &Self) -> Self {
        let mut last = (*self.bodies).clone();
        for (&node, (of, bodies)) in newer.bodies.iter() {
            if last.get(&node).is_none_or(|(held, _)| held < of) {
                last.insert(node, (*of, bodies.clone()));
            }
        }
        Self {
            bodies: std::sync::Arc::new(last),
            finished: self.finished.clone(),
            goes_on: self.goes_on,
        }
    }

    /// The oldest run that a body here is of.
    pub fn oldest(&self) -> Option<Generation> {
        self.bodies.values().map(|(of, _)| *of).min()
    }

    /// The run that the bodies drawn of `node` are of.
    pub fn run_of(&self, node: RecipeNodeId) -> Option<Generation> {
        Some(self.bodies.get(&node)?.0)
    }

    /// The bodies drawn of `node`, none where it had none.
    pub fn of_node(&self, node: RecipeNodeId) -> &[NodePick] {
        (self.bodies.get(&node)).map_or(&[], |(_, bodies)| bodies.as_slice())
    }
}

/// The pick index for one evaluation generation.
///
/// Built from the document's picture ([`crate::world::Picture`]),
/// one [`NodePick`] per drawn body of each node that builds, in document
/// order then payload order — the order the ids and the drawn parts both
/// follow, so a reader of either can predict the other. A node whose
/// build refuses is held in
/// [`PickIndex::undrawn`] with its reason, and has no part, no ids and
/// no windows.
#[derive(Debug)]
pub struct PickIndex {
    key: PictureKey,
    parts: Vec<NodePick>,
    /// The bodies drawn in the place of nodes with no result yet, each the
    /// last its node finished ([`PickIndex::held`]).
    held: Vec<NodePick>,
    /// The run that each of them is of.
    held_of: BTreeMap<RecipeNodeId, Generation>,
    /// The drawn bodies with no part, in document order.
    undrawn: Vec<UndrawnBody>,
    ids: IdMap,
    /// The drawn face patches, part by part — the ids, their names,
    /// and the windows the narrowing reads.
    ///
    /// The primitive the highlight is built on. Without the windows
    /// the only question this index could answer was "which ids share
    /// a name", which is the wrong question whenever a name is drawn
    /// twice.
    patches: PartWindows<Patches>,
    /// The drawn edge polylines, part by part — the same layout over
    /// the same parts, in the same order, built in the same walk.
    edges: PartWindows<Edges>,
    /// The drawn edges that are one circle ([`Rims`]).
    rims: Rims,
    /// The drawn vertices — every end of a drawn edge — each named one
    /// at its tessellated position with the arm its mark is drawn at
    /// ([`PickIndex::vertex_legs_for`]), the rest counted
    /// ([`PickIndex::vertex_names_refused`]).
    vertices: Vertices,
    /// Each drawn node's space ([`Doc::node_space`]): the pick orders
    /// faces within one space only.
    spaces: BTreeMap<RecipeNodeId, VarId>,
    /// Per part, the corners of the box about each of its faces, in the
    /// mesh's own coordinates ([`PickIndex::drawn_boxes`]).
    face_boxes: std::sync::OnceLock<Vec<Vec<FaceBox>>>,
    /// The drawn bodies the product slot does not reach
    /// ([`crate::world::Picture::product`]), by node and body: drawn
    /// tinted as outside the product.
    outside: BTreeSet<(RecipeNodeId, u32)>,
    /// The drawn bodies that are stand-ins
    /// ([`crate::world::Picture::stands_in_for`]), by node and body,
    /// each with the readers with no value it stands in for.
    stand_ins: BTreeMap<(RecipeNodeId, u32), Vec<RecipeNodeId>>,
    /// Those of them that stand in for no node that refused: the run was
    /// stopped before it got to any of the readers.
    not_reached: BTreeSet<(RecipeNodeId, u32)>,
    /// The parts drawn for a reader that has no body yet, each with those
    /// readers ([`crate::world::Picture::awaited_by`]).
    awaited: BTreeMap<(RecipeNodeId, u32), Vec<RecipeNodeId>>,
    /// The standing of the run this index was built from, which its
    /// picture reads.
    run_standing: crate::world::RunStanding,
    /// The committed profiles' drawn outlines, in document order.
    outlines: Vec<Outline>,
}

impl PickIndex {
    /// Build the index for `generation` from the document's drawn
    /// bodies ([`crate::world::Picture`]), one drawn part per body
    /// each covers.
    ///
    /// **Per node, not all or nothing**: a node whose build refuses (no
    /// value, no body, a tessellation or indexing refusal) is held in
    /// [`PickIndex::undrawn`] with its reason, and every other body is
    /// drawn and picked. Nothing is swallowed — the reason is on the
    /// index for the chrome to say ([`crate::frame::index_badge`]).
    ///
    /// # Errors
    ///
    /// [`PickIndexError`], per arm: faults of the index itself only.
    pub fn build(
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
        key: PictureKey,
        tol: Tol,
    ) -> Result<Self, PickIndexError> {
        let delta = key.delta().get();
        let whole = Beside::whole();
        Self::assemble(doc, eval, key, &whole, |node, bodies| match bodies {
            // standing-read: admitted — held as an `UndrawnBody`; `frame::index_badge` says only a
            // copy `nodes::cause_row` names no row for, whose standing the graph draws unchanged
            None => NodePick::build_all(eval, node, delta, tol),
            Some(bodies) => NodePick::build_each(eval, node, &bodies, delta, tol),
        })
    }

    /// [`PickIndex::build`] over `memo`: a drawn node the evaluation
    /// reused keeps its previous picture's `NodePick`, and one that was
    /// recomputed is tessellated through the per-face
    /// patch memo — the same index, byte for byte, built from what did
    /// not change ([`PickMemo`]).
    ///
    /// The picture is closed on the memo whether or not it was built:
    /// what this picture did not use — an undrawn node's bodies, a node
    /// the document no longer holds — is evicted. The walk reaches every
    /// drawn node, so fixing one rebuilds that one and reuses the rest,
    /// and the memo stays one picture's size through any sequence of
    /// answers — the node map, the patch memo and the per-patch
    /// pick-table map alike.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::build`].
    pub fn build_with(
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
        key: PictureKey,
        tol: Tol,
        memo: &mut PickMemo,
    ) -> Result<Self, PickIndexError> {
        let index = Self::build_beside(doc, eval, key, tol, memo, &Beside::whole());
        memo.end_picture();
        index
    }

    /// [`PickIndex::build_with`] of a run as far as it has got, `beside` it
    /// what is drawn where it has nothing to draw yet. The picture is not
    /// closed on the memo.
    fn build_beside(
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
        key: PictureKey,
        tol: Tol,
        memo: &mut PickMemo,
        beside: &Beside<'_>,
    ) -> Result<Self, PickIndexError> {
        let delta = key.delta().get();
        Self::assemble(doc, eval, key, beside, |node, bodies| match bodies {
            // standing-read: admitted — the memoised build; the same route as the one above
            None => NodePick::build_all_with(eval, node, delta, tol, memo),
            Some(bodies) => NodePick::build_each_with(eval, node, &bodies, delta, tol, memo),
        })
    }

    /// **[`PickIndex::build_with`], handing out what there is on the way.**
    ///
    /// `last` is what is drawn of a node that `eval` has no result for yet.
    /// Before each body that takes long to tessellate, the picture without
    /// it is handed to `steps`, where that differs from the last one
    /// handed out: a body not tessellated yet is drawn as one whose node
    /// has no result yet, so what stood in its place stands there still,
    /// its inputs where it never had a picture. The bodies are taken from
    /// the least work to the most.
    ///
    /// What a run before finished and nobody has drawn comes after all of
    /// `eval`'s own: it is the older.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::build`]; [`PickIndexError::GivenUp`] where `steps`
    /// says, between two bodies, that the picture is not wanted any more.
    /// What was tessellated stays on the memo.
    pub fn build_in_steps(
        (doc, eval): (&Doc<ProfileProgram>, &Evaluation<f64>),
        key: PictureKey,
        tol: Tol,
        memo: &mut PickMemo,
        last: &LastDrawn,
        steps: Option<&dyn crate::evalseam::IndexSteps>,
    ) -> Result<Self, PickIndexError> {
        let delta = key.delta().get();
        let older = last.older_in(doc, eval, key.shown());
        let drawn = &last.drawn_alone();
        let mut waiting = match steps {
            Some(_) => to_tessellate(doc, eval, &key, tol, memo, drawn),
            None => Vec::new(),
        };
        // From the most work to the least, so that the least is popped.
        waiting.sort_by_key(|body| core::cmp::Reverse((body.triangles, body.node, body.body)));
        let mut handed_out = 0;
        let mut news = true;
        // A body that refuses is said by the picture's own index alone, and
        // waits on the way there: each index would try it again.
        let mut refused = BTreeSet::new();
        let long = |body: &ToTessellate| body.triangles >= LONG_TO_TESSELLATE;
        while let (Some(steps), Some(next)) = (steps, waiting.last().copied())
            && waiting.first().is_some_and(long)
        {
            if steps.given_up() {
                return Err(PickIndexError::GivenUp);
            }
            if news && long(&next) {
                let beside = Beside {
                    last: drawn,
                    waiting: (waiting.iter().map(|body| body.node))
                        .chain(refused.iter().copied())
                        .collect(),
                };
                let key = key.clone().on_the_way(handed_out);
                steps.hand_out(Self::build_beside(doc, eval, key, tol, memo, &beside)?);
                handed_out += 1;
                news = false;
            }
            waiting.pop();
            // The last is the picture's own to tessellate.
            if waiting.is_empty() {
                break;
            }
            if NodePick::build_with(eval, next.node, next.body, delta, tol, memo).is_err() {
                refused.insert(next.node);
            }
            news |=
                !refused.contains(&next.node) && waiting.iter().all(|body| body.node != next.node);
        }
        let work = |memo: &PickMemo| {
            (older.iter())
                .flat_map(|(node, _, run, _)| memo.unserved(run, *node, delta, tol))
                .map(|(_, faces)| faces * TRIANGLES_PER_FACE)
                .sum::<usize>()
        };
        if let Some(steps) = steps
            && work(memo) >= LONG_TO_TESSELLATE
        {
            let beside = Beside {
                last: drawn,
                waiting: refused.clone(),
            };
            let key = key.clone().on_the_way(handed_out);
            steps.hand_out(Self::build_beside(doc, eval, key, tol, memo, &beside)?);
        }
        // Nobody sees these once the run has got further, and its own bodies
        // wait for this worker.
        if !older.is_empty() && steps.is_some_and(|steps| steps.given_up()) {
            return Err(PickIndexError::GivenUp);
        }
        let last = &last.tessellated(&older, delta, tol, memo);
        let beside = Beside {
            last,
            waiting: BTreeSet::new(),
        };
        let index = Self::build_beside(doc, eval, key, tol, memo, &beside);
        memo.end_picture();
        index
    }

    /// The walk both doors share: every drawn node through `parts`,
    /// the bodies it draws named where they are not all of them
    /// ([`crate::world::Picture::indices`]), then the id windows over the
    /// ones that built.
    fn assemble(
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
        key: PictureKey,
        beside: &Beside<'_>,
        mut build_parts: impl FnMut(
            RecipeNodeId,
            Option<Vec<u32>>,
        ) -> Result<Vec<NodePick>, NodePickError>,
    ) -> Result<Self, PickIndexError> {
        let mut parts: Vec<NodePick> = Vec::new();
        let mut undrawn = Vec::new();
        let mut spaces = BTreeMap::new();
        // The picture ([`crate::world::Picture`]), read once: each node
        // built once, for the bodies some drawing of it covers — a family
        // less the members read alone, a `⊔`'s piece alone. A body two
        // drawings cover is one part.
        let run_standing = beside.standing(doc, eval);
        let picture = crate::world::Picture::showing(doc, &run_standing, key.shown());
        let mut held = Vec::new();
        let mut held_of = BTreeMap::new();
        let mut outside = BTreeSet::new();
        let mut stand_ins = BTreeMap::new();
        let mut not_reached = BTreeSet::new();
        let mut awaited = BTreeMap::new();
        for node in picture.nodes() {
            if let Some(space) = doc.node_space(node) {
                spaces.insert(node, space);
            }
            if beside.has_none_yet(eval, node) {
                held_of.extend(beside.last.run_of(node).map(|of| (node, of)));
                for part in beside.last.of_node(node) {
                    let body = part.body();
                    if picture.drawn.iter().any(|d| d.draws(node, body)) {
                        if picture.is_outside(node, body) {
                            outside.insert((node, body));
                        }
                        held.push(part.clone());
                    }
                }
                continue;
            }
            match build_parts(node, picture.indices(doc, node)) {
                Ok(built) => {
                    for part in built {
                        let body = part.body();
                        if !picture.drawn.iter().any(|d| d.draws(node, body)) {
                            continue;
                        }
                        if picture.is_outside(node, body) {
                            outside.insert((node, body));
                        }
                        let readers = picture.stands_in_for(node, body);
                        if !readers.is_empty() {
                            if readers.iter().all(|&at| crate::world::is_owed(eval, at)) {
                                not_reached.insert((node, body));
                            }
                            stand_ins.insert((node, body), readers);
                        }
                        let readers = picture.awaited_by(node, body);
                        if !readers.is_empty() {
                            awaited.insert((node, body), readers);
                        }
                        parts.push(part);
                    }
                }
                Err(error) => undrawn.push(UndrawnBody { node, error }),
            }
        }
        // ONE walk over the parts, appending to both kinds' windows.
        // The two layouts agreeing about part order is then a property
        // of this loop existing once, rather than of two loops being
        // written the same way.
        let mut patches = PartWindows::<Patches>::new();
        let mut edges = PartWindows::<Edges>::new();
        let mut rims = Rims::default();
        let mut vertices = Vertices::default();
        for part in &parts {
            patches.push(part, eval)?;
            edges.push(part, eval)?;
            rims.push(part, eval, edges.laid_out(part.node(), part.body()).1)?;
            drawn_vertices(part, eval, &mut vertices)?;
        }
        let ids = IdMap::build(patches.patch_keys()).map_err(PickIndexError::Ids)?;
        // A profile that does not flatten is not drawn, so it is not
        // picked either; the viewport's lane counts it.
        let outlines = crate::sketch::committed(doc, eval, key.delta().get(), None)
            .drawn
            .into_iter()
            .map(Outline::of)
            .collect();
        Ok(Self {
            outlines,
            key,
            parts,
            held,
            held_of,
            undrawn,
            ids,
            patches,
            edges,
            rims,
            vertices,
            spaces,
            outside,
            stand_ins,
            not_reached,
            awaited,
            run_standing,
            face_boxes: std::sync::OnceLock::new(),
        })
    }

    /// **Every corner the picture draws**, by the body it is on: each
    /// drawn vertex but one that only divides a curve, which is no place a
    /// person would aim for; none of a hidden part's.
    pub fn drawn_corners<'a>(
        &'a self,
        display: &'a DisplayView,
    ) -> impl Iterator<Item = VertexSelection> + 'a {
        self.vertices
            .marks
            .iter()
            .filter(|((node, body, _), drawn)| !drawn.divides && !display.hides(*node, *body))
            .map(|((node, body, name), _)| VertexSelection {
                name: name.clone(),
                node: *node,
                body: *body,
            })
    }

    /// **The joints of the rim `edge` is an arc of**, where no corner is
    /// on it: the vertices that only divide it into its arcs. None of an
    /// edge on no closed rim, or of a rim with a corner, whose corners
    /// [`Self::drawn_corners`] has.
    pub fn rim_joints(&self, eval: &Evaluation<f64>, edge: &EdgeSelection) -> Vec<VertexSelection> {
        let (node, body) = (edge.node, edge.body);
        let Some(part) = self.part_of(node, body) else {
            return Vec::new();
        };
        // The table holds the rims of several arcs: an edge it does not
        // hold is a rim only where it closes on itself.
        let (arcs, alone) = match self.rims.rim_holding(edge) {
            Some(Ok(arcs)) => (arcs, false),
            Some(Err(_)) => return Vec::new(),
            None => (core::slice::from_ref(&edge.name), true),
        };
        let mut joints: Vec<VertexSelection> = Vec::new();
        for &id in self.edges_in(node, body) {
            if !self.edge_name_of(id).is_ok_and(|name| arcs.contains(name)) {
                continue;
            }
            let Ok(Some(ends)) = part.boundary_end_names(eval, id.boundary) else {
                return Vec::new();
            };
            if alone && ends[0] != ends[1] {
                return Vec::new();
            }
            for name in ends.into_iter().flatten() {
                let joint = VertexSelection { name, node, body };
                let key = (node, body, joint.name.clone());
                if !self
                    .vertices
                    .marks
                    .get(&key)
                    .is_some_and(|drawn| drawn.divides)
                {
                    return Vec::new();
                }
                if !joints.contains(&joint) {
                    joints.push(joint);
                }
            }
        }
        joints
    }

    /// **Where the picture draws a vertex**, carried through the
    /// display's probe frame; `None` where the part is hidden or draws no
    /// vertex of that name.
    pub fn vertex_at_for(
        &self,
        vertex: &VertexSelection,
        display: &DisplayView,
    ) -> Option<Point3<f64>> {
        self.drawn_vertex(vertex, display)
            .map(|(part, at, _)| placement(display, part)(at))
    }

    /// `vertex`'s part, its position there and its mark's arm, where the
    /// picture draws it.
    fn drawn_vertex(
        &self,
        vertex: &VertexSelection,
        display: &DisplayView,
    ) -> Option<(&NodePick, Point3<f64>, f64)> {
        let VertexSelection { name, node, body } = vertex;
        if display.hides(*node, *body) {
            return None;
        }
        let part = self.part_of(*node, *body)?;
        let &DrawnVertex { at, arm, .. } =
            self.vertices.marks.get(&(*node, *body, name.clone()))?;
        Some((part, at, arm))
    }

    /// **A vertex selection's mark, as legs**: a leg of no length at the
    /// vertex, which the renderer draws as a dot, then three short legs
    /// crossing there, along the axes of the space it is drawn in — empty
    /// where the picture draws no such vertex
    /// ([`PickIndex::vertex_at_for`]).
    pub fn vertex_legs_for(
        &self,
        vertex: &VertexSelection,
        display: &DisplayView,
    ) -> Vec<[Point3<f64>; 2]> {
        let Some((part, at, arm)) = self.drawn_vertex(vertex, display) else {
            return Vec::new();
        };
        let place = placement(display, part);
        [
            pncad::geom_core::Vec3::new(0.0, 0.0, 0.0),
            pncad::geom_core::Vec3::new(arm, 0.0, 0.0),
            pncad::geom_core::Vec3::new(0.0, arm, 0.0),
            pncad::geom_core::Vec3::new(0.0, 0.0, arm),
        ]
        .map(|leg| [place(at - leg), place(at + leg)])
        .to_vec()
    }

    /// Whether this index still describes the run on screen.
    ///
    /// A `false` here means DISCARD: rebuild the index whole from the
    /// current evaluation. It never means repair.
    pub fn current_for(&self, key: Option<PictureKey>) -> bool {
        key.as_ref() == Some(&self.key)
    }

    /// The picture this index describes — the whole key, and the value
    /// anything asking whether two pictures are the same compares.
    pub fn key(&self) -> PictureKey {
        self.key.clone()
    }

    /// The generation this index was built under.
    ///
    /// **Half a key, and legitimately so**: the id query's subject
    /// ([`crate::idpass::IdSubject`]) names the alphabet a GPU answer
    /// was read through, which is the index's identity and not the
    /// picture's. Anything asking whether two PICTURES are the same
    /// wants [`PickIndex::key`].
    pub fn generation(&self) -> Generation {
        self.key.generation()
    }

    /// The drawn parts, in id order.
    pub fn parts(&self) -> &[NodePick] {
        &self.parts
    }

    /// **The bodies drawn in the place of nodes that have no result yet**,
    /// each the last its node finished. They are no parts of the index: no
    /// face, edge or name is read off one. A cursor over one is refused
    /// ([`PickError::NotYet`]), and one behind it is not reached.
    pub fn held(&self) -> &[NodePick] {
        &self.held
    }

    /// Every body drawn: the parts, then the held ones.
    pub(crate) fn every(&self) -> impl Iterator<Item = &NodePick> {
        self.parts.iter().chain(&self.held)
    }

    /// The bodies of [`Self::held`] that `display` shows.
    pub fn shown_held<'a>(
        &'a self,
        display: &'a DisplayView,
    ) -> impl Iterator<Item = &'a NodePick> {
        (self.held.iter()).filter(|part| !display.hides(part.node(), part.body()))
    }

    /// The held body `ray` meets first, and how far along.
    fn held_at(&self, ray: &Ray, display: &DisplayView) -> Option<(RecipeNodeId, f64)> {
        self.shown_held(display)
            .filter_map(|part| Some((part.node(), drawn_target(display, part).met_at(ray)?)))
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
    }

    /// Whether `mark` is seen along `ray`: neither a face nor a held body
    /// is in front of it.
    fn sees(
        &self,
        eval: &Evaluation<f64>,
        display: &DisplayView,
        ray: &Ray,
        mark: &Mark<'_>,
    ) -> Result<bool, PickError> {
        if let Some((_, held)) = self.held_at(ray, display) {
            let at = mark.on.map_or(mark.point, |on| on.drawn_at(mark.point));
            let along = (at - ray.origin).dot(ray.dir) / ray.dir.dot(ray.dir);
            if held < along {
                return Ok(false);
            }
        }
        // standing-read: admitted — the occlusion probe's read: the parts are built from the
        // evaluation the ray is asked of
        mark_in_front(eval, &self.drawn_targets(display), ray, mark).map_err(PickError::HitTest)
    }

    /// **The one body this picture draws of `node`**, or `None` where it
    /// draws none or several: what a node picked whole in the graph says
    /// of a body.
    pub fn only_body_of(&self, node: RecipeNodeId) -> Option<crate::nodes::DrawnBody> {
        let mut drawn = self.parts().iter().filter(|part| part.node() == node);
        let only = drawn.next()?;
        drawn
            .next()
            .is_none()
            .then(|| crate::nodes::DrawnBody::new(node, only.body()))
    }

    /// **Whether the drawn body `body` of `node` is outside the
    /// product** — one the product slot does not reach, which the
    /// picture tints.
    pub fn is_outside(&self, node: RecipeNodeId, body: u32) -> bool {
        self.outside.contains(&(node, body))
    }

    /// **Where a failed profile's failing place is drawn**: the point
    /// on its stand-in outline ([`crate::sketch::StandIn::site_on`])
    /// under the display map that outline is drawn with — the point the
    /// failure's callout stands on. `None` for a node no outline stands
    /// in for, one whose refusal lights nothing on it, or one hidden.
    pub fn stand_in_site(&self, node: RecipeNodeId, display: &DisplayView) -> Option<Point3<f64>> {
        let outline = (self.outlines.iter())
            .find(|outline| outline.node == node && outline.site.is_some())?;
        let site = [vec![outline.site?]];
        let shown = display.outline(node, outline.frame, outline.copy, &site)?;
        shown.first()?.first().copied()
    }

    /// **What the drawn body `body` of `node` stands in for**, if it is
    /// a stand-in, which the picture marks.
    pub fn stands_in_for(&self, node: RecipeNodeId, body: u32) -> Option<InPlace<'_>> {
        let readers = self.stand_ins.get(&(node, body))?;
        Some(InPlace { node, readers })
    }

    /// **The first node with no body here yet that `picked` is drawn in the
    /// place of**: a tool does not take what is drawn there
    /// ([`PickError::NotYet`]), since it would be let go of when that body
    /// comes. It is what this picture lacks that counts, and not what the
    /// run has. A node picked by its box is itself, wherever it is drawn.
    pub fn in_place_of_one_awaited(
        &self,
        picked: &crate::session::Selection,
    ) -> Option<RecipeNodeId> {
        if matches!(picked, crate::session::Selection::Node(_)) {
            return None;
        }
        let on = picked.seat_node()?;
        let (_, readers) = (self.awaited.iter()).find(|((of, _), _)| *of == on)?;
        readers.first().copied()
    }

    /// The nodes with no body yet that something is drawn for.
    pub fn awaits(&self) -> impl Iterator<Item = RecipeNodeId> {
        self.awaited.values().flatten().copied()
    }

    /// **What is drawn here that is not of the document as it stands**, and
    /// what for: each body held, and each drawn for a node with no body
    /// yet, where that node is one of `marked`; and, in the picture of a run
    /// that a later one replaced (`overtaken`), each body of a `marked` node.
    pub fn waiting(
        &self,
        marked: &BTreeSet<RecipeNodeId>,
        overtaken: bool,
    ) -> BTreeMap<(RecipeNodeId, u32), Waited> {
        let own = (self.parts.iter()).filter(|_| overtaken);
        let before = (self.held.iter().chain(own))
            .filter(|part| marked.contains(&part.node()))
            .map(|part| ((part.node(), part.body()), Waited::Again(part.node())));
        let first = self.awaited.iter().filter_map(|(&at, readers)| {
            let reader = readers.iter().find(|reader| marked.contains(reader))?;
            Some((at, Waited::First(*reader)))
        });
        first.chain(before).collect()
    }

    /// **The stand-ins `display` shows**, in node order: the bodies of a
    /// node that stand in for the same readers are one.
    pub fn shown_in_place(&self, display: &DisplayView) -> BTreeSet<InPlace<'_>> {
        self.stand_ins
            .iter()
            .filter(|&(&(node, body), _)| !display.hides(node, body))
            .map(|(&(node, _), readers)| InPlace { node, readers })
            .collect()
    }

    /// **The standing of the run this index was built from**: the one
    /// a reader asking what this picture draws reads it under.
    pub fn run_standing(&self) -> &crate::world::RunStanding {
        &self.run_standing
    }

    /// The drawn bodies this index holds without a picture, each with
    /// its reason, in document order.
    pub fn undrawn(&self) -> &[UndrawnBody] {
        &self.undrawn
    }

    /// The id↔patch mapping.
    pub fn ids(&self) -> &IdMap {
        &self.ids
    }

    /// The name of the patch `id` denotes.
    ///
    /// **A flat lookup, with no window check and none needed**: a
    /// patch id is a GLOBAL address, assigned across every part, so
    /// there is no next body for it to run into. That is the
    /// difference [`PickIndex::edge_name_of`] carries a window check
    /// for.
    ///
    /// # Errors
    ///
    /// [`PatchNameFault`], per arm: the clear value, an id this index
    /// never assigned, or a patch the naming layer could not name.
    pub fn name_of(&self, id: u32) -> Result<&StableName, PatchNameFault> {
        let Some(flat) = id.checked_sub(1) else {
            return Err(PatchNameFault::Nothing);
        };
        let entry = usize::try_from(flat)
            .ok()
            .and_then(|flat| self.patches.name_at(flat));
        match entry {
            None => Err(PatchNameFault::Unassigned { id }),
            Some(Ok(name)) => Ok(name),
            Some(Err(error)) => Err(PatchNameFault::Unnamed { id, error: *error }),
        }
    }

    /// The face the patch `id` denotes: its name and the (node, body)
    /// it is drawn on, which tells two copies of one body apart where
    /// the name alone does not.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::name_of`]. The id map is derived from the same
    /// windows as the name table, so a name with no patch would be an
    /// id no patch draws, and is said as one.
    pub fn face_of(&self, id: u32) -> Result<FaceSelection, PatchNameFault> {
        let name = self.name_of(id)?;
        let patch = self
            .ids
            .key_of(id)
            .ok_or(PatchNameFault::Unassigned { id })?;
        Ok(FaceSelection {
            name: name.clone(),
            node: patch.node,
            body: patch.body,
        })
    }

    /// The ids a name is drawn as — **the id map's inverse**, across
    /// every drawn (node, body). A name drawn twice answers two ids;
    /// which of them a SELECTION means is [`PickIndex::ids_of_target`].
    pub fn ids_of(&self, name: &StableName) -> &[u32] {
        self.patches.of_name(name)
    }

    /// Every id drawn for one (node, body), ascending.
    ///
    /// The index lays its parts out in placement-then-payload order and
    /// assigns ids in that same walk, so one body's ids are a
    /// contiguous run and this is a slice rather than a search.
    pub fn ids_in(&self, node: RecipeNodeId, body: u32) -> &[u32] {
        self.patches.in_target(node, body)
    }

    /// Every id drawn for one NODE, across all its output bodies.
    ///
    /// The windows of a node's bodies are consecutive — the index lays
    /// its parts out in placement-then-payload order — but this collects
    /// rather than slicing, because "consecutive across bodies" is a
    /// property of the build loop rather than a documented postcondition
    /// of the layout, and a highlight is not worth resting on it.
    pub fn ids_of_node(&self, node: RecipeNodeId) -> Vec<u32> {
        self.patches.of_node(node)
    }

    /// The ids a face selection denotes: the ids of its NAME, narrowed
    /// to its own (node, body).
    ///
    /// **At most one**, by the name table's bidirectionality — but
    /// answered as a slice rather than an `Option` so a caller reads
    /// the narrowing rather than trusting it, and so a naming-emission
    /// bug that broke the bijection would show as a wider answer
    /// instead of a silently chosen one.
    pub fn ids_of_target(&self, face: &FaceSelection) -> Vec<u32> {
        self.patches.of_target(face.node, face.body, &face.name)
    }

    /// The drawable scene for this index: every part, carrying the ids
    /// its patches are drawn under.
    ///
    /// **The picture is built from the same tessellations the picks
    /// run against**, which is what `NodePick` carrying its mesh is
    /// for. A viewport that tessellated separately for display would
    /// be picking against a mesh nobody can see.
    ///
    /// # Errors
    ///
    /// Every arm of [`crate::SceneError`] the part path can reach.
    pub fn scene(&self) -> Result<SceneMesh, SceneError> {
        self.scene_for(&DisplayView::none())
    }

    /// The drawable scene under a display view: hidden bodies'
    /// parts are omitted (the picture drops them; the ids and the
    /// document keep them), and a free-moved space's parts are
    /// drawn under its probe frame, marked distinct.
    ///
    /// The id windows are walked over EVERY part, drawn or not, so an
    /// id names the same patch whatever is hidden — hide changes what
    /// is emitted, never what an id means.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::scene`]. **Drawing nothing is never an error
    /// here**: an index whose every part is hidden, and one with no
    /// parts at all, both give [`SceneMesh::nothing`] (which documents
    /// reach the second is
    /// [`pncad::document::ProductErrorKind::means_no_body`]'s to say),
    /// so the picture is never left stale behind a refusal.
    pub fn scene_for(&self, display: &DisplayView) -> Result<SceneMesh, SceneError> {
        self.scene_focused(display, &BTreeSet::new())
    }

    /// [`PickIndex::scene_for`], marking the patches in `focus` — what
    /// the side panel is showing (see [`crate::marks::focus`]).
    ///
    /// # Errors
    ///
    /// As [`PickIndex::scene_for`].
    pub fn scene_focused(
        &self,
        display: &DisplayView,
        focus: &BTreeSet<u32>,
    ) -> Result<SceneMesh, SceneError> {
        self.scene_marked(display, focus, &BTreeSet::new(), &BTreeMap::new())
    }

    /// [`PickIndex::scene_focused`], marking the patches in `site` — a
    /// failure's site on the bodies it reads (see [`crate::marks::site`]).
    ///
    /// # Errors
    ///
    /// As [`PickIndex::scene_for`].
    pub fn scene_marked(
        &self,
        display: &DisplayView,
        focus: &BTreeSet<u32>,
        site: &BTreeSet<u32>,
        waiting: &BTreeMap<(RecipeNodeId, u32), Waited>,
    ) -> Result<SceneMesh, SceneError> {
        let mut parts: Vec<ScenePart<'_>> = Vec::with_capacity(self.parts.len());
        for part in &self.parts {
            // The part's own window, looked up rather than recounted:
            // a third walk over the parts, recomputing what the window
            // index already holds, is a third chance to disagree with
            // it about where a part's run starts.
            let ids = self.patches.in_target(part.node(), part.body());
            if display.hides(part.node(), part.body()) {
                continue;
            }
            // The failure's mark is for what stands in for a node that
            // refused. Nothing failed where the run was stopped.
            let not_reached = self.not_reached.contains(&(part.node(), part.body()));
            parts.push(ScenePart {
                mesh: part.mesh(),
                ids,
                probe: display.space_frame(part.node()),
                placed: crate::scene::composed(
                    display.preview_carry(part.node()),
                    in_space_of(part),
                ),
                outside: self.is_outside(part.node(), part.body()),
                stand_in: !not_reached && self.stands_in_for(part.node(), part.body()).is_some(),
                faded: not_reached || waiting.contains_key(&(part.node(), part.body())),
            });
        }
        parts.extend(self.shown_held(display).map(|part| ScenePart {
            outside: self.is_outside(part.node(), part.body()),
            faded: waiting.contains_key(&(part.node(), part.body())),
            probe: display.space_frame(part.node()),
            placed: crate::scene::composed(display.preview_carry(part.node()), in_space_of(part)),
            ..ScenePart::plain(part.mesh(), &[])
        }));
        if parts.is_empty() {
            // Refusing here would leave the PREVIOUS picture on screen
            // under an error line, so the document would go on showing
            // a body it no longer has.
            return Ok(SceneMesh::nothing(self.key.delta()));
        }
        SceneMesh::build_parts_marked(&parts, self.key.delta(), focus, site)
    }

    /// **Whether the bodies drawn under `display` can look to stand
    /// together where they do not**: there are two or more, and one of
    /// them stands in a space other than the world.
    pub fn mixes_spaces(&self, display: &DisplayView) -> bool {
        let drawn = || {
            self.every()
                .filter(|part| !display.hides(part.node(), part.body()))
        };
        drawn().nth(1).is_some()
            && drawn().any(|part| {
                self.spaces
                    .get(&part.node())
                    .is_some_and(|&space| space != VarId::WORLD)
            })
    }

    /// **Each drawn body as the boxes about its faces** ([`DrawnBoxes`]),
    /// where the picture draws them: what a label over the picture stands
    /// clear of. The boxes are measured off the meshes once per index,
    /// when first asked for.
    pub fn drawn_boxes(
        &self,
        display: &DisplayView,
        waiting: &BTreeMap<(RecipeNodeId, u32), Waited>,
    ) -> Vec<DrawnBoxes<'_>> {
        let boxes = self
            .face_boxes
            .get_or_init(|| self.every().enumerate().map(face_boxes).collect());
        self.every()
            .zip(boxes)
            .filter(|(part, _)| !display.hides(part.node(), part.body()))
            .map(|(part, faces)| {
                let map = drawn(display, part);
                DrawnBoxes {
                    space: self.spaces.get(&part.node()).copied(),
                    stands_in: self.stands_in_for(part.node(), part.body()),
                    waited: waiting.get(&(part.node(), part.body())).copied(),
                    faces: faces
                        .iter()
                        .map(|face| FaceBox {
                            of: face.of,
                            corners: face
                                .corners
                                .map(|p| map.map_or(p, |map| map.transform_point(p))),
                        })
                        .collect(),
                }
            })
            .collect()
    }

    /// **The triangles of `face`**, where the picture draws them under
    /// `display`: what a box about it ([`Self::drawn_boxes`]) says too
    /// much of. None for a face this index has no part for.
    pub fn drawn_triangles(
        &self,
        face: DrawnFace,
        display: &DisplayView,
    ) -> impl Iterator<Item = [Point3<f64>; 3]> {
        self.every()
            .nth(face.part)
            .and_then(|part| Some((part, part.mesh().patches.get(face.patch)?)))
            .into_iter()
            .flat_map(|(part, patch)| {
                let map = drawn(display, part);
                patch.triangles.iter().filter_map(move |corners| {
                    let at = |i: u32| {
                        let p = *part.mesh().positions.get(i as usize)?;
                        Some(map.map_or(p, |map| map.transform_point(p)))
                    };
                    Some([at(corners[0])?, at(corners[1])?, at(corners[2])?])
                })
            })
    }

    /// **Where the patch `id` is drawn**: the mean of its triangles'
    /// corners ([`Self::patch_corners`]) — the point a failure's callout
    /// stands on ([`crate::marks::SiteMark::anchors`]). `None` for an id
    /// no drawn part carries.
    pub fn patch_centre(&self, id: u32, display: &DisplayView) -> Option<Point3<f64>> {
        mean(&self.patch_corners(id, display))
    }

    /// **The corners of the patch `id`'s triangles, where they are
    /// drawn**, each as often as a triangle has it: under the display map
    /// its part is drawn with ([`Self::scene_marked`]). Empty for an id no
    /// drawn part carries.
    pub fn patch_corners(&self, id: u32, display: &DisplayView) -> Vec<Point3<f64>> {
        let Some((part, triangles)) = self.patch_triangles(id, display) else {
            return Vec::new();
        };
        let drawn = placement(display, part);
        triangles
            .iter()
            .flatten()
            .filter_map(|&i| part.mesh().positions.get(i as usize).copied())
            .map(drawn)
            .collect()
    }

    /// **The loops that bound the patch `id`, where they are drawn**, each
    /// as its sides in no order, a side running the way the triangle it is
    /// of does: its outline, and one for each hole in it. Two that share a
    /// point are one.
    pub fn patch_loops(&self, id: u32, display: &DisplayView) -> Vec<Vec<[Point3<f64>; 2]>> {
        let Some((part, triangles)) = self.patch_triangles(id, display) else {
            return Vec::new();
        };
        // A side one triangle alone has is on the patch's boundary: `None`
        // for one that two have.
        let mut sides: BTreeMap<[u32; 2], Option<[u32; 2]>> = BTreeMap::new();
        for &[a, b, c] in triangles {
            for [p, q] in [[a, b], [b, c], [c, a]] {
                sides
                    .entry([p.min(q), p.max(q)])
                    .and_modify(|side| *side = None)
                    .or_insert(Some([p, q]));
            }
        }
        let mut loops: Vec<(BTreeSet<u32>, Vec<[u32; 2]>)> = Vec::new();
        for side in sides.into_values().flatten() {
            let (met, apart): (Vec<_>, Vec<_>) = loops
                .into_iter()
                .partition(|(points, _)| side.iter().any(|at| points.contains(at)));
            loops = apart;
            let mut joined = (BTreeSet::from(side), vec![side]);
            for (points, sides) in met {
                joined.0.extend(points);
                joined.1.extend(sides);
            }
            loops.push(joined);
        }
        let drawn = placement(display, part);
        let at = |i: u32| part.mesh().positions.get(i as usize).copied().map(&drawn);
        loops
            .into_iter()
            .map(|(_, sides)| {
                sides
                    .into_iter()
                    .filter_map(|[p, q]| Some([at(p)?, at(q)?]))
                    .collect()
            })
            .collect()
    }

    /// The triangles of the patch `id`, and the part drawing it, which
    /// their indices are into.
    fn patch_triangles(&self, id: u32, display: &DisplayView) -> Option<(&NodePick, &[[u32; 3]])> {
        self.parts.iter().find_map(|part| {
            if display.hides(part.node(), part.body()) {
                return None;
            }
            let ids = self.patches.in_target(part.node(), part.body());
            let at = ids.iter().position(|&at| at == id)?;
            Some((part, part.mesh().patches.get(at)?.triangles.as_slice()))
        })
    }

    /// **Every point of the drawn body `(node, body)`'s mesh, where it is
    /// drawn**; empty where the picture does not draw it.
    pub fn body_points(
        &self,
        node: RecipeNodeId,
        body: u32,
        display: &DisplayView,
    ) -> Vec<Point3<f64>> {
        if display.hides(node, body) {
            return Vec::new();
        }
        self.part_of(node, body).map_or_else(Vec::new, |part| {
            let drawn = placement(display, part);
            part.mesh().positions.iter().map(|&at| drawn(at)).collect()
        })
    }

    /// **What takes `source`'s space to where the drawn part `copy` stands**,
    /// in the part's own space, where the part is a copy of `source`, a node
    /// and a body of its value, at any depth: a copy has its source's own
    /// coordinates, so it is the copy's frame over the source's. `None`
    /// where the picture does not draw `copy`, or `eval`, the evaluation
    /// this index was built from, holds no such source.
    pub fn copy_carry(
        &self,
        eval: &Evaluation<f64>,
        copy: (RecipeNodeId, u32),
        source: (RecipeNodeId, u32),
    ) -> Option<Affine3<f64>> {
        let part = self.part_of(copy.0, copy.1)?;
        let (var, at) = eval.body_read_of(source.0, source.1)?;
        let source = eval.read_body(var, at).ok()?.ok()?;
        let back = composed_map(source).map(|map| map.inverse());
        Some(crate::scene::composed(in_space_of(part), back).unwrap_or_else(Affine3::identity))
    }

    /// **The middle of `node`'s drawing**, in its space's coordinates: of
    /// the box around every part of it. `None` where no part is drawn.
    pub fn centre_in_space(&self, node: RecipeNodeId) -> Option<Point3<f64>> {
        let corners: Vec<Point3<f64>> = self
            .parts
            .iter()
            .filter(|part| part.node() == node)
            .flat_map(|part| {
                let map = in_space_of(part);
                part.mesh()
                    .positions
                    .iter()
                    .map(move |&at| map.map_or(at, |map| map.transform_point(at)))
            })
            .collect();
        let around = bvh::Aabb::from_points(corners)?;
        let low = Point3::new(around.min_x, around.min_y, around.min_z);
        Some(low.mid(Point3::new(around.max_x, around.max_y, around.max_z)))
    }

    /// The nearest face a ray meets, as a stable name.
    ///
    /// A thin call into the shipped service: this offers every part as
    /// a pre-paired target and forwards the answer, adding no policy
    /// of its own. `Ok(None)` is the typed miss.
    ///
    /// # Errors
    ///
    /// [`HitTestError`], verbatim from `pick_face` — including
    /// [`HitTestError::EvaluationOfAnotherDocument`] when `eval` is an
    /// evaluation of a document this index's parts are not of, refused
    /// before any triangle or any node's standing is read (A2a). The
    /// parts carry the stamp of the evaluation they were built from,
    /// so the caller that hands a different one is the caller this
    /// arm is about.
    pub fn pick(&self, eval: &Evaluation<f64>, ray: &Ray) -> Result<Option<PickHit>, HitTestError> {
        self.pick_for(eval, ray, &DisplayView::none())
    }

    /// The face in front along a ray **under a display view**: hidden
    /// bodies are not offered at all (a hidden part is out of the pick
    /// index exactly as it is out of the picture), and every part is
    /// offered as the picture draws it ([`PickIndex::drawn_targets`]),
    /// so a free-moved body is picked WHERE IT IS DRAWN and the picture
    /// and the pick answer stay one tessellation. The one ordering rule
    /// is the kernel's, over every drawn part in one call
    /// (`pick_face`); a tie between faces is its refusal.
    ///
    /// # Errors
    ///
    /// [`HitTestError`], verbatim from `pick_face` — the pairing arm
    /// ([`PickIndex::pick`]) included.
    pub fn pick_for(
        &self,
        eval: &Evaluation<f64>,
        ray: &Ray,
        display: &DisplayView,
    ) -> Result<Option<PickHit>, HitTestError> {
        // standing-read: admitted — `HitTestError::Standing` cannot arise: the parts are built from
        // the evaluation the ray is asked of
        pick_face(eval, &self.drawn_targets(display), ray)
    }

    /// **Every part `display` shows, as the picture draws it**: the
    /// part's target under the display map the view puts its node under
    /// (a space's free-move frame, the placement editor's draft;
    /// [`DisplayView::display_map`]), in the parts' order — the order
    /// the picture draws them in, and the order a tie LISTS them in.
    fn drawn_targets(&self, display: &DisplayView) -> Vec<PickTarget<'_>> {
        self.parts
            .iter()
            .filter(|part| !display.hides(part.node(), part.body()))
            .map(|part| drawn_target(display, part))
            .collect()
    }

    /// The face selection a ray denotes, or `None` for a miss.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::pick`].
    pub fn face_at(
        &self,
        eval: &Evaluation<f64>,
        ray: &Ray,
    ) -> Result<Option<FaceSelection>, HitTestError> {
        self.face_at_for(eval, ray, &DisplayView::none())
    }

    /// [`PickIndex::face_at`] under a display view.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::pick_for`].
    pub fn face_at_for(
        &self,
        eval: &Evaluation<f64>,
        ray: &Ray,
        display: &DisplayView,
    ) -> Result<Option<FaceSelection>, HitTestError> {
        Ok(self.pick_for(eval, ray, display)?.map(|hit| FaceSelection {
            name: hit.name,
            node: hit.node,
            body: hit.body,
        }))
    }

    /// Every drawn edge of one (node, body), in boundary order.
    ///
    /// A slice rather than a search for the reason
    /// [`PickIndex::ids_in`] is one: the index lays its parts out in
    /// placement-then-payload order and walks each part's boundaries in
    /// order, so one body's edges are a contiguous run.
    pub fn edges_in(&self, node: RecipeNodeId, body: u32) -> &[EdgeId] {
        self.edges.in_target(node, body)
    }

    /// The name of the edge `id` denotes, or the typed reason there is
    /// none.
    ///
    /// **Every way this can fail is a value, and they are not the same
    /// news.** [`EdgeNameFault::NotDrawn`] is ordinary — a stale or
    /// foreign selection naming a body this generation does not draw.
    /// [`EdgeNameFault::OutOfRange`] is not: `EdgeId`s come from
    /// [`PickIndex::edges_in`], so a boundary past the end of a body
    /// this index DOES draw is an address minted by hand, and without
    /// the window check it would read the NEXT body's name — a
    /// plausible, confidently wrong answer, the #1098 class exactly.
    /// [`EdgeNameFault::Unnamed`] is the naming-emission bug arm,
    /// carried verbatim.
    ///
    /// # Errors
    ///
    /// [`EdgeNameFault`], per arm.
    pub fn edge_name_of(&self, id: EdgeId) -> Result<&StableName, EdgeNameFault> {
        self.edges
            .name_in(id.node, id.body, id.boundary)
            .map_err(|fault| match fault {
                WindowFault::NotDrawn => EdgeNameFault::NotDrawn {
                    node: id.node,
                    body: id.body,
                },
                WindowFault::OutOfRange { drawn } => EdgeNameFault::OutOfRange {
                    node: id.node,
                    body: id.body,
                    boundary: id.boundary,
                    drawn,
                },
                WindowFault::Unnamed(error) => EdgeNameFault::Unnamed(error),
            })
    }

    /// **Every drawn edge of one (node, body), named**: the body's
    /// window read whole, and the edges its node's table could not name
    /// counted rather than filtered out.
    ///
    /// **Only the loud arm can refuse here, by construction.** The walk
    /// reads the window's own entities and names side by side, so it
    /// has no address to fall outside the window
    /// ([`EdgeNameFault::OutOfRange`]), and a body this index does not
    /// draw — [`EdgeNameFault::NotDrawn`]'s case, the ordinary one — has
    /// no window, and answers no edges and no refusal.
    pub fn edge_names_in(&self, node: RecipeNodeId, body: u32) -> EdgeNames<'_> {
        let mut named = Vec::new();
        let mut refused: Option<EdgeNamesRefused> = None;
        for (id, name) in self.edges.named_in(node, body) {
            match (name, &mut refused) {
                (Ok(name), _) => named.push((id, name)),
                (Err(_), Some(refused)) => refused.refused += 1,
                (Err(first), None) => {
                    refused = Some(EdgeNamesRefused {
                        node,
                        body,
                        first: *first,
                        named: 0,
                        refused: 1,
                    });
                }
            }
        }
        if let Some(refused) = &mut refused {
            refused.named = named.len();
        }
        EdgeNames { named, refused }
    }

    /// **The drawn vertices of one (node, body) its table could not
    /// name**, `None` where it names every one: how many it names, how
    /// many it does not, and the first refusal in boundary order — the
    /// vertex twin of [`PickIndex::edge_names_in`]'s count.
    pub fn vertex_names_refused(
        &self,
        node: RecipeNodeId,
        body: u32,
    ) -> Option<VertexNamesRefused> {
        let refused = self.vertices.unnamed.get(&(node, body))?;
        let &[first, ..] = refused.as_slice() else {
            unreachable!("a body's refusals are kept only where it has one")
        };
        let named = self
            .vertices
            .marks
            .keys()
            .filter(|(n, b, _)| (*n, *b) == (node, body))
            .count();
        Some(VertexNamesRefused {
            node,
            body,
            first,
            named,
            refused: refused.len(),
        })
    }

    /// **A naming-emission bug, planted**: the drawn edge `id` refuses
    /// its name with the naming layer's own refusal — the slot a part
    /// whose table could not name that edge is pushed with — which is
    /// answered so a row can look for it.
    #[cfg(test)]
    pub(crate) fn unname_edge(&mut self, id: EdgeId) -> UnnamedEntity {
        let error = crate::test_support::unnamed_edge(id.node, id.body);
        self.edges.unname(id.node, id.body, id.boundary, error);
        error
    }

    /// **A naming-emission bug, planted**: the drawn patch `id` refuses
    /// its name with the naming layer's own refusal, as
    /// [`PickIndex::unname_edge`] plants one on an edge.
    #[cfg(test)]
    #[allow(clippy::expect_used)] // A fixture's failure mechanism (workspace lint note).
    pub(crate) fn unname_patch(&mut self, id: u32) {
        let PatchId { node, body, patch } = self.ids.key_of(id).expect("a drawn patch");
        let error = UnnamedEntity {
            node,
            entity: editor_core::names::EntityRef {
                body,
                key: editor_core::names::EntityKey::Face(pncad::topo::FaceKey::default()),
            },
        };
        self.patches.unname(node, body, patch, error);
    }

    /// **An index that no scene can be made of, planted**: a part draws a
    /// patch that has no id.
    #[cfg(test)]
    pub(crate) fn cut_a_patch(&mut self) {
        self.patches.cut_short();
    }

    /// The drawn edges an edge selection denotes: the edges of its own
    /// (node, body) whose name is its name.
    ///
    /// **At most one**, by the name table's bidirectionality — and
    /// answered as a `Vec` for the reason [`PickIndex::ids_of_target`]
    /// is: a naming-emission bug that broke the bijection shows as a
    /// wider answer instead of a silently chosen one.
    pub fn edges_of_target(&self, edge: &EdgeSelection) -> Vec<EdgeId> {
        self.edges.of_target(edge.node, edge.body, &edge.name)
    }

    /// **The whole drawn edge an edge pick is part of**: every arc of
    /// its rim, in rim order, when the picked edge is one arc of a
    /// closed rim of two or more (`NodePick::boundary_rims` on the body
    /// this index drew); the pick's own name otherwise.
    ///
    /// The picture draws a rim as one circle, so this is what a click
    /// on that circle means, and a consumer that takes edge picks asks
    /// here rather than reading the half the cursor happened to be
    /// nearest.
    ///
    /// # Errors
    ///
    /// The [`RimNameFault`] the rim door answered for this edge: a
    /// naming or pairing bug, and the pick's meaning is unknown.
    pub fn whole_edge(&self, edge: &EdgeSelection) -> Result<Vec<StableName>, RimNameFault> {
        match self.rims.rim_holding(edge) {
            None => Ok(vec![edge.name.clone()]),
            Some(rim) => rim.map(<[StableName]>::to_vec),
        }
    }

    /// The tessellated part drawing one (node, body).
    fn part_of(&self, node: RecipeNodeId, body: u32) -> Option<&NodePick> {
        self.parts
            .iter()
            .find(|part| part.node() == node && part.body() == body)
    }

    /// The world polyline a drawn edge is drawn as, under a display
    /// view: the tessellation's own chord points, carried through the
    /// display map its node is drawn under ([`DisplayView::display_map`]).
    ///
    /// Empty for an id this index did not assign and for an edge whose
    /// part is hidden — a hidden part is out of the picture, so there
    /// is nothing to mark, which is the same rule
    /// [`PickIndex::scene_for`] draws by.
    pub fn edge_polyline_for(&self, id: EdgeId, display: &DisplayView) -> Vec<Point3<f64>> {
        if display.hides(id.node, id.body) {
            return Vec::new();
        }
        let Some(part) = self.part_of(id.node, id.body) else {
            return Vec::new();
        };
        let mesh = part.mesh();
        let Some(boundary) = mesh.boundaries.get(id.boundary) else {
            return Vec::new();
        };
        let place = placement(display, part);
        boundary
            .points
            .iter()
            .filter_map(|&index| mesh.positions.get(index as usize).copied())
            .map(place)
            .collect()
    }

    /// **The nearest drawn edge to a cursor, when one is near enough
    /// to beat the face behind it** — the edge half of the pick path,
    /// as a typed layer-boundary service beside the ray→face one.
    ///
    /// # Why this one takes a cursor and not a ray
    ///
    /// An edge has no area on screen: a ray through a pixel misses it
    /// with probability one, so "what the cursor is aiming at" is a
    /// question about PROXIMITY IN THE PICTURE and cannot be asked of
    /// a ray. The measure is therefore pixels
    /// ([`EDGE_PICK_RADIUS_PX`]), which is also what makes the rule
    /// feel the same on a dense model and a coarse one.
    ///
    /// # The mechanism, and what it costs
    ///
    /// The cursor's ray picks a face first, and that answer SEEDS the
    /// search: only the edges of the bodies the cursor is actually over
    /// are measured — one body ordinarily, and every body a
    /// tie names, in the tie's order. That is cheap (those bodies'
    /// polylines, not the document's) and it is what makes the answer
    /// an edge OF the surface under the cursor rather than of whatever
    /// else happens to project nearby. The price, stated because it is a real limit rather
    /// than an oversight: an edge is reachable only where its own body
    /// is — a cursor just OUTSIDE a silhouette, over the background,
    /// picks nothing even when the silhouette edge is one pixel away.
    ///
    /// **So the catch band is two-sided in the interior and one-sided
    /// at a silhouette**, which is a real difference in feel rather
    /// than a rounding detail: an interior edge is catchable across
    /// `2 x EDGE_PICK_RADIUS_PX` (both sides have body behind them to
    /// seed the search), a silhouette edge only across
    /// `EDGE_PICK_RADIUS_PX` on its inward side. Widening it would
    /// mean offering candidates with no face pick to seed them — a
    /// search over every drawn body, and a different mechanism. The
    /// cursor walk runs that search only where a profile's outline is
    /// in the contest ([`PickIndex::near`]), which this door never
    /// offers.
    ///
    /// The nearest candidate is then checked for OCCLUSION, because
    /// screen distance alone cannot tell the near edge of a box from
    /// its far one: the ray through the candidate's own pixel is
    /// re-picked against everything drawn, and a candidate the surface
    /// hides is rejected rather than selected through the solid.
    ///
    /// **Hidden is the kernel's band order, not a margin.** The chord
    /// point the probe ray passes nearest is offered to the kernel
    /// beside every drawn face's crossing (`mark_in_front`), and the
    /// edge is hidden exactly when the band orders a face in front of
    /// it. The point lies on the chord's own triangles — and at an end,
    /// on that end's whole fan — so its own faces never hide it, at any
    /// grazing angle.
    ///
    /// Determinism: the candidates within the radius are ordered by
    /// `(pixel distance, body's place in the seed, boundary position,
    /// segment position)` — a
    /// TOTAL order over pixels, which is this door's own and not the
    /// kernel's, so two edges meeting at the cursor answer the earlier
    /// one every time — and the answer is the first of them the solid
    /// does not hide. The face pick has no such key: where its
    /// candidates tie it refuses, and an edge is what a cursor on a
    /// shared edge means anyway (below).
    ///
    /// **A tie between faces does not refuse here.** The
    /// seed is the front set ([`PickIndex::front_of`]), and the cursors
    /// where the face pick ties are exactly the cursors an edge is
    /// aimed with — a shared edge's own pixels, or the coincident faces
    /// of two parts. The face answer is where the tie costs something
    /// ([`PickIndex::hovered_for`]).
    ///
    /// # Errors
    ///
    /// [`PickError`]: the camera's refusal for a cursor the viewport
    /// cannot un-project, or the hit-test service's — less the
    /// tie.
    pub fn edge_at_for(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
    ) -> Result<Option<EdgePick>, PickError> {
        let front = self.seed(eval, camera, viewport, cursor, display)?;
        let edges = Lines {
            front: &front,
            edges: true,
            outlines: false,
            datums: false,
        };
        Ok(
            match self.near(eval, camera, viewport, cursor, display, edges)? {
                Some(Near::Edge(edge)) => Some(edge),
                Some(Near::Outline(_) | Near::Datum(_)) | None => None,
            },
        )
    }

    /// **Where on a profile's outline a cursor is**: the profile
    /// [`PickIndex::hovered_for`] answers for the same cursor, with the
    /// loop and the polyline segment of its drawing the cursor was
    /// nearest — the same measurement, occlusion and radius, so the
    /// segment is the one the pick chose. `None` where the cursor
    /// means anything other than a profile.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::hovered_for`].
    pub fn profile_pick_for(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
        kinds: PickKinds,
    ) -> Result<Option<OutlinePick>, PickError> {
        if !kinds.admits(PickedKind::Outline) {
            return Ok(None);
        }
        let front = self.seed(eval, camera, viewport, cursor, display)?;
        let lines = Lines {
            front: &front,
            edges: kinds.admits(PickedKind::Edge),
            outlines: true,
            datums: kinds.admits(PickedKind::Datum),
        };
        Ok(
            match self.near(eval, camera, viewport, cursor, display, lines)? {
                Some(Near::Outline(pick)) => Some(pick),
                Some(Near::Edge(_) | Near::Datum(_)) | None => None,
            },
        )
    }

    /// **The faces under a cursor**, whichever entity the priority rule
    /// would answer with — the ray path's own answer, un-narrowed:
    /// empty for a miss, one face ordinarily, and the whole
    /// TIE where the kernel refuses to name one of them.
    ///
    /// The door the GPU id buffer's cross-check reads
    /// (`crate::idpass::compare`): that comparison's subject is the
    /// PATCH under the cursor, because a patch id is the only thing an
    /// id buffer can answer, so the ray side has to answer the same
    /// question. The hover cannot stand in for it — once the priority
    /// rule can answer with an EDGE, comparing the hover against a
    /// patch name compares two different questions and reports a
    /// disagreement that is not one.
    ///
    /// **The tie is an answer here, not a refusal**, which is why this
    /// door hands back a list: the comparison's question is what the
    /// ray path SAYS about this cursor, and "these two faces, and
    /// nothing to choose between them" is what it says. The click path
    /// is where a tie costs a selection ([`PickIndex::op_under`]).
    ///
    /// # Errors
    ///
    /// As [`PickIndex::edge_at_for`], less the tie.
    pub fn faces_under_cursor(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
    ) -> Result<Vec<FaceSelection>, PickError> {
        let selection = |hit: PickHit| FaceSelection {
            name: hit.name,
            node: hit.node,
            body: hit.body,
        };
        Ok(self
            .seed(eval, camera, viewport, cursor, display)?
            .into_iter()
            .map(selection)
            .collect())
    }

    /// **What is in front on `ray`**: the kernel's front over everything
    /// drawn (`pick_front`) — empty for a miss, one hit when it names
    /// one face, and every tied face when it names several.
    ///
    /// A tie is not a refusal here, because the question is not which
    /// face the ray met: the set is what names the bodies the edge
    /// search is over. Only a caller whose own answer IS a face refuses
    /// on a set of several ([`PickIndex::hovered_for`]).
    ///
    /// # Errors
    ///
    /// [`HitTestError`] from `pick_front`.
    fn front_of(
        &self,
        eval: &Evaluation<f64>,
        ray: &Ray,
        display: &DisplayView,
    ) -> Result<Vec<PickHit>, HitTestError> {
        // standing-read: admitted — the front set's read; the same argument as `pick_face`'s above
        pick_front(eval, &self.drawn_targets(display), ray)
    }

    /// The ray path's answer for a cursor: the un-projection and the
    /// front set, in one place because three doors above open with
    /// exactly these two steps and a fourth spelling is how they come
    /// to disagree about which ray a cursor names.
    ///
    /// **The seed is the front set, not a pick** —
    /// [`PickIndex::front_of`], through the same door the occlusion
    /// probe reads. A cursor on a shared edge is exactly the pixel a
    /// user aims an EDGE with, and it is also where the face pick
    /// ties; seeding on the face answer would refuse the edge search
    /// before it ran, on the cursors it matters most on. So the tie
    /// rides along and only the callers whose answer is a face raise
    /// it.
    ///
    /// Empty where a held body is in front ([`PickIndex::held`]).
    fn seed(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
    ) -> Result<Vec<PickHit>, PickError> {
        let ray = camera
            .ray_through(cursor, viewport)
            .map_err(PickError::Camera)?;
        let front = self
            .front_of(eval, &ray, display)
            .map_err(PickError::HitTest)?;
        let blocked = (self.held_at(&ray, display))
            .is_some_and(|(_, held)| front.iter().all(|hit| held < hit.t));
        Ok(if blocked { Vec::new() } else { front })
    }

    /// **The node whose held body the cursor is on**, with nothing in front
    /// of it.
    fn on_held(
        &self,
        front: &[PickHit],
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
    ) -> Result<Option<RecipeNodeId>, PickError> {
        if !front.is_empty() || self.held.is_empty() {
            return Ok(None);
        }
        let ray = camera
            .ray_through(cursor, viewport)
            .map_err(PickError::Camera)?;
        Ok(self.held_at(&ray, display).map(|(node, _)| node))
    }

    /// **The frame this index draws `node`'s one body at** in its
    /// space; `None` where `node` draws no part or several.
    fn one_body_frame(&self, node: RecipeNodeId) -> Option<Frame> {
        let mut parts = self.every().filter(|part| part.node() == node);
        let part = parts.next()?;
        parts.next().is_none().then(|| as_frame(in_space_of(part)))
    }

    /// [`PickIndex::edge_at_for`] with nothing hidden or free-moved.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::edge_at_for`].
    pub fn edge_at(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
    ) -> Result<Option<EdgePick>, PickError> {
        self.edge_at_for(eval, camera, viewport, cursor, &DisplayView::none())
    }

    /// **What the cursor is over**: the edge or the committed
    /// profile outline nearer the cursor within
    /// [`EDGE_PICK_RADIUS_PX`], the edge at a tie, where `kinds` admits
    /// it; else the face when `kinds` admits faces; else nothing.
    ///
    /// The pick-priority rule lives here, in one place, so the hover
    /// op and the select op cannot disagree about which entity a
    /// cursor means — and so a tool that needs one kind narrows the
    /// rule ([`PickKinds`]) instead of re-deciding it.
    ///
    /// **A vertex the aim asks for comes first**: the nearest one the
    /// solid does not hide, within [`SEAT_VERTEX_PICK_RADIUS_PX`] over a
    /// face or over nothing; where an edge wins the cursor, within a
    /// third of its drawn length, an end of it measured along it, so the
    /// edge keeps its middle third however it bends; where a datum's
    /// square does, within [`VERTEX_PICK_RADIUS_PX`].
    ///
    /// **This is where the tie costs an answer**, and only
    /// after the priority rule has run: an edge within the radius is
    /// what the cursor means whether or not the faces behind it tie,
    /// and the refusal is raised only for the cursor whose answer
    /// would have been a FACE.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::edge_at_for`], plus
    /// [`HitTestError::Ambiguous`] for a cursor whose answer is a
    /// face the door will not name.
    pub fn hovered_for<'a>(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
        aim: impl Into<Aim<'a>>,
    ) -> Result<Option<Hovered>, PickError> {
        let Aim { kinds, vertices } = aim.into();
        let front = self.seed(eval, camera, viewport, cursor, display)?;
        let lines = Lines {
            front: &front,
            edges: kinds.admits(PickedKind::Edge),
            outlines: kinds.admits(PickedKind::Outline),
            datums: kinds.admits(PickedKind::Datum),
        };
        let near = if front.is_empty() && !lines.outlines && !lines.datums {
            None
        } else {
            self.near(eval, camera, viewport, cursor, display, lines)?
        };
        let along = match &near {
            Some(Near::Edge(edge)) => Some(self.run_px(camera, viewport, cursor, display, edge)?),
            _ => None,
        };
        let reach = match (&near, &along) {
            (None, _) => SEAT_VERTEX_PICK_RADIUS_PX,
            (_, Some(run)) => {
                (run.length() / 3.0).clamp(VERTEX_PICK_RADIUS_PX, SEAT_VERTEX_PICK_RADIUS_PX)
            }
            (Some(_), None) => VERTEX_PICK_RADIUS_PX,
        };
        let asked = Asked {
            vertices,
            reach,
            along,
        };
        if let Some(vertex) = self.vertex_within(eval, camera, viewport, cursor, display, &asked)? {
            return Ok(Some(Hovered::Vertex(vertex)));
        }
        match near {
            Some(Near::Edge(edge)) => {
                if kinds.admits(PickedKind::Vertex)
                    && let Some(vertex) =
                        self.vertex_near(eval, camera, viewport, cursor, display, &edge)?
                {
                    return Ok(Some(Hovered::Vertex(vertex)));
                }
                return Ok(Some(Hovered::Edge(edge.selection())));
            }
            Some(Near::Outline(pick)) => return Ok(Some(Hovered::Outline(pick.node))),
            Some(Near::Datum(node)) => return Ok(Some(Hovered::Datum(node))),
            None => {}
        }
        if let Some(node) = self.on_held(&front, camera, viewport, cursor, display)? {
            return Err(PickError::NotYet { node });
        }
        if front.is_empty() {
            return Ok(None);
        }
        if !kinds.admits(PickedKind::Face) {
            // The ray met a body, but no edge won it and this caller
            // cannot use a face: the honest answer is that nothing the
            // cursor can mean is here, not the face it did not aim at.
            return Ok(None);
        }
        match <[PickHit; 1]>::try_from(front) {
            Ok([hit]) => Ok(Some(Hovered::Face(FaceSelection {
                name: hit.name,
                node: hit.node,
                body: hit.body,
            }))),
            // The answer being asked for IS a face, and the door names
            // several it cannot order: this is where the refusal
            // belongs, after the edge rule has had the cursor.
            Err(hits) => Err(PickError::HitTest(HitTestError::Ambiguous { hits })),
        }
    }

    /// [`PickIndex::hovered_for`] with nothing hidden or free-moved.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::edge_at_for`].
    pub fn hovered_at(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
    ) -> Result<Option<Hovered>, PickError> {
        self.hovered_for(
            eval,
            camera,
            viewport,
            cursor,
            &DisplayView::none(),
            PickKinds::Any,
        )
    }

    /// **How far along `edge`, as it is drawn, the cursor is from each of
    /// its ends**, in pixels: a leg with an end off every pixel counts
    /// for nothing.
    fn run_px(
        &self,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
        edge: &EdgePick,
    ) -> Result<Run, PickError> {
        let polyline = self.edge_polyline_for(edge.id(), display);
        let ends = [polyline.first().copied(), polyline.last().copied()];
        let Some(aspect) = viewport.aspect() else {
            return Ok(Run {
                ends,
                to: [0.0, 0.0],
            });
        };
        let pixels = polyline
            .into_iter()
            .map(|at| pixel_of(camera, viewport, aspect, at, (edge.node, edge.body)))
            .collect::<Result<Vec<_>, _>>()?;
        let mut length = 0.0;
        // How far off the cursor is from the nearest leg, and how far along
        // the edge that is.
        let mut nearest = (f64::INFINITY, 0.0);
        for leg in pixels.windows(2) {
            let &[Some(a), Some(b)] = leg else {
                continue;
            };
            let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
            let span = libm::hypot(dx, dy);
            let along = if span > 0.0 {
                (((cursor[0] - a[0]) * dx + (cursor[1] - a[1]) * dy) / span).clamp(0.0, span)
            } else {
                0.0
            };
            let share = if span > 0.0 { along / span } else { 0.0 };
            let off = libm::hypot(a[0] + dx * share - cursor[0], a[1] + dy * share - cursor[1]);
            if off < nearest.0 {
                nearest = (off, length + along);
            }
            length += span;
        }
        Ok(Run {
            ends,
            to: [nearest.1, length - nearest.1],
        })
    }

    /// **The nearest vertex `asked` for that the cursor reaches
    /// ([`Asked::reaches`]) and the solid does not hide**, the earlier in
    /// the list at a tie.
    fn vertex_within(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
        asked: &Asked<'_>,
    ) -> Result<Option<VertexSelection>, PickError> {
        let Some(aspect) = viewport.aspect() else {
            return Ok(None);
        };
        let mut near = Vec::new();
        for vertex in asked.vertices {
            let Some((part, at, _)) = self.drawn_vertex(vertex, display) else {
                continue;
            };
            let on = (vertex.node, vertex.body);
            let drawn = placement(display, part)(at);
            let Some(pixel) = pixel_of(camera, viewport, aspect, drawn, on)? else {
                continue;
            };
            let distance = libm::hypot(pixel[0] - cursor[0], pixel[1] - cursor[1]);
            if asked.reaches(drawn, distance) {
                near.push((distance, pixel, vertex, part, at));
            }
        }
        near.sort_by(|(a, ..), (b, ..)| a.total_cmp(b));
        for (_, pixel, vertex, part, point) in near {
            let ray =
                camera
                    .ray_through(pixel, viewport)
                    .map_err(|error| PickError::Projection {
                        node: vertex.node,
                        body: Some(vertex.body),
                        error,
                    })?;
            let mark = Mark {
                on: Some(drawn_target(display, part)),
                point,
            };
            if self.sees(eval, display, &ray, &mark)? {
                return Ok(Some(vertex.clone()));
            }
        }
        Ok(None)
    }

    /// **The end of `edge` within [`VERTEX_PICK_RADIUS_PX`] of the
    /// cursor**, the nearer where both are, as the vertex it is; `None`
    /// where neither end is that near or has a pixel. The edge has
    /// already won the cursor (occlusion included), so its end is what
    /// the cursor means where it is that near.
    fn vertex_near(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
        edge: &EdgePick,
    ) -> Result<Option<VertexSelection>, PickError> {
        let Some(aspect) = viewport.aspect() else {
            return Ok(None);
        };
        let Some(part) = self.part_of(edge.node, edge.body) else {
            return Ok(None);
        };
        let mesh = part.mesh();
        let Some(boundary) = mesh.boundaries.get(edge.boundary) else {
            return Ok(None);
        };
        let place = placement(display, part);
        let mut nearest: Option<(f64, usize)> = None;
        for (end, index) in [boundary.points.first(), boundary.points.last()]
            .into_iter()
            .enumerate()
        {
            let Some(&position) = index.and_then(|&i| mesh.positions.get(i as usize)) else {
                continue;
            };
            let drawn = place(position);
            let on = (edge.node, edge.body);
            let Some(pixel) = pixel_of(camera, viewport, aspect, drawn, on)? else {
                continue;
            };
            let distance = libm::hypot(pixel[0] - cursor[0], pixel[1] - cursor[1]);
            if distance <= VERTEX_PICK_RADIUS_PX && nearest.is_none_or(|(best, _)| distance < best)
            {
                nearest = Some((distance, end));
            }
        }
        let Some((_, end)) = nearest else {
            return Ok(None);
        };
        let names = part
            .boundary_end_names(eval, edge.boundary)
            .map_err(|error| PickError::VertexName(VertexNameFault::Lookup(error)))?;
        let Some(names) = names else {
            return Ok(None);
        };
        let [start, finish] = names;
        let name = if end == 0 { start } else { finish }
            .map_err(|error| PickError::VertexName(VertexNameFault::Unnamed(error)))?;
        Ok(Some(VertexSelection {
            name,
            node: edge.node,
            body: edge.body,
        }))
    }

    /// **The nearest drawn line within the pick radius that the solid
    /// does not hide** — a body edge or a profile's drawn outline
    /// ([`PickIndex::drawn_outline`]), whichever `lines` offers — or
    /// `None`. See
    /// [`PickIndex::edge_at_for`] for the whole argument; this is the
    /// one walk both kinds of line go through, so they meet one
    /// distance contest, one tie rule and one occlusion test.
    ///
    /// **Which body edges are offered.** The edges of the bodies
    /// `lines.front` names, as [`PickIndex::edge_at_for`] argues — and, when
    /// an outline is offered, every drawn body's. An outline needs no
    /// face to seed it, so without that an outline lying along a
    /// silhouette would be offered off the body where its own rim is
    /// not, and would win there by default rather than by the contest.
    fn near(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        cursor: [f64; 2],
        display: &DisplayView,
        lines: Lines<'_>,
    ) -> Result<Option<Near>, PickError> {
        // The caller un-projected a ray through this cursor already,
        // and that refuses first for a viewport with no area.
        let Some(aspect) = viewport.aspect() else {
            return Ok(None);
        };
        let project = |world: Point3<f64>,
                       (node, body): (RecipeNodeId, Option<u32>)|
         -> Result<Projected, PickError> {
            Ok(camera
                .project(world, aspect)
                .map_err(|error| PickError::Projection { node, body, error })?
                .and_then(|ndc| viewport.cursor_of([ndc[0], ndc[1]]))
                .map(|pixel| (world, pixel)))
        };
        // One candidate per line — its own nearest segment — rather
        // than one per segment: a curved edge's chords all lie near the
        // cursor together, and the question being asked is which LINE
        // the cursor means.
        //
        // Each chord point is projected once, then the segments walked
        // over the result. A chord point on or behind the eye plane has
        // no pixel, so a segment with such an endpoint is not offered:
        // measuring it would need clipping, and a line running through
        // the eye is not something a cursor is aiming at.
        let mut candidates: Vec<(Line, Candidate)> = Vec::new();
        // A datum is measured at the size this camera draws it.
        let outlines = self.drawn_outlines(display, crate::screen::view_of(camera, viewport).ok());
        if lines.outlines || lines.datums {
            for (rank, (node, datum, loops)) in outlines.iter().enumerate() {
                let (node, datum) = (*node, *datum);
                if !(if datum { lines.datums } else { lines.outlines }) {
                    continue;
                }
                let mut best: Option<Candidate> = None;
                for (lp, points) in loops.iter().enumerate() {
                    let projected = points
                        .iter()
                        .map(|&world| project(world, (node, None)))
                        .collect::<Result<Vec<_>, _>>()?;
                    // The loop's position rides as the candidate's
                    // `boundary`, the tie-break's coordinate.
                    if let Some(found) = best_segment(cursor, lp, &projected)
                        && best
                            .as_ref()
                            .is_none_or(|best| found.distance < best.distance)
                    {
                        best = Some(found);
                    }
                }
                candidates.extend(best.map(|found| (Line::Outline(rank), found)));
            }
        }
        // The front set's parts, once each, in the set's order; then,
        // where an outline is in the contest, every other drawn part.
        let mut bodies: Vec<&NodePick> = Vec::new();
        if lines.edges {
            let fronted = lines
                .front
                .iter()
                .filter_map(|hit| self.part_of(hit.node, hit.body));
            let every = self.parts.iter().filter(|_| !candidates.is_empty());
            for part in fronted.chain(every) {
                if bodies
                    .iter()
                    .all(|held| (held.node(), held.body()) != (part.node(), part.body()))
                {
                    bodies.push(part);
                }
            }
        }
        for (rank, part) in bodies.iter().enumerate() {
            let (node, body) = (part.node(), part.body());
            let mesh = part.mesh();
            let place = placement(display, part);
            for id in self.edges_in(node, body) {
                let Some(boundary) = mesh.boundaries.get(id.boundary) else {
                    continue;
                };
                let projected = boundary
                    .points
                    .iter()
                    .map(|&index| match mesh.positions.get(index as usize) {
                        Some(&position) => project(place(position), (node, Some(body))),
                        None => Ok(None),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                candidates.extend(
                    best_segment(cursor, id.boundary, &projected)
                        .map(|found| (Line::Edge(rank), found)),
                );
            }
        }
        // The tie-break, stated once: nearest first; then a body edge
        // before an outline, since an extruded profile's outline lies
        // on its own rim and the rim is what a cursor there can use;
        // then the body earlier in `bodies` or the outline earlier in
        // the document; then the earlier boundary or loop; then the
        // earlier segment. All integers after the first, and the first
        // is a distance [`best_segment`] admitted, so it is finite.
        candidates.sort_by(|(left_line, left), (right_line, right)| {
            left.distance
                .partial_cmp(&right.distance)
                .unwrap_or(core::cmp::Ordering::Equal)
                .then((*left_line, left.boundary, left.segment).cmp(&(
                    *right_line,
                    right.boundary,
                    right.segment,
                )))
        });
        for (line, candidate) in candidates {
            // Occlusion: the ray through this candidate's own pixel,
            // picked against everything drawn. A candidate the solid
            // hides is not what the cursor is aiming at however near
            // it projects — and the walk CONTINUES past it, because
            // the line behind a face and the line in front of it are
            // both near the same cursor exactly when a body is seen
            // through its own silhouette.
            let (node, body) = match line {
                Line::Edge(rank) => (bodies[rank].node(), Some(bodies[rank].body())),
                Line::Outline(rank) => (outlines[rank].0, None),
            };
            let ray = camera
                .ray_through(candidate.pixel, viewport)
                .map_err(|error| PickError::Projection { node, body, error })?;
            let [a, b] = candidate.ends;
            let (s, point) = ray_segment_closest(&ray, a, b);
            // The chord point, offered to the kernel's band order beside
            // every drawn face: a body edge's in its part's own
            // coordinates (`chord_mark`), an outline's where the picture
            // draws it. A point lies on its own faces, and a profile
            // drawn on a face lies on that face, to within rounding, so
            // neither is hidden by it.
            let mark = match line {
                Line::Edge(rank) => chord_mark(bodies[rank], &candidate, s, display),
                Line::Outline(_) => Mark { on: None, point },
            };
            if !self.sees(eval, display, &ray, &mark)? {
                continue;
            }
            return Ok(Some(match line {
                Line::Outline(rank) => match &outlines[rank] {
                    (node, true, _) => Near::Datum(*node),
                    (node, false, _) => Near::Outline(OutlinePick {
                        node: *node,
                        loop_: candidate.boundary,
                        segment: candidate.segment,
                    }),
                },
                Line::Edge(rank) => {
                    let part = bodies[rank];
                    let id = EdgeId {
                        node: part.node(),
                        body: part.body(),
                        boundary: candidate.boundary,
                    };
                    // The loud unnamed-entity arm reaches the caller as
                    // a refusal, not as a silent miss. The address arms
                    // cannot fire here — this id was built from
                    // `edges_in`'s own window — and are reported rather
                    // than swallowed.
                    let name = self.edge_name_of(id).map_err(PickError::EdgeName)?.clone();
                    Near::Edge(EdgePick {
                        name,
                        node: id.node,
                        body: id.body,
                        boundary: candidate.boundary,
                        distance_px: candidate.distance,
                        point,
                    })
                }
            }));
        }
        Ok(None)
    }

    /// **The outline the picture draws of profile `node`**: the edit
    /// preview's where `display` says the node is drawn by one
    /// ([`DisplayView::previewed_profile`]), else its committed
    /// outline as `display` shows it ([`DisplayView::outline`]: none
    /// where it is hidden, under its space's frame where that is
    /// moved). What the pick measures a cursor against and what the
    /// profile marks light. A datum's is sized as `display` is seen
    /// ([`DisplayView::screen`], [`crate::sketch::ShownDatum::sized`]).
    pub fn drawn_outline<'a>(
        &'a self,
        node: RecipeNodeId,
        display: &'a DisplayView,
    ) -> Cow<'a, [Vec<Point3<f64>>]> {
        self.drawings_of(node, display)
            .into_iter()
            .next()
            .unwrap_or(Cow::Borrowed(&[][..]))
    }

    /// **Every drawing of `node`'s outline the pick measures**, one per
    /// place the picture draws it (a profile shown through two copies is
    /// drawn at both), as `display` shows each; [`PickIndex::drawn_outline`]
    /// is the first.
    pub fn drawings_of<'a>(
        &'a self,
        node: RecipeNodeId,
        display: &'a DisplayView,
    ) -> Vec<Cow<'a, [Vec<Point3<f64>>]>> {
        self.drawn_outlines(display, display.screen)
            .into_iter()
            .filter(|(drawn, _, _)| *drawn == node)
            .map(|(_, _, loops)| loops)
            .collect()
    }

    /// **Every profile outline the picture draws**, by node
    /// ([`PickIndex::drawn_outline`]): the committed ones in document
    /// order, the previewed node's in its committed one's place, or
    /// last where the index holds no committed outline of it. A datum's
    /// is sized against `screen` ([`crate::sketch::ShownDatum::sized`]).
    fn drawn_outlines<'a>(
        &'a self,
        display: &'a DisplayView,
        screen: Option<crate::screen::View>,
    ) -> Vec<DrawnOutline<'a>> {
        // Each committed outline is its own drawing: a profile or datum
        // shown through two copies is drawn, and picked, at both.
        // The edit preview is drawn by the preview lane, as it stands.
        let mut drawn: Vec<DrawnOutline<'a>> = self
            .outlines
            .iter()
            .filter_map(|outline| {
                if let Some(datum) = &outline.datum {
                    let sized = crate::sketch::shown_datum(datum, display)?.sized(screen);
                    return Some((outline.node, true, Cow::Owned(sized)));
                }
                let loops = match &display.previewed_profile {
                    Some(previewed) if previewed.node == outline.node => {
                        Cow::Borrowed(previewed.outline.as_slice())
                    }
                    _ => display.outline(
                        outline.node,
                        outline.frame,
                        outline.copy,
                        &outline.loops,
                    )?,
                };
                Some((outline.node, false, loops))
            })
            .collect();
        if let Some(previewed) = &display.previewed_profile
            && !drawn.iter().any(|(node, _, _)| *node == previewed.node)
        {
            drawn.push((
                previewed.node,
                false,
                Cow::Borrowed(previewed.outline.as_slice()),
            ));
        }
        drawn
    }

    /// **The whole cursor path, as one function**: a cursor action
    /// becomes the session operation it denotes.
    ///
    /// The chain is un-projection ([`Camera::ray_through`]) → the ray
    /// service → the edge-priority rule → a typed op. It is one
    /// function so that the shipped path and the tested path are the
    /// same path: a headless test names an action and reads the op,
    /// exactly as the viewport does.
    ///
    /// Which entity a cursor denotes is [`PickIndex::hovered_for`]'s
    /// answer, so hovering and clicking cannot disagree about it: an
    /// edge or a profile outline within [`EDGE_PICK_RADIUS_PX`] beats
    /// the face behind it, and everywhere else the face wins.
    ///
    /// A [`PickAction::Select`] that hits nothing clears the
    /// selection — clicking empty space is how a user says "nothing",
    /// and the alternative (a click that silently keeps the old
    /// selection) makes the highlight lie about what is selected.
    ///
    /// # Errors
    ///
    /// [`PickError`]: the camera's refusal for a cursor the viewport
    /// cannot un-project, the hit-test service's, or a click on a body
    /// whose node has no result yet.
    pub fn op_for(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        action: PickAction,
    ) -> Result<SessionOp, PickError> {
        self.op_under(
            eval,
            camera,
            viewport,
            action,
            &DisplayView::none(),
            PickKinds::Any,
        )
    }

    /// [`PickIndex::op_for`] under a display view and a kind filter —
    /// the whole cursor path with hide, free-move and an open tool's
    /// needs applied, which is the one the application drives.
    ///
    /// `aim` is the caller's half of the priority rule and reaches
    /// it through [`PickIndex::hovered_for`], the one door that
    /// decides which entity a cursor means; see [`PickKinds`] for why
    /// a tool gets a say.
    ///
    /// # Errors
    ///
    /// As [`PickIndex::op_for`].
    pub fn op_under<'a>(
        &self,
        eval: &Evaluation<f64>,
        camera: &Camera,
        viewport: ViewportSize,
        action: PickAction,
        display: &DisplayView,
        aim: impl Into<Aim<'a>>,
    ) -> Result<SessionOp, PickError> {
        let cursor = match action {
            PickAction::ClearHover => return Ok(SessionOp::Hover(None)),
            PickAction::Hover(cursor) | PickAction::Select(cursor) => cursor,
        };
        let hovered = match self.hovered_for(eval, camera, viewport, cursor, display, aim) {
            // Nothing there is lit; a click there says why.
            Err(PickError::NotYet { .. }) if matches!(action, PickAction::Hover(_)) => None,
            hovered => hovered?,
        };
        Ok(match action {
            PickAction::Hover(_) => SessionOp::Hover(hovered),
            // select-pick: admitted — the viewport pick itself
            PickAction::Select(_) => SessionOp::Select(match hovered {
                Some(hovered) => hovered.selection(),
                None => Selection::None,
            }),
            PickAction::ClearHover => SessionOp::Hover(None),
        })
    }
}

/// How far below `|d|^2 |e|^2` the ray/segment denominator counts as
/// cancellation noise rather than a crossing — see
/// [`ray_segment_closest`].
///
/// Eyeballed at a dozen decimal digits below the operands' own scale,
/// which leaves f64's ~16 room to spare: it is a floor on "this
/// arithmetic still means something", not a tuned constant, and the
/// answer on either side of it is the same segment endpoint.
const PARALLEL_REL: f64 = 1.0e-12;

/// **A cursor on a profile's drawn outline** ([`PickIndex::profile_pick_for`]):
/// the profile, the loop of its drawing, and the segment of that loop's
/// polyline the cursor was nearest (its index in
/// [`crate::sketch::PreviewLoop::points`], the segment starting there).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutlinePick {
    /// The profile node.
    pub node: RecipeNodeId,
    /// The loop, in the order its drawing lists them.
    pub loop_: usize,
    /// The polyline segment, by the point it starts at.
    pub segment: usize,
}

/// A successful edge pick: the stable name, where it was drawn, and
/// how near the cursor came. No arena key — the name IS the reference
/// selection state holds (G1).
///
/// No `PartialEq`: the hit point is float geometry, and `PickHit` — the
/// face pick this is the twin of — states the same by carrying none.
#[derive(Clone, Debug)]
pub struct EdgePick {
    /// The picked edge's stable name.
    pub name: StableName,
    /// The node whose body was hit.
    pub node: RecipeNodeId,
    /// The output body index within that node's value.
    pub body: u32,
    /// The polyline's position in that body's tessellation — a display
    /// coordinate, valid for the generation this index was built under.
    pub boundary: usize,
    /// How far the cursor was from the drawn edge, in physical pixels.
    /// At most [`EDGE_PICK_RADIUS_PX`], by construction.
    pub distance_px: f64,
    /// The point on the edge the cursor was aiming at.
    pub point: Point3<f64>,
}

impl EdgePick {
    /// This pick's drawn-edge address.
    pub fn id(&self) -> EdgeId {
        EdgeId {
            node: self.node,
            body: self.body,
            boundary: self.boundary,
        }
    }

    /// This pick as the selection value the session holds.
    pub fn selection(&self) -> EdgeSelection {
        EdgeSelection {
            name: self.name.clone(),
            node: self.node,
            body: self.body,
        }
    }
}

/// **A drawn chord's point as a [`Mark`]**: `a + (b − a)·s` over the
/// chord's two mesh positions, in its part's own coordinates, offered
/// under the map the picture draws the part with — so its own faces,
/// which share those positions, read it on their own triangles.
fn chord_mark<'a>(
    part: &'a NodePick,
    candidate: &Candidate,
    s: f64,
    display: &DisplayView,
) -> Mark<'a> {
    let mesh = part.mesh();
    let ends = mesh
        .boundaries
        .get(candidate.boundary)
        .and_then(|boundary| {
            boundary
                .points
                .get(candidate.segment..candidate.segment + 2)
        })
        .and_then(|pair| {
            let at = |index: u32| mesh.positions.get(index as usize).copied();
            Some([at(pair[0])?, at(pair[1])?])
        });
    let Some([a, b]) = ends else {
        // [`best_segment`] offers only a segment whose two chord points
        // both projected, and the walk projects a point only off its
        // own boundary's index into the mesh's positions.
        unreachable!("a candidate's chord is two points of its own boundary");
    };
    Mark {
        on: Some(drawn_target(display, part)),
        point: a + (b - a) * s,
    }
}

/// **Where a drawn point of `(node, body)` lands on the viewport**, in
/// physical pixels; `None` on or behind the eye plane.
fn pixel_of(
    camera: &Camera,
    viewport: ViewportSize,
    aspect: f64,
    at: Point3<f64>,
    (node, body): (RecipeNodeId, u32),
) -> Result<Option<[f64; 2]>, PickError> {
    Ok(camera
        .project(at, aspect)
        .map_err(|error| PickError::Projection {
            node,
            body: Some(body),
            error,
        })?
        .and_then(|ndc| viewport.cursor_of([ndc[0], ndc[1]])))
}

/// **How far along a drawn edge the cursor is from its ends**
/// ([`PickIndex::run_px`]).
struct Run {
    /// The edge's two ends where the picture draws them.
    ends: [Option<Point3<f64>>; 2],
    /// The pixels from the cursor's place on the edge to each.
    to: [f64; 2],
}

impl Run {
    /// How long the edge is drawn, in pixels.
    fn length(&self) -> f64 {
        self.to[0] + self.to[1]
    }
}

/// **The vertices a seat asks for, and how far off each is taken from**
/// ([`PickIndex::hovered_for`]).
struct Asked<'a> {
    vertices: &'a [VertexSelection],
    /// The reach, in pixels.
    reach: f64,
    /// The edge that won the cursor, if one did.
    along: Option<Run>,
}

impl Asked<'_> {
    /// Whether the cursor, `distance` pixels off a vertex drawn at `at`,
    /// takes it: within the edge radius always, else within the reach, an
    /// end of the edge under the cursor measured along that edge, the
    /// shorter way round where a closed edge has it at both ends.
    fn reaches(&self, at: Point3<f64>, distance: f64) -> bool {
        let along = self.along.as_ref().and_then(|run| {
            (run.ends.iter().zip(run.to))
                .filter(|(end, _)| end.is_some_and(|end| end.equals_exactly(at)))
                .map(|(_, to)| to)
                .reduce(f64::min)
        });
        distance <= VERTEX_PICK_RADIUS_PX || along.unwrap_or(distance).max(distance) <= self.reach
    }
}

/// The best drawn edge segment a cursor found so far: how near it
/// came in pixels, which segment it was (the tie-break's coordinates),
/// the pixel to re-pick through for the occlusion check, and the
/// segment's endpoints where the picture draws them.
struct Candidate {
    distance: f64,
    boundary: usize,
    segment: usize,
    pixel: [f64; 2],
    ends: [Point3<f64>; 2],
}

/// The mean of `points`; `None` of none.
fn mean(points: &[Point3<f64>]) -> Option<Point3<f64>> {
    let n = points.len() as f64;
    let sum = points.iter().fold([0.0; 3], |acc, p| {
        [acc[0] + p.x, acc[1] + p.y, acc[2] + p.z]
    });
    (!points.is_empty()).then(|| Point3::new(sum[0] / n, sum[1] / n, sum[2] / n))
}

/// Where a drawn part's geometry actually lands: its own coordinates,
/// or those coordinates through the display map the display view puts
/// the owning node under ([`DisplayView::display_map`]).
///
/// One home for the displacement, because a highlight drawn at the
/// tessellated placement while the picture draws the probed one is a
/// mark on empty space.
fn placement(display: &DisplayView, part: &NodePick) -> impl Fn(Point3<f64>) -> Point3<f64> {
    let map = drawn(display, part);
    move |point| match &map {
        Some(map) => map.transform_point(point),
        None => point,
    }
}

impl PickIndex {
    /// Whether a body of `space` is drawn.
    pub(crate) fn draws_in(&self, space: VarId) -> bool {
        self.every()
            .any(|part| self.spaces.get(&part.node()) == Some(&space))
    }

    /// The corners of what is drawn in `spaces`, each part as `display`
    /// draws it; none of what it hides.
    pub(crate) fn corners_in_spaces(
        &self,
        display: &DisplayView,
        spaces: &[VarId],
    ) -> Vec<Point3<f64>> {
        self.every()
            .filter(|part| {
                !display.hides(part.node(), part.body())
                    && self
                        .spaces
                        .get(&part.node())
                        .is_some_and(|space| spaces.contains(space))
            })
            .flat_map(|part| {
                part.mesh()
                    .positions
                    .iter()
                    .copied()
                    .map(placement(display, part))
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

/// **Where an inserted space is drawn, clear of what is drawn**: the
/// display frame that steps `space`'s drawn bodies past everything else
/// drawn along [`crate::combine::STEP_DIRECTION`] by
/// [`crate::combine::clearance`] — its own width's gap past the far
/// side — each part as `display` draws it, measured off meshes cut for
/// their size ([`crate::combine::measured_at_scale`]). The spaces in
/// `ignored` are measured neither way: inserts still waiting for their
/// own frame. `None` where nothing else is drawn, `space` draws nothing,
/// it is clear already, or the picture does not build.
///
/// `run` is the run drawn, and what is drawn of a node that it has no
/// result for yet.
pub fn clear_of_drawn(
    (doc, eval, last): (&Doc<ProfileProgram>, &Evaluation<f64>, &LastDrawn),
    display: &DisplayView,
    space: VarId,
    ignored: &BTreeSet<VarId>,
    tol: Tol,
) -> Option<Frame> {
    // The drawn points of `space`, and of everything else, at `delta`.
    let points = |delta: f64| -> Result<_, ()> {
        let delta = DisplayTolerance::new(delta).map_err(drop)?;
        let index = PickIndex::build_in_steps(
            (doc, eval),
            PictureKey::of(Generation::FIRST, delta, crate::world::Shown::none()),
            tol,
            &mut PickMemo::new(),
            last,
            None,
        )
        .map_err(drop)?;
        let (mut inserted, mut others) = (Vec::new(), Vec::new());
        for part in index.every() {
            let at = index.spaces.get(&part.node()).copied();
            if display.hides(part.node(), part.body()) || at.is_some_and(|at| ignored.contains(&at))
            {
                continue;
            }
            let map = drawn(display, part);
            let into = if at == Some(space) {
                &mut inserted
            } else {
                &mut others
            };
            into.extend(
                part.mesh()
                    .positions
                    .iter()
                    .map(|&p| map.map_or(p, |map| map.transform_point(p))),
            );
        }
        Ok((inserted, others))
    };
    let ((inserted, others), chord) =
        crate::combine::measured_at_scale(points, |(a, b)| a.iter().chain(b).copied().collect())
            .ok()??;
    let inserted = bvh::Aabb::from_points(inserted)?;
    let others = bvh::Aabb::from_points(others)?;
    let step = crate::combine::clearance(
        others.max_x - inserted.min_x,
        inserted.max_x - inserted.min_x,
        chord,
        tol,
    );
    (step.is_finite() && step > 0.0 && others.max_x > inserted.min_x)
        .then(|| Frame::translation(crate::combine::STEP_DIRECTION.map(|d| d * step)))
}

/// **Where a drawn part's tessellation is drawn**: its body's frame
/// composed into its space ([`pncad::document::in_space`], the picture's
/// one composing door), then the display map the display view puts the
/// owning node under ([`DisplayView::display_map`]). `None` where it is
/// under neither,
/// so a part computed in its space's coordinates is drawn as tessellated.
fn drawn(display: &DisplayView, part: &NodePick) -> Option<Affine3<f64>> {
    crate::scene::composed(display.display_map(part.node()), in_space_of(part))
}

/// **A clearance witness's leg, where the picture draws it**: each end,
/// a point in the frame the pair was decided in (`computing`, the
/// operands' computing frame), composed into its space
/// ([`pncad::document::in_space`]) and moved by the free-move probe its
/// own seat's node is drawn under — so each end lands on its face as
/// that face is drawn.
pub(crate) fn witness_leg(
    display: &DisplayView,
    computing: &pncad::document::Framed<f64>,
    ends: [(RecipeNodeId, Point3<f64>); 2],
) -> [Point3<f64>; 2] {
    let placed = pncad::document::in_space(computing).map(|map| map.to_affine());
    ends.map(|(node, at)| {
        let in_space = placed.map_or(at, |placed| placed.transform_point(at));
        display
            .display_map(node)
            .map_or(in_space, |map| map.transform_point(in_space))
    })
}

/// **`part`'s pick target as the picture draws it**: under the display
/// map its node is drawn under ([`DisplayView::display_map`]), if any.
fn drawn_target<'a>(display: &DisplayView, part: &'a NodePick) -> PickTarget<'a> {
    part.target().drawn(display.display_map(part.node()))
}

/// **The node that a drawn body waits for** ([`PickIndex::waiting`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Waited {
    /// It is the last body of this node, which is being worked out again.
    Again(RecipeNodeId),
    /// It is what this node reads, which has had no body yet.
    First(RecipeNodeId),
}

impl Waited {
    /// The node being worked out.
    #[must_use]
    pub fn node(self) -> RecipeNodeId {
        match self {
            Self::Again(node) | Self::First(node) => node,
        }
    }
}

/// **A node drawn in place of those that read it and have no value**
/// ([`PickIndex::stands_in_for`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct InPlace<'a> {
    /// The node whose body is drawn.
    pub node: RecipeNodeId,
    /// The readers with no value, in document order; never empty.
    pub readers: &'a [RecipeNodeId],
}

impl InPlace<'_> {
    /// **The stand-in, said**: what the picture shows, and in place of
    /// what. `None` where `doc` holds the node, or all it stands in for,
    /// no longer.
    #[must_use]
    pub fn said(self, doc: &Doc<ProfileProgram>) -> Option<Sentence> {
        doc.node(self.node)?;
        let by = Speaker::of(doc);
        let readers: Vec<Sentence> = (self.readers.iter())
            .filter(|&&reader| doc.node(reader).is_some())
            .map(|&reader| pncad::document::sentence!(by.node(reader)))
            .collect();
        if readers.is_empty() {
            return None;
        }
        let mut said = pncad::document::sentence!("showing ", by.node(self.node), " in place of ");
        said.append(crate::nodes::listed_sentences(readers));
        Some(said)
    }
}

/// **One drawn body as the boxes about its faces**
/// ([`PickIndex::drawn_boxes`]).
#[derive(Debug, Clone)]
pub struct DrawnBoxes<'a> {
    /// The space it stands in, `None` where it is in none.
    pub space: Option<VarId>,
    /// What it stands in for, where it is a stand-in.
    pub stands_in: Option<InPlace<'a>>,
    /// What it waits for, where it is marked as waiting.
    pub waited: Option<Waited>,
    /// Per face, a box holding it, where the picture draws it.
    pub faces: Vec<FaceBox>,
}

/// One face of one part of an index, by position.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DrawnFace {
    part: usize,
    patch: usize,
}

/// A face, and the eight corners of a box holding it.
#[derive(Debug, Clone, Copy)]
pub struct FaceBox {
    /// The face.
    pub of: DrawnFace,
    /// Bit `k` of a corner's place is its side along axis `k` of the
    /// mesh's own coordinates.
    pub corners: [Point3<f64>; 8],
}

/// Per face of the part at `at`, the axis-aligned box about its
/// triangles, in the mesh's own coordinates.
fn face_boxes((at, part): (usize, &NodePick)) -> Vec<FaceBox> {
    let mesh = part.mesh();
    mesh.patches
        .iter()
        .enumerate()
        .filter_map(|(face, patch)| {
            let mut corners = patch
                .triangles
                .iter()
                .flatten()
                .filter_map(|&i| mesh.positions.get(i as usize).copied());
            let first = corners.next()?;
            let (low, high) = corners.fold((first, first), |(low, high), p| {
                (
                    Point3::new(low.x.min(p.x), low.y.min(p.y), low.z.min(p.z)),
                    Point3::new(high.x.max(p.x), high.y.max(p.y), high.z.max(p.z)),
                )
            });
            let corners = core::array::from_fn(|corner| {
                let of = |bit: usize, low: f64, high: f64| {
                    if corner >> bit & 1 == 0 { low } else { high }
                };
                Point3::new(
                    of(0, low.x, high.x),
                    of(1, low.y, high.y),
                    of(2, low.z, high.z),
                )
            });
            Some(FaceBox {
                of: DrawnFace {
                    part: at,
                    patch: face,
                },
                corners,
            })
        })
        .collect()
}

/// The part's frame in its space, `None` where its body is in its
/// space's coordinates already.
fn in_space_of(part: &NodePick) -> Option<Affine3<f64>> {
    composed_map(part)
}

/// **The one composing read of the picture's bodies**: a body's map
/// into its space's coordinates ([`pncad::document::in_space`]), `None`
/// where it is in them already. The parts drawn and the placement
/// editor's preview of a copy both read a frame through it, so the
/// carry between them compares like with like.
pub(crate) fn composed_map<'a>(
    value: impl Into<pncad::document::Composing<'a, f64>>,
) -> Option<Affine3<f64>> {
    pncad::document::in_space(value).map(|map| map.to_affine())
}

/// A composed map as a frame, the identity for none.
fn as_frame(map: Option<Affine3<f64>>) -> Frame {
    map.map_or(Frame::IDENTITY, Frame::from_affine)
}

/// **The copies the placement editor's draft stands elsewhere than the
/// picture draws them** ([`crate::display::PreviewedPlacement`]): each
/// copy `stood` stands in another space than `landed` puts it, or at
/// another frame (bit for bit) than `index` draws its one body, with
/// its frame as drawn and as `stood`'s scratch evaluation composes it.
/// A frame is the copy's pose over its source's, so a copy placed from
/// a moved copy is among them. A family is not: its members' frames
/// move apart, and one carry per node cannot move them.
pub fn preview_copies(
    stood: &crate::session::Stood,
    index: &PickIndex,
    landed: &Doc<ProfileProgram>,
) -> BTreeMap<RecipeNodeId, crate::display::PreviewedCopy> {
    stood
        .copies
        .iter()
        .filter_map(|(&copy, &(space, _))| {
            let drawn = index.one_body_frame(copy)?;
            let Some(Some(body)) = stood.evaluation.value(copy)?.payload.one_body() else {
                return None;
            };
            let stands = as_frame(composed_map(body));
            (landed.node_space(copy) != Some(space) || !drawn.bit_eq(&stands)).then_some((
                copy,
                crate::display::PreviewedCopy {
                    space,
                    drawn,
                    stands,
                },
            ))
        })
        .collect()
}

/// **The one drawn edge's own nearest segment**, or `None` when no
/// segment of it is a candidate at all.
///
/// One candidate per drawn edge rather than one per segment: a curved
/// edge's chords all lie near the cursor together, and the question
/// being asked is which EDGE the cursor means.
///
/// # A distance that is not a measurement is not admitted
///
/// The rule this walk states is *within [`EDGE_PICK_RADIUS_PX`]*, and
/// an ordering cannot say it. `distance > EDGE_PICK_RADIUS_PX` is
/// **false for a `NaN`**, so a segment whose projection is not a
/// number took neither side of the reject; the winner test below is
/// `is_none_or`, which is true for the first candidate, so that
/// segment was installed as the best — and then held its boundary
/// against every later candidate, because `distance < best.distance`
/// is false for every `distance` once `best.distance` is a `NaN`. It
/// did not lose: it won, and nothing could displace it.
///
/// So the admission is the domain test and the ordering together. It
/// is sited here, at the point the distance is MEASURED, rather than
/// at the comparison below or at the tie-break sort: a `NaN` admitted
/// here is also a `NaN` `pixel` re-picked through for the occlusion
/// probe and a `NaN` in [`EdgePick::distance_px`], whose own doc says
/// *at most [`EDGE_PICK_RADIUS_PX`], by construction* — this is the
/// construction, and it is what makes the sort's first key finite.
///
/// **Both terms carry weight, which is what makes the guard
/// falsifiable.** `distance` is a square root, so it lies in
/// `[0, inf]` or is a `NaN`: `> EDGE_PICK_RADIUS_PX` alone rejects the
/// infinity and admits the `NaN`, and `is_nan` alone rejects the `NaN`
/// and admits the infinity. Deleting either reddens a row. A
/// conjunction spelled `!(distance.is_finite() && distance <= …)`
/// says the same thing with one term that cannot change an answer —
/// `-inf` and a negative distance are unreachable — and the
/// implementer discipline asks for the spelling a bug can break.
fn best_segment(
    cursor: [f64; 2],
    boundary: usize,
    projected: &[Option<(Point3<f64>, [f64; 2])>],
) -> Option<Candidate> {
    let mut best: Option<Candidate> = None;
    for (segment, pair) in projected.windows(2).enumerate() {
        let (Some((a, pixel_a)), Some((b, pixel_b))) = (pair[0], pair[1]) else {
            continue;
        };
        let (distance, closest) = segment_distance_px(cursor, pixel_a, pixel_b);
        if distance > EDGE_PICK_RADIUS_PX || distance.is_nan() {
            continue;
        }
        // Strictly nearer only: a tie keeps the earlier segment, which
        // is what makes the answer total.
        if best.as_ref().is_none_or(|best| distance < best.distance) {
            best = Some(Candidate {
                distance,
                boundary,
                segment,
                pixel: closest,
                ends: [a, b],
            });
        }
    }
    best
}

/// How far `cursor` is from the segment `a`–`b` in pixels, and the
/// point of the segment it is that far from.
///
/// **The answer is not always a measurement, and no input has to be
/// one for that to happen.** `length2` is a sum of squares, so it
/// overflows for a pixel separation past about `1.34e154`; the
/// numerator overflows with it, and `inf / inf` puts a `NaN` in `t`
/// and so in both answers. Every coordinate reaching this function
/// can be an ordinary finite number — a projected pixel is an NDC
/// scaled by `ViewportSize`, which nothing bounds above. The caller
/// admits on the answer rather than on the inputs for exactly that
/// reason ([`best_segment`]).
pub(crate) fn segment_distance_px(cursor: [f64; 2], a: [f64; 2], b: [f64; 2]) -> (f64, [f64; 2]) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length2 = dx.powi(2) + dy.powi(2);
    // A segment whose endpoints project to one pixel is a point.
    let t = if length2 > 0.0 {
        (((cursor[0] - a[0]) * dx + (cursor[1] - a[1]) * dy) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let closest = [a[0] + dx * t, a[1] + dy * t];
    let distance = ((cursor[0] - closest[0]).powi(2) + (cursor[1] - closest[1]).powi(2)).sqrt();
    (distance, closest)
}

/// The point of the segment `a`–`b` nearest `ray`, as its parameter
/// `s` along the segment and as the point `a + (b − a)·s` itself.
///
/// What it answers is a POSITION ([`EdgePick::point`]) and the `s` the
/// occlusion probe's mark is read at ([`chord_mark`]); whether it is
/// hidden is the kernel's verdict, not a depth computed here.
///
/// The ray comes from the pixel the segment's own projection is
/// nearest, so the two very nearly meet; what this answers is where.
/// A segment pointing at the eye makes the pair near-parallel and the
/// crossing ill-conditioned — there the answer degrades to the
/// segment's own start, which is the honest reading of "any point will
/// do" rather than a division by a number near zero.
///
/// **"Near" is measured relatively, and it has to be.** The
/// denominator `|d|²|e|² − (d·e)²` is a difference of two quantities
/// of size `|d|²|e|²`, so it loses its significant digits by
/// cancellation long before it reaches zero: an exact-zero guard runs
/// the division on a denominator that is pure rounding noise and
/// hands back a wild parameter, which the clamp then quietly turns
/// into an endpoint anyway — the right answer for the wrong reason,
/// and one nothing could observe going wrong. The floor below is that
/// same magnitude, so the guard fires where the arithmetic actually
/// stops meaning anything.
pub(crate) fn ray_segment_closest(ray: &Ray, a: Point3<f64>, b: Point3<f64>) -> (f64, Point3<f64>) {
    let (segment, length) = pncad::geom::Line::chord(a, b);
    let pair = segment.closest_params(&pncad::geom::Line {
        origin: ray.origin,
        dir: pncad::geom_core::UnitVec3::squared(ray.dir),
    });
    // A pick's policy, not the kernel's: a segment within PARALLEL_REL of
    // the ray's direction (or of no length, NaN) answers its own start,
    // since any end will do.
    // The segment's own fraction: the chord's parameter is in metres.
    let t_segment = if pair.sin2 > PARALLEL_REL {
        pair.s / length
    } else {
        0.0
    }
    .clamp(0.0, 1.0);
    (t_segment, segment.at(t_segment * length))
}

/// Why a cursor produced no answer (closed enum, D4 ¶3).
#[derive(Clone, Debug, PartialEq)]
pub enum PickError {
    /// The cursor could not be un-projected.
    Camera(CameraError),
    /// A drawn point the cursor is measured against (a line's chord
    /// point, an edge's end) has no pixel the camera can compute
    /// ([`Camera::project`]'s refusal), or its pixel names no ray to
    /// probe it with, so what it belongs to cannot be measured. The
    /// whole pick refuses: a pixel made up for it would decide the
    /// contest.
    Projection {
        /// The node whose drawing holds the point.
        node: RecipeNodeId,
        /// The body of `node` whose edge holds it; `None` for a
        /// profile's or datum's drawn outline.
        body: Option<u32>,
        /// The camera's refusal.
        error: CameraError,
    },
    /// The hit test refused.
    HitTest(HitTestError),
    /// The picked edge has no name here — [`EdgeNameFault`], per arm:
    /// an address this index does not draw, or a drawn edge the
    /// naming layer's lookup could not name.
    EdgeName(EdgeNameFault),
    /// The picked vertex has no name here — [`VertexNameFault`], per
    /// arm.
    VertexName(VertexNameFault),
    /// The cursor is on the last body of a node that has no result yet
    /// ([`PickIndex::held`]), or, for a tool, on a body drawn in the place
    /// of such a node: nothing there is of the document as it stands.
    NotYet {
        /// The node being worked out.
        node: RecipeNodeId,
    },
}

/// The triangles from which on a body takes long to tessellate, against
/// what handing out the picture without it costs.
const LONG_TO_TESSELLATE: usize = 8_192;

/// The triangles a face is taken to have in a body never tessellated.
const TRIANGLES_PER_FACE: usize = 32;

/// A body to tessellate, and the work that is, in triangles.
#[derive(Clone, Copy)]
struct ToTessellate {
    node: RecipeNodeId,
    body: u32,
    triangles: usize,
}

/// The bodies of the picture `key` that `memo` does not serve.
fn to_tessellate(
    doc: &Doc<ProfileProgram>,
    eval: &Evaluation<f64>,
    key: &PictureKey,
    tol: Tol,
    memo: &PickMemo,
    last: &LastDrawn,
) -> Vec<ToTessellate> {
    let beside = Beside {
        last,
        waiting: BTreeSet::new(),
    };
    let picture = crate::world::Picture::showing(doc, &beside.standing(doc, eval), key.shown());
    let mut waiting = Vec::new();
    for node in picture.nodes() {
        let bodies = picture.indices(doc, node);
        for (body, faces) in memo.unserved(eval, node, key.delta().get(), tol) {
            if (bodies.as_ref()).is_some_and(|bodies| !bodies.contains(&body)) {
                continue;
            }
            let before = (last.of_node(node).iter()).find(|part| part.body() == body);
            let triangles = before.map_or(faces * TRIANGLES_PER_FACE, |part| {
                pncad::mesh::validate::triangle_count(part.mesh())
            });
            waiting.push(ToTessellate {
                node,
                body,
                triangles,
            });
        }
    }
    waiting
}

/// **The bodies that a picture of `eval`, a run as far as it has got,
/// tessellates**: what the display budget prices before the first of them
/// is. A body held from before is not among them: it was priced when it
/// was drawn, and gives way to one that is here. One that a run before
/// finished and nobody has drawn is.
pub(crate) fn bodies_to_draw(
    doc: &Doc<ProfileProgram>,
    eval: &Evaluation<f64>,
    shown: &Shown,
    last: &LastDrawn,
) -> Vec<std::sync::Arc<pncad::topo::AtRestBody<f64>>> {
    let beside = Beside {
        last,
        waiting: BTreeSet::new(),
    };
    let picture = crate::world::Picture::showing(doc, &beside.standing(doc, eval), shown);
    let mut drawn = Vec::new();
    for node in picture.nodes() {
        let wanted = picture.indices(doc, node);
        drawn.extend(
            (NodePick::bodies(eval, node).into_iter())
                .filter(|(body, _)| wanted.as_ref().is_none_or(|wanted| wanted.contains(body)))
                .map(|(_, held)| held),
        );
    }
    for (node, _, run, wanted) in last.older_in(doc, eval, shown) {
        drawn.extend(
            (NodePick::bodies(run, node).into_iter())
                .filter(|(body, _)| wanted.contains(body))
                .map(|(_, held)| held),
        );
    }
    drawn
}

/// **What is drawn beside what a run has got to**: nothing, for a whole
/// run.
struct Beside<'a> {
    /// The last body drawn of each node.
    last: &'a LastDrawn,
    /// The nodes with a result whose bodies are not tessellated yet.
    waiting: BTreeSet<RecipeNodeId>,
}

impl Beside<'static> {
    fn whole() -> Self {
        static NONE: std::sync::LazyLock<LastDrawn> = std::sync::LazyLock::new(LastDrawn::default);
        Self {
            last: &NONE,
            waiting: BTreeSet::new(),
        }
    }
}

impl Beside<'_> {
    /// Whether there is nothing of `node`'s own to draw yet.
    fn has_none_yet(&self, eval: &Evaluation<f64>, node: RecipeNodeId) -> bool {
        self.waiting.contains(&node) || crate::world::is_owed(eval, node)
    }

    /// The standing the picture reads.
    fn standing(
        &self,
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
    ) -> crate::world::RunStanding {
        (self.last.standing(doc, eval))
            .awaiting((self.waiting.iter().copied()).filter(|&node| !self.last.pictures(node)))
    }
}

/// Why a vertex the cursor won names no stable name (closed enum, D4
/// ¶3): `NodePick::boundary_end_names`' refusal of the call, or its
/// lookup's of the one vertex.
#[derive(Clone, Debug, PartialEq)]
pub enum VertexNameFault {
    /// The part's name door refused the call, verbatim.
    Lookup(NameLookupError),
    /// The vertex is drawn and its node's table has no name for it:
    /// the naming layer's own bug report, carried verbatim.
    Unnamed(UnnamedEntity),
}

impl pncad::document::Say for VertexNameFault {
    fn say(
        &self,
        f: &mut pncad::document::Sentence,
        by: pncad::document::Speaker<'_>,
    ) -> core::fmt::Result {
        match self {
            Self::Lookup(error) => pncad::document::say!(f, Said(error, by)),
            Self::Unnamed(error) => pncad::document::say!(f, Said(error, by)),
        }
    }
}

/// Its sentence, each node said by tag.
impl core::fmt::Display for VertexNameFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

impl core::error::Error for VertexNameFault {}

/// Why a patch id names no stable name here (closed enum, D4 ¶3):
/// [`PickIndex::name_of`]'s refusal.
#[derive(Clone, Debug, PartialEq)]
pub enum PatchNameFault {
    /// [`IdMap::NOTHING`], the clear value: the id of no patch, and the
    /// ordinary answer over empty space.
    Nothing,
    /// An id this index never assigned. No pass drawn from this index
    /// writes one, so it is what a corrupt readback looks like.
    Unassigned {
        /// The id asked about.
        id: u32,
    },
    /// A patch this index assigned and has no name for: the naming
    /// layer's own bug report, carried verbatim.
    Unnamed {
        /// The patch id asked about.
        id: u32,
        /// Why the patch has no name.
        error: UnnamedEntity,
    },
}

impl Say for PatchNameFault {
    /// The `Unnamed` arm forwards the carried value's own sentence:
    /// the naming layer named that failure.
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Nothing => f.write_str("nothing"),
            Self::Unassigned { id } => write!(f, "id {id}, which this index never assigned"),
            Self::Unnamed { id, error } => {
                say!(f, format_args!("id {id}, a drawn patch: "), Said(error, by))
            }
        }
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for PatchNameFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

impl core::error::Error for PatchNameFault {}

/// Why an [`EdgeId`] names no stable name here (closed enum, D4 ¶3).
#[derive(Clone, Debug, PartialEq)]
pub enum EdgeNameFault {
    /// This index draws no body at that (node, body): an ordinary
    /// answer for a selection made against another generation, or
    /// against a body that is no longer produced.
    NotDrawn {
        /// The queried node.
        node: RecipeNodeId,
        /// The queried output body.
        body: u32,
    },
    /// The boundary position is past the end of a body this index DOES
    /// draw — an address that did not come from
    /// [`PickIndex::edges_in`].
    OutOfRange {
        /// The queried node.
        node: RecipeNodeId,
        /// The queried output body.
        body: u32,
        /// The position asked for.
        boundary: usize,
        /// How many edges that body actually draws.
        drawn: usize,
    },
    /// The edge is drawn but has no name in its node's table — the
    /// naming layer's own bug report, carried verbatim.
    Unnamed(UnnamedEntity),
}

impl Say for EdgeNameFault {
    /// The `Unnamed` arm forwards the carried value's own sentence:
    /// the naming layer named that failure.
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::NotDrawn { node, body } => say!(
                f,
                "this picture draws no ",
                Said(&DrawnBody::new(*node, *body), by),
                ", so it draws none of its edges"
            ),
            Self::OutOfRange {
                node,
                body,
                boundary,
                drawn,
            } => say!(
                f,
                format_args!("edge {boundary} of "),
                Said(&DrawnBody::new(*node, *body), by),
                format_args!(
                    ": that body draws {drawn} edges, so this address was not \
                 one this index handed out"
                )
            ),
            Self::Unnamed(error) => say!(f, "a drawn edge has no name: ", Said(error, by)),
        }
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for EdgeNameFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

impl core::error::Error for EdgeNameFault {}

/// One drawn body's edges, as [`PickIndex::edge_names_in`] answers
/// them.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeNames<'a> {
    /// The edges the index names, in boundary order.
    pub named: Vec<(EdgeId, &'a StableName)>,
    /// The rest, when there is a rest.
    pub refused: Option<EdgeNamesRefused>,
}

/// **Some drawn edges of one body have no name here**: which body, how
/// many edges it draws named and unnamed, and the naming layer's
/// refusal for the first unnamed one in boundary order.
///
/// The refusal is [`EdgeNameFault::Unnamed`]'s payload rather than an
/// [`EdgeNameFault`], because it is the one arm
/// [`PickIndex::edge_names_in`] can meet, and a type that could hold
/// the ordinary [`EdgeNameFault::NotDrawn`] would leave "every refusal
/// here is loud" to a doc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgeNamesRefused {
    /// The node whose body was walked.
    pub node: RecipeNodeId,
    /// Which output body of it.
    pub body: u32,
    /// The first unnamed edge's refusal, in boundary order.
    pub first: UnnamedEntity,
    /// How many of the body's drawn edges are named.
    pub named: usize,
    /// How many are not.
    pub refused: usize,
}

impl Say for EdgeNamesRefused {
    /// The refusal itself is [`EdgeNameFault::Unnamed`]'s sentence.
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        let Self {
            node,
            body,
            first,
            named,
            refused,
        } = self;
        say!(
            f,
            format_args!(
                "the index names {named} of the {} edges it draws on ",
                named.saturating_add(*refused)
            ),
            Said(&DrawnBody::new(*node, *body), by),
            "; the first it cannot: ",
            Said(&EdgeNameFault::Unnamed(*first), by.about(*node))
        )
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for EdgeNamesRefused {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

impl core::error::Error for EdgeNamesRefused {}

/// **Some drawn vertices of one body have no name here**
/// ([`PickIndex::vertex_names_refused`]): which body, how many vertices
/// it draws named and unnamed, and the naming layer's refusal for the
/// first unnamed one in boundary order — [`EdgeNamesRefused`]'s shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VertexNamesRefused {
    /// The node whose body was walked.
    pub node: RecipeNodeId,
    /// Which output body of it.
    pub body: u32,
    /// The first unnamed vertex's refusal, in boundary order.
    pub first: UnnamedEntity,
    /// How many of the body's drawn vertices are named.
    pub named: usize,
    /// How many are not.
    pub refused: usize,
}

impl Say for VertexNamesRefused {
    /// The refusal itself is the naming layer's sentence.
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        let Self {
            node,
            body,
            first,
            named,
            refused,
        } = self;
        say!(
            f,
            format_args!(
                "the index names {named} of the {} vertices it draws on ",
                named.saturating_add(*refused)
            ),
            Said(&DrawnBody::new(*node, *body), by),
            "; the first it cannot: ",
            Said(first, by.about(*node))
        )
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for VertexNamesRefused {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

impl core::error::Error for VertexNamesRefused {}

impl Say for PickError {
    /// The rule this crate follows is that the layer which raised a
    /// failure names it, never a sentence composed here about somebody
    /// else's refusal. Every arm forwards its payload's own sentence —
    /// [`CameraError`], `editor-core`'s `HitTestError`, and
    /// [`EdgeNameFault`] each name their own failure.
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Camera(error) => write!(f, "the cursor names no ray: {error}"),
            Self::Projection { node, body, error } => {
                match body {
                    Some(body) => say!(
                        f,
                        "a drawn point on an edge of ",
                        Said(&DrawnBody::new(*node, *body), by)
                    )?,
                    None => say!(f, "a drawn point on the outline of ", by.node(*node))?,
                }
                write!(f, " has no pixel: {error}")
            }
            Self::HitTest(error) => say!(f, "the hit test refused: ", Said(error, by)),
            Self::EdgeName(fault) => {
                say!(f, "the picked edge has no name: ", Said(fault, by))
            }
            Self::VertexName(fault) => {
                say!(f, "the picked vertex has no name: ", Said(fault, by))
            }
            Self::NotYet { node } => say!(
                f,
                "what is drawn there stands in for ",
                by.node(*node),
                ", which is not worked out yet"
            ),
        }
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for PickError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

impl core::error::Error for PickError {}

#[cfg(test)]
mod tests {
    //! The window primitive at the addresses a document cannot reach.
    //!
    //! Everything a real document draws is checked against a second,
    //! hand-walked implementation of the layout in the `pick_windows`
    //! suite. What that cannot reach is a part drawing NONE of a kind
    //! and two parts claiming one (node, body): the first is not
    //! constructible through the tessellator, the second is what
    //! `NodePick::build_all` exists to prevent. Both are properties of
    //! this structure, so they are checked at it.

    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use super::*;
    use pncad::select::EntityKind;

    /// **A vertex a closed edge starts and ends at is reached from both
    /// sides of it**: the cursor is as near one way round as the other.
    #[test]
    fn a_closed_edges_vertex_is_reached_from_either_side() {
        let at = Point3::new(1.0, 2.0, 3.0);
        let asked = |to| Asked {
            vertices: &[],
            reach: SEAT_VERTEX_PICK_RADIUS_PX,
            along: Some(Run {
                ends: [Some(at), Some(at)],
                to,
            }),
        };
        let off = VERTEX_PICK_RADIUS_PX + 4.0;
        assert!(asked([off, 300.0]).reaches(at, off), "just past the start");
        assert!(asked([300.0, off]).reaches(at, off), "just before the end");
        assert!(!asked([150.0, 160.0]).reaches(at, off), "half way round");
    }

    /// A name, distinct per `tag`, with no derivation to read.
    fn name(tag: u64) -> StableName {
        StableName {
            kind: EntityKind::Edge,
            node: RecipeNodeId::new(0, tag),
            path: Vec::new(),
        }
    }

    /// **An undrawn body says which node is not drawn, and the
    /// build's own refusal says why**, whatever the reason: no value or
    /// no body alike.
    #[test]
    fn an_undrawn_body_names_its_node_and_forwards_why() {
        let node = RecipeNodeId::new(0, test_utils::refusal::tagged(7));
        for error in [
            NodePickError::NotABody { node },
            NodePickError::Standing(pncad::document::NodeStanding::Failed { node }),
        ] {
            let copy = UndrawnBody {
                node,
                error: error.clone(),
            };
            assert_eq!(
                copy.to_string(),
                format!(
                    "a node not in this document is not drawn: {}",
                    crate::nodes::said(&Said(&error, Speaker::TAG.about(node)).sentence())
                ),
                "the copy's sentence for {error:?}"
            );
        }
    }

    /// **A copy that has a value and cannot be drawn is said loudly**:
    /// no node row reports it, so the badge names the copy, in the
    /// build's own words, `Actionable`. No document reaches such a
    /// refusal today, so the plate's one copy is built through the
    /// index's own walk with its build answering a tessellation refusal.
    #[test]
    fn a_copy_with_a_value_that_cannot_be_drawn_is_said_loudly() {
        let tol = pncad::tolerance::witness();
        let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate authors");
        let eval = editor_core::test_support::evaluate(
            &doc,
            None,
            &pncad::document::CancelToken::default(),
            &pncad::document::EvalOptions::default(),
            tol,
        );
        let copy = *doc.placements().first().expect("the plate is placed");
        let refusal =
            NodePickError::Tessellate(pncad::mesh::TessellateError::InvalidChordalTolerance {
                value: 0.0,
            });
        let index = PickIndex::assemble(
            &doc,
            &eval,
            PictureKey::of(
                crate::generation::Generation::FIRST,
                crate::test_support::plate_delta(),
                crate::world::Shown::none(),
            ),
            &Beside::whole(),
            |_, _| Err(refusal.clone()),
        )
        .expect("a copy that cannot be drawn does not refuse the index");
        assert!(index.parts().is_empty(), "the copy is not drawn");
        let badge = crate::frame::index_badge(None, Some(&index), Some((&doc, &eval)))
            .expect("the copy has a value, so no node row reports it: the badge does");
        assert_eq!(badge.tone(), crate::frame::Tone::Actionable);
        assert_eq!(
            badge.label(),
            format!(
                "picture: {}",
                crate::nodes::said(
                    &Said(
                        &UndrawnBody {
                            node: copy,
                            error: refusal
                        },
                        Speaker::of(&doc).within(&eval)
                    )
                    .sentence()
                )
            ),
            "the copy, by name, in the build's own words"
        );
        assert!(
            crate::nodes::said_in(&doc, badge.said()).contains(&crate::nodes::name_of(&doc, copy)),
            "the label names the copy: {}",
            badge.label()
        );
    }

    /// **Each patch-name refusal says the id and what it is**: the
    /// clear value as nothing, an id the index never assigned as that,
    /// and an unnamed patch as a drawn one with the naming layer's own
    /// sentence. The id arms are the words the cursor line reads.
    #[test]
    fn each_patch_name_fault_says_its_id_and_what_it_is() {
        let error = UnnamedEntity {
            node: RecipeNodeId::new(0, 2),
            entity: editor_core::names::EntityRef {
                body: 0,
                key: editor_core::names::EntityKey::Body,
            },
        };
        assert_eq!(PatchNameFault::Nothing.to_string(), "nothing");
        assert_eq!(
            PatchNameFault::Unassigned { id: 9 }.to_string(),
            "id 9, which this index never assigned"
        );
        assert_eq!(
            PatchNameFault::Unnamed { id: 9, error }.to_string(),
            format!(
                "id 9, a drawn patch: {}",
                crate::nodes::said(&Said(&error, Speaker::TAG).sentence())
            )
        );
    }

    /// `count` names, `tag`-distinct, as one part's run.
    fn run(tag: u64, count: u64) -> Vec<Result<StableName, UnnamedEntity>> {
        (0..count).map(|i| Ok(name(tag * 100 + i))).collect()
    }

    /// A part that draws none of a kind still OWNS a window: it is
    /// drawn, so an address into it is out of range rather than not
    /// drawn, and the parts on either side keep their own runs.
    #[test]
    fn a_part_drawing_none_of_a_kind_owns_an_empty_window() {
        let mut windows = PartWindows::<Edges>::new();
        windows
            .push_names(RecipeNodeId::new(0, 1), 0, run(1, 2))
            .expect("the first part");
        windows
            .push_names(RecipeNodeId::new(0, 2), 0, Vec::new())
            .expect("a part with no entities of this kind");
        windows
            .push_names(RecipeNodeId::new(0, 3), 0, run(3, 2))
            .expect("the last part");

        assert!(windows.in_target(RecipeNodeId::new(0, 2), 0).is_empty());
        assert_eq!(
            windows.name_in(RecipeNodeId::new(0, 2), 0, 0),
            Err(WindowFault::OutOfRange { drawn: 0 }),
            "drawn, and holding nothing, is not the same as not drawn"
        );
        assert_eq!(
            windows.name_in(RecipeNodeId::new(0, 4), 0, 0),
            Err(WindowFault::NotDrawn)
        );
        // The empty window moved nothing: the last part still answers
        // its own two entities, at its own boundary positions.
        assert_eq!(
            windows.in_target(RecipeNodeId::new(0, 3), 0),
            &[
                EdgeId {
                    node: RecipeNodeId::new(0, 3),
                    body: 0,
                    boundary: 0
                },
                EdgeId {
                    node: RecipeNodeId::new(0, 3),
                    body: 0,
                    boundary: 1
                },
            ]
        );
        assert_eq!(
            windows.name_in(RecipeNodeId::new(0, 3), 0, 0),
            Ok(&name(300))
        );
    }

    /// **The #1098 shape, at the structure.** The entity one past the
    /// end of a window IS in the flat list — it is the next part's
    /// first — so the window check is the only thing between the
    /// caller and a plausible, confidently wrong name.
    #[test]
    fn an_address_past_a_window_refuses_rather_than_reading_the_next_part() {
        let mut windows = PartWindows::<Edges>::new();
        windows
            .push_names(RecipeNodeId::new(0, 1), 0, run(1, 2))
            .expect("the first part");
        windows
            .push_names(RecipeNodeId::new(0, 1), 1, run(2, 2))
            .expect("a second body of the same node");

        assert_eq!(
            windows.name_at(2),
            Some(&Ok(name(200))),
            "the flat position past the first window holds the second's"
        );
        assert_eq!(
            windows.name_in(RecipeNodeId::new(0, 1), 0, 2),
            Err(WindowFault::OutOfRange { drawn: 2 }),
            "and the window refuses it"
        );
        assert_eq!(
            windows.name_in(RecipeNodeId::new(0, 1), 1, 0),
            Ok(&name(200))
        );
    }

    /// **A window that runs past the names it was laid out with is a
    /// broken structure, and says so** rather than answering that the
    /// body draws nothing — which the edge-name walk would read as a
    /// body with no edges and no refusal.
    #[test]
    #[should_panic(expected = "past the 2 entities or the 1 names laid out with it")]
    fn a_window_past_its_names_is_not_an_empty_body() {
        let mut windows = PartWindows::<Edges>::new();
        windows
            .push_names(RecipeNodeId::new(0, 1), 0, run(1, 2))
            .expect("the part");
        windows.names.pop();
        let _ = windows.named_in(RecipeNodeId::new(0, 1), 0).count();
    }

    /// One drawn body is one part. A second claiming the same address
    /// is refused, not overwritten.
    #[test]
    fn one_drawn_body_is_one_part() {
        let mut windows = PartWindows::<Edges>::new();
        windows
            .push_names(RecipeNodeId::new(0, 1), 0, run(1, 2))
            .expect("the first part");
        assert_eq!(
            windows.push_names(RecipeNodeId::new(0, 1), 0, run(9, 3)),
            Err(PickIndexError::DrawnTwice {
                node: RecipeNodeId::new(0, 1),
                body: 0,
            })
        );
        assert_eq!(
            windows.in_target(RecipeNodeId::new(0, 1), 0).len(),
            2,
            "the refused part changed nothing"
        );
        assert_eq!(
            windows.name_in(RecipeNodeId::new(0, 1), 0, 0),
            Ok(&name(100))
        );
    }

    /// **A segment whose projection is not a measurement does not win
    /// the boundary** — the substitution shape, not the discard one.
    ///
    /// Held at [`best_segment`] for the ARITHMETIC — a poisoned
    /// projection handed straight to the function that makes the
    /// admission. The public door reaches the same guard by a
    /// different route, and
    /// `edge_pick::a_viewport_no_pixel_distance_can_be_measured_in_picks_no_edge`
    /// drives it: the walk is entered with every input finite and the
    /// pixels stop being a measurement inside
    /// [`segment_distance_px`].
    ///
    /// What IS closed at the doors, and is worth knowing here: a
    /// cursor that is not a number never arrives, because every door
    /// seeds on a ray through it and `Camera::ray_through` refuses one
    /// first; and a mesh position that is a `NaN` never arrives
    /// either, because `Camera::project` refuses it and the walk
    /// forwards the refusal. Neither is what
    /// produces the distance this row is about.
    ///
    /// Both halves, because neither says anything alone: the poisoned
    /// segments are refused, and the legitimate one still answers with
    /// its own index and its own distance.
    #[test]
    fn a_segment_whose_projection_is_not_a_measurement_does_not_win_the_boundary() {
        let poisoned = [f64::NAN, f64::NAN];
        let projected = vec![
            Some((Point3::new(0.0, 0.0, 0.0), poisoned)),
            Some((Point3::new(1.0, 0.0, 0.0), poisoned)),
            Some((Point3::new(2.0, 0.0, 0.0), [0.0, 1.0])),
            Some((Point3::new(3.0, 0.0, 0.0), [5.0, 1.0])),
        ];
        let best = best_segment([0.0, 0.0], 7, &projected)
            .expect("the third segment is a pixel from the cursor");
        assert_eq!(
            best.segment, 2,
            "a NaN-projecting segment arrived first and was installed as the \
             best at distance {}, where the edge rule admits only a distance \
             within EDGE_PICK_RADIUS_PX",
            best.distance
        );
        assert!(
            (best.distance - 1.0).abs() <= 1.0e-12,
            "the legitimate segment answers its own distance, not {}",
            best.distance
        );
        assert_eq!(best.boundary, 7, "the candidate carries its own boundary");
    }

    /// And a boundary with nothing but poisoned projections is a
    /// boundary the cursor is not over — no candidate, rather than one
    /// whose distance no later candidate can beat.
    #[test]
    fn a_boundary_that_projects_to_nothing_measurable_offers_no_candidate() {
        let poisoned = [f64::NAN, f64::NAN];
        let projected = vec![
            Some((Point3::new(0.0, 0.0, 0.0), poisoned)),
            Some((Point3::new(1.0, 0.0, 0.0), poisoned)),
        ];
        assert!(
            best_segment([0.0, 0.0], 0, &projected).is_none(),
            "a distance that is not a measurement is not within the pick radius"
        );
    }

    /// The other side of the admission: a segment beyond
    /// [`EDGE_PICK_RADIUS_PX`] is refused as it always was, and one
    /// exactly at the radius is admitted.
    #[test]
    fn the_radius_still_ends_where_it_did() {
        let beyond = vec![
            Some((Point3::new(0.0, 0.0, 0.0), [0.0, EDGE_PICK_RADIUS_PX + 0.5])),
            Some((Point3::new(1.0, 0.0, 0.0), [5.0, EDGE_PICK_RADIUS_PX + 0.5])),
        ];
        assert!(best_segment([0.0, 0.0], 0, &beyond).is_none());
        let at = vec![
            Some((Point3::new(0.0, 0.0, 0.0), [0.0, EDGE_PICK_RADIUS_PX])),
            Some((Point3::new(1.0, 0.0, 0.0), [5.0, EDGE_PICK_RADIUS_PX])),
        ];
        let best = best_segment([0.0, 0.0], 0, &at).expect("a segment at the radius is within it");
        assert!((best.distance - EDGE_PICK_RADIUS_PX).abs() <= 1.0e-12);
    }

    /// **A body's named edges count the loud arm and keep the rest.**
    /// The naming layer's refusal is planted on two of the plate's
    /// drawn edges (`PickIndex::unname_edge`, the slot
    /// [`PartWindows::push_names`] holds for an entity its table could
    /// not name); the answer names the rest, counts both, and carries
    /// the first in boundary order. A body the index does not draw is
    /// [`EdgeNameFault::NotDrawn`]'s case, and answers no edges and no
    /// refusal.
    #[test]
    fn a_bodys_named_edges_count_the_loud_arm_and_not_the_ordinary_one() {
        let (_, mut index, copy) =
            crate::test_support::plate_indexed(pncad::geom_core::Tol::witness());
        let drawn = index.edges_in(copy, 0).to_vec();
        let clean = index.edge_names_in(copy, 0);
        assert_eq!(clean.refused, None, "the plate names every edge it draws");
        assert_eq!(clean.named.len(), drawn.len());

        let first = index.unname_edge(drawn[1]);
        index.unname_edge(drawn[3]);
        let names = index.edge_names_in(copy, 0);
        assert_eq!(
            names.refused,
            Some(EdgeNamesRefused {
                node: copy,
                body: 0,
                first,
                named: drawn.len() - 2,
                refused: 2,
            })
        );
        let named: Vec<EdgeId> = names.named.iter().map(|(id, _)| *id).collect();
        let rest: Vec<EdgeId> = drawn
            .iter()
            .copied()
            .filter(|id| ![drawn[1], drawn[3]].contains(id))
            .collect();
        assert_eq!(named, rest, "the named rest is kept, in boundary order");

        let absent = EdgeId {
            node: copy,
            body: 7,
            boundary: 0,
        };
        assert_eq!(
            index.edge_name_of(absent),
            Err(EdgeNameFault::NotDrawn {
                node: copy,
                body: 7
            }),
            "body 7 is the ordinary arm's case"
        );
        assert_eq!(
            index.edge_names_in(copy, 7),
            EdgeNames {
                named: Vec::new(),
                refused: None,
            }
        );
    }

    /// **A body's unnamed vertices are counted, not dropped.** The
    /// naming layer's refusal is planted on one end of a drawn edge of
    /// the plate, twice, as two edges meeting at one unnamed vertex
    /// would hold it; the index counts that vertex once, keeps its
    /// refusal, and still names and draws every vertex it named.
    #[test]
    fn a_bodys_unnamed_vertex_is_counted_and_its_refusal_kept() {
        let (_, mut index, copy) =
            crate::test_support::plate_indexed(pncad::geom_core::Tol::witness());
        assert_eq!(
            index.vertex_names_refused(copy, 0),
            None,
            "the plate names every vertex it draws"
        );
        let named = index
            .vertices
            .marks
            .keys()
            .filter(|(node, body, _)| (*node, *body) == (copy, 0))
            .count();
        assert!(named > 0, "the plate draws named vertices");
        let unnamed = UnnamedEntity {
            node: copy,
            entity: editor_core::names::EntityRef {
                body: 0,
                key: editor_core::names::EntityKey::Vertex(pncad::topo::VertexKey::default()),
            },
        };
        for _ in 0..2 {
            index.vertices.push(copy, 0, Err(unnamed), None);
        }
        let refused = index
            .vertex_names_refused(copy, 0)
            .expect("the planted vertex is counted");
        assert_eq!(
            refused,
            VertexNamesRefused {
                node: copy,
                body: 0,
                first: unnamed,
                named,
                refused: 1,
            }
        );
        assert!(
            refused
                .to_string()
                .contains(&format!("names {named} of the {} vertices", named + 1)),
            "the sentence counts both: {refused}"
        );
        assert_eq!(index.vertex_names_refused(copy, 7), None, "an undrawn body");
    }

    /// The id map's keys are the windows' own entities, so the two
    /// cannot disagree about which patch an id names.
    #[test]
    fn the_patch_keys_follow_the_windows() {
        let mut windows = PartWindows::<Patches>::new();
        windows
            .push_names(RecipeNodeId::new(0, 1), 0, run(1, 2))
            .expect("the first part");
        windows
            .push_names(RecipeNodeId::new(0, 2), 3, run(2, 1))
            .expect("the second part");

        let keys = windows.patch_keys();
        assert_eq!(
            keys,
            vec![
                PatchId {
                    node: RecipeNodeId::new(0, 1),
                    body: 0,
                    patch: 0
                },
                PatchId {
                    node: RecipeNodeId::new(0, 1),
                    body: 0,
                    patch: 1
                },
                PatchId {
                    node: RecipeNodeId::new(0, 2),
                    body: 3,
                    patch: 0
                },
            ]
        );
        // The ids the windows minted are the ids the map assigns to
        // those keys, in that order.
        let ids = IdMap::build(keys).expect("a bijection");
        assert_eq!(windows.in_target(RecipeNodeId::new(0, 1), 0), &[1, 2]);
        assert_eq!(windows.in_target(RecipeNodeId::new(0, 2), 3), &[3]);
        for (flat, id) in ids.ids().enumerate() {
            assert_eq!(
                windows.entities[flat], id,
                "the window's id is the map's id"
            );
        }
    }
}
