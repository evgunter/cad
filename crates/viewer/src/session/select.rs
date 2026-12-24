//! **What is selected, and whether it still denotes anything**: the
//! session's selection and hover values, and the standing of what they
//! name.
//!
//! A VOCABULARY. These are values the panels and the viewport read and
//! the session moves; nothing here names the session, and every
//! question they answer is answered from the value alone.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{Moved, RecipeNodeId, SpokenVar, VarId};
use pncad::prelude::StableName;
use pncad::select::Resolution;

/// A picked face: the stable name it is, and the node whose body
/// carried it when it was picked.
///
/// **The name is the selection**; the node rides along because it is
/// what the recipe graph highlights and what the property panel shows
/// slots for, and re-deriving it would mean resolving the name again
/// for a question the pick already answered. G1's rule is satisfied
/// exactly: a `StableName` and a `RecipeNodeId`, no arena key.
///
/// The node is the one whose evaluated body was hit, which is not the
/// node that MADE the face: a face swept by an extrude, cut by a
/// boolean and carried through a fillet is hit on the fillet's body
/// and made by the extrude. Both are true and they answer different
/// questions — this field answers "whose body did the ray meet", and
/// [`FaceSelection::feature`] answers "which feature is this face's".
/// Every consumer that means the second must call it: on a model whose
/// history ends in one outer feature, this field is that feature for
/// every face of the body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceSelection {
    /// The picked face's stable name — what survives re-evaluation.
    pub name: StableName,
    /// The node whose body was hit.
    pub node: RecipeNodeId,
    /// The output body index within that node's value.
    pub body: u32,
}

impl FaceSelection {
    /// **The feature this face is**: the node whose operation minted
    /// the entity the name denotes, read off the name's own
    /// carry-through segments (`pncad::select::role_leaf`).
    ///
    /// A fillet's `From { of: f }` face is still the target's face `f`,
    /// so clicking a flat on a filleted body reaches the feature that
    /// swept the flat and not the fillet that shrank it. That is the
    /// question the recipe graph's highlight, the property panel's
    /// rows and the picture's focus all ask; [`FaceSelection::node`] —
    /// whose body the ray met — is a different one, and the only
    /// consumers that want it are the ones addressing the DRAWN body
    /// (`PickIndex::ids_of_target`, and the resolution check, which
    /// looks the name up in that body's own table).
    ///
    /// It is the node the pick's words say made it
    /// ([`crate::nodes::PickedName::feature`]), so the graph highlights
    /// the node the property header names and deletes. A name the walk
    /// cannot classify is said as made by its own node, which is the
    /// answer here too. `None` where nothing in `doc` says whose the face
    /// is, as when the copy it was picked on is gone: it is then no
    /// feature of the document's.
    pub fn feature(
        &self,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> Option<RecipeNodeId> {
        crate::nodes::feature_of(&self.name, self.node, doc)
    }
}

/// **The name a pick of `name` on the copy `node` holds following a
/// takeover**: the one the takeover moved the copy's entity to
/// ([`Moved::of`]), or `name` where it did not move it. The one
/// spelling of a held name following, for every holder (a face or edge
/// pick, a tool's held edges).
pub(crate) fn followed_name(node: RecipeNodeId, name: &StableName, moved: &Moved) -> StableName {
    moved
        .of(node, name)
        .map_or_else(|| name.clone(), Clone::clone)
}

/// **What holds picks across operations**: the session's selection,
/// the chrome's forms and its open tool. A holder states what it holds
/// once ([`Holds::held`]); which drawn copies it holds names on
/// ([`held_on`]) and every held name following a takeover
/// ([`follow`]) are both read off that one list, so the two cannot
/// disagree about what is held (`DocSession::perform_with`).
pub trait Holds {
    /// **Every pick held**, as a handle that reads or moves it.
    fn held(&mut self) -> Vec<Held<'_>>;
}

/// **A pick that follows a takeover**: it names an entity of one drawn
/// copy ([`Follows::node`]), and moves onto the name a takeover moved
/// that entity to ([`Follows::follow`]).
pub trait Follows {
    /// The drawn copy the pick names an entity of.
    fn node(&self) -> RecipeNodeId;

    /// The pick on the name a takeover moved its own to
    /// ([`followed_name`]), its words spoken from `doc`, the document
    /// the takeover made, where it keeps words.
    fn follow(
        &mut self,
        moved: &Moved,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    );
}

/// The three picked-entity vocabularies follow alike: by name, on the
/// drawn copy they were picked on.
macro_rules! follows_by_name {
    ($($pick:ty),*) => {$(
        impl Follows for $pick {
            fn node(&self) -> RecipeNodeId {
                self.node
            }

            fn follow(
                &mut self,
                moved: &Moved,
                _: &pncad::document::Doc<pncad::document::ProfileProgram>,
            ) {
                self.name = followed_name(self.node, &self.name, moved);
            }
        }
    )*};
}

follows_by_name!(FaceSelection, EdgeSelection, VertexSelection);

/// **One held pick, as a handle**: what [`Holds::held`] lists.
pub enum Held<'a> {
    /// One pick: a selection, a form's latch, a tool's pick.
    One(&'a mut dyn Follows),
    /// Edges held on one drawn copy (the blend tool's), singly and as
    /// rims.
    Edges {
        /// The drawn copy they are edges of.
        node: RecipeNodeId,
        /// The edges held one by one.
        edges: &'a mut std::collections::BTreeSet<StableName>,
        /// The rims, each held whole.
        rims: &'a mut std::collections::BTreeSet<std::collections::BTreeSet<StableName>>,
    },
}

impl Held<'_> {
    /// The drawn copy the pick names an entity of.
    fn node(&self) -> RecipeNodeId {
        match self {
            Self::One(pick) => pick.node(),
            Self::Edges { node, .. } => *node,
        }
    }

    /// The pick following a takeover ([`Follows::follow`]).
    fn follow(self, moved: &Moved, doc: &pncad::document::Doc<pncad::document::ProfileProgram>) {
        match self {
            Self::One(pick) => pick.follow(moved, doc),
            Self::Edges { node, edges, rims } => {
                let now = |name: &StableName| followed_name(node, name, moved);
                *edges = edges.iter().map(now).collect();
                *rims = rims
                    .iter()
                    .map(|rim| rim.iter().map(now).collect())
                    .collect();
            }
        }
    }
}

/// **The drawn copies `holder` holds names on** ([`Holds::held`]).
pub fn held_on(holder: &mut dyn Holds, nodes: &mut std::collections::BTreeSet<RecipeNodeId>) {
    nodes.extend(holder.held().iter().map(Held::node));
}

/// **Every pick `holder` holds, following a takeover** onto the names it
/// moved them to ([`Holds::held`]), each kept pick's words spoken from
/// `doc`, the document the takeover made.
pub fn follow(
    holder: &mut dyn Holds,
    moved: &Moved,
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
) {
    for held in holder.held() {
        held.follow(moved, doc);
    }
}

/// A holder holding nothing: what [`crate::session::DocSession::perform`]
/// hands a takeover when its caller keeps no picks of its own.
pub struct HoldsNothing;

impl Holds for HoldsNothing {
    fn held(&mut self) -> Vec<Held<'_>> {
        Vec::new()
    }
}

/// A picked edge: the stable name it is, and the node whose body
/// carried it when it was picked.
///
/// The face selection's twin, field for field, and deliberately a
/// DISTINCT type rather than a kind tag on one struct: the consumers
/// differ in what they accept — a blend selects edges, a mate selects
/// faces — so a value that could be either defers a refusal to run
/// time for no gain. The name is still the selection and no arena key
/// appears, which is all G1 asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgeSelection {
    /// The picked edge's stable name — what survives re-evaluation.
    pub name: StableName,
    /// The node whose body was hit.
    pub node: RecipeNodeId,
    /// The output body index within that node's value.
    pub body: u32,
}

impl EdgeSelection {
    /// **The feature this edge is**: the node whose operation minted
    /// the entity the name denotes — [`FaceSelection::feature`]'s
    /// argument, unchanged. An edge carried through a later boolean is
    /// still the edge the earlier feature made.
    pub fn feature(
        &self,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> Option<RecipeNodeId> {
        crate::nodes::feature_of(&self.name, self.node, doc)
    }
}

/// A picked vertex: the stable name it is, and the node whose body
/// carried it when it was picked — the edge selection's twin, for the
/// same reason it is a type of its own: a mate's point reads a vertex,
/// and nothing that takes a face or an edge does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VertexSelection {
    /// The picked vertex's stable name — what survives re-evaluation.
    pub name: StableName,
    /// The node whose body was hit.
    pub node: RecipeNodeId,
    /// The output body index within that node's value.
    pub body: u32,
}

impl VertexSelection {
    /// **The feature this vertex is**: [`FaceSelection::feature`]'s
    /// argument, unchanged.
    pub fn feature(
        &self,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> Option<RecipeNodeId> {
        crate::nodes::feature_of(&self.name, self.node, doc)
    }
}

/// What the cursor is over — the one transient pick, whichever kind of
/// entity it landed on.
///
/// One value rather than a field per kind, because the cursor is over
/// AT MOST ONE thing: two fields could both be set, and then the
/// picture and the status line would disagree about what the pointer
/// means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hovered {
    /// A face under the cursor.
    Face(FaceSelection),
    /// An edge under the cursor — within
    /// [`crate::pickindex::EDGE_PICK_RADIUS_PX`] of it, which is what makes
    /// an edge reachable at all where its own face fills the pixel.
    Edge(EdgeSelection),
    /// A vertex under the cursor — within
    /// [`crate::pickindex::VERTEX_PICK_RADIUS_PX`] of an end of the edge
    /// that won it, where the cursor's rule admits vertices
    /// ([`crate::pickindex::PickKinds::WithVertices`]).
    Vertex(VertexSelection),
    /// A committed profile's or path's drawn outline under the cursor — within
    /// [`crate::pickindex::EDGE_PICK_RADIUS_PX`] of it, by the edge's
    /// rule. Neither has a body, so it is named by its node alone,
    /// and a click on it selects that node.
    Outline(RecipeNodeId),
    /// A datum's drawn square under the cursor (D10
    /// `[placement.datums]`), by the outline's rule: a node, as a
    /// profile is, and a click on it selects that node.
    Datum(RecipeNodeId),
}

impl Hovered {
    /// The hovered entity's stable name; `None` for a profile or a
    /// datum, which is a node and not an entity of a body.
    pub fn name(&self) -> Option<&StableName> {
        match self {
            Self::Face(face) => Some(&face.name),
            Self::Edge(edge) => Some(&edge.name),
            Self::Vertex(vertex) => Some(&vertex.name),
            Self::Outline(_) | Self::Datum(_) => None,
        }
    }

    /// The node whose drawing the cursor is over: a body's node, or
    /// the profile itself.
    pub fn node(&self) -> RecipeNodeId {
        match self {
            Self::Face(face) => face.node,
            Self::Edge(edge) => edge.node,
            Self::Vertex(vertex) => vertex.node,
            Self::Outline(node) | Self::Datum(node) => *node,
        }
    }

    /// The body of [`Hovered::node`]'s value the cursor is over; `None`
    /// for a profile or a datum, which is no body.
    pub fn body(&self) -> Option<u32> {
        match self {
            Self::Face(face) => Some(face.body),
            Self::Edge(edge) => Some(edge.body),
            Self::Vertex(vertex) => Some(vertex.body),
            Self::Outline(_) | Self::Datum(_) => None,
        }
    }

    /// The feature the hovered entity belongs to ([`FaceSelection::feature`]).
    pub fn feature(
        &self,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> Option<RecipeNodeId> {
        match self {
            Self::Face(face) => face.feature(doc),
            Self::Edge(edge) => edge.feature(doc),
            Self::Vertex(vertex) => vertex.feature(doc),
            Self::Outline(node) | Self::Datum(node) => Some(*node),
        }
    }

    /// The hovered face, when the cursor is over one.
    pub fn face(&self) -> Option<&FaceSelection> {
        match self {
            Self::Face(face) => Some(face),
            Self::Edge(_) | Self::Vertex(_) | Self::Outline(_) | Self::Datum(_) => None,
        }
    }

    /// The hovered edge, when the cursor is over one.
    pub fn edge(&self) -> Option<&EdgeSelection> {
        match self {
            Self::Edge(edge) => Some(edge),
            Self::Face(_) | Self::Vertex(_) | Self::Outline(_) | Self::Datum(_) => None,
        }
    }

    /// The hovered vertex, when the cursor is over one.
    pub fn vertex(&self) -> Option<&VertexSelection> {
        match self {
            Self::Vertex(vertex) => Some(vertex),
            Self::Face(_) | Self::Edge(_) | Self::Outline(_) | Self::Datum(_) => None,
        }
    }

    /// The hovered profile, when the cursor is over one's outline.
    pub fn profile(&self) -> Option<RecipeNodeId> {
        match self {
            Self::Outline(node) => Some(*node),
            Self::Face(_) | Self::Edge(_) | Self::Vertex(_) | Self::Datum(_) => None,
        }
    }

    /// The hovered datum, when the cursor is over one's square.
    pub fn datum(&self) -> Option<RecipeNodeId> {
        match self {
            Self::Datum(node) => Some(*node),
            Self::Face(_) | Self::Edge(_) | Self::Vertex(_) | Self::Outline(_) => None,
        }
    }

    /// This hover as the selection a click on it would make.
    pub fn selection(&self) -> Selection {
        match self {
            Self::Face(face) => Selection::Face(face.clone()),
            Self::Edge(edge) => Selection::Edge(edge.clone()),
            Self::Vertex(vertex) => Selection::Vertex(vertex.clone()),
            Self::Outline(node) | Self::Datum(node) => Selection::Node(*node),
        }
    }
}

/// What the session has selected. A typed layer-3 value: stable
/// names, recipe node ids and variable ids, never an arena key.
///
/// **Single-select, by ratification** (the GUI plan's rulings): one
/// selection, and nothing here is shaped to grow a second. Multi-select
/// is GQ7 and deferred by design.
///
/// **ONE value for the viewport and the panels.** A face picked in the
/// viewport and a node clicked in the graph write the same field, which
/// is what makes "click a face, watch its feature highlight" a
/// property of the state rather than of two widgets agreeing —
/// [`Selection::node`] is the one inversion both read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Selection {
    /// Nothing selected.
    #[default]
    None,
    /// A recipe node, selected in the recipe graph — or a profile,
    /// picked in the viewport by its drawn outline.
    Node(RecipeNodeId),
    /// One of the bodies a node draws, a pattern's member or a split's
    /// half: what is selected where a tool's set lets go of an entity on
    /// it. No click makes one. A node that draws one body is
    /// [`Self::Node`].
    Body(crate::nodes::DrawnBody),
    /// A document variable, selected in the property panel — where
    /// the expression-driven refusal's affordance navigates to. Keyed
    /// by the variable's id, so a rename keeps it selected.
    Variable(VarId),
    /// A face, picked in the viewport.
    Face(FaceSelection),
    /// An edge, picked in the viewport — what a blend is authored
    /// against.
    Edge(EdgeSelection),
    /// A vertex, picked in the viewport — what a mate's point reads.
    Vertex(VertexSelection),
}

impl Selection {
    /// The recipe node this selection is about, when it is about one:
    /// the node itself, or the feature a picked face belongs to
    /// ([`FaceSelection::feature`] — the node that MADE the face, not
    /// the copy that drew it).
    ///
    /// **The one home for the viewport→graph inversion.** The recipe
    /// graph's mark and the property panel's slot rows both read
    /// it, so a face pick reaches them without either of them knowing
    /// what a face is. `None` for a pick nothing in `doc` places: it
    /// marks, lights and offers no feature.
    pub fn node(
        &self,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> Option<RecipeNodeId> {
        match self {
            Self::Node(id) => Some(*id),
            Self::Body(body) => Some(body.node()),
            Self::Face(face) => face.feature(doc),
            Self::Edge(edge) => edge.feature(doc),
            Self::Vertex(vertex) => vertex.feature(doc),
            Self::None | Self::Variable(_) => None,
        }
    }

    /// **The node a seated tool takes from this selection**: the node
    /// itself for a graph click, and for a viewport pick the node whose
    /// DRAWN body the ray met ([`FaceSelection::node`]).
    ///
    /// A different question from [`Selection::node`], and the two
    /// answers differ exactly where it matters to a tool. The feature
    /// that minted a face is upstream of every node that carried it:
    /// a face on a moved copy was minted by the original's extrude
    /// (a placement mints no name), and a flat on a filleted body by
    /// the feature the fillet consumed. A tool fed that feature would
    /// author against a body sitting somewhere the user did not click,
    /// or against geometry the picture no longer shows. So the graph's
    /// mark and the property panel ask [`Selection::node`], and
    /// every seated tool asks this — `crate::tools`' one pick route.
    ///
    /// A pick is on a world placement's copy (A10), and a seat takes the
    /// body that placement places: [`crate::seats::Seats::pick`] reads
    /// it through [`crate::world::seat_read`].
    pub fn seat_node(&self) -> Option<RecipeNodeId> {
        match self {
            Self::Node(id) => Some(*id),
            Self::Body(body) => Some(body.node()),
            Self::Face(face) => Some(face.node),
            Self::Edge(edge) => Some(edge.node),
            Self::Vertex(vertex) => Some(vertex.node),
            Self::None | Self::Variable(_) => None,
        }
    }

    /// **The output body a viewport pick hit** ([`FaceSelection::body`]),
    /// beside [`Selection::seat_node`]; a graph click names none.
    pub fn seat_body(&self) -> Option<u32> {
        match self {
            Self::Body(body) => Some(body.body()),
            Self::Face(face) => Some(face.body),
            Self::Edge(edge) => Some(edge.body),
            Self::Vertex(vertex) => Some(vertex.body),
            Self::None | Self::Node(_) | Self::Variable(_) => None,
        }
    }

    /// The picked face, when the selection is one.
    pub fn face(&self) -> Option<&FaceSelection> {
        match self {
            Self::Face(face) => Some(face),
            Self::None
            | Self::Node(_)
            | Self::Body(_)
            | Self::Variable(_)
            | Self::Edge(_)
            | Self::Vertex(_) => None,
        }
    }

    /// The picked edge, when the selection is one.
    pub fn edge(&self) -> Option<&EdgeSelection> {
        match self {
            Self::Edge(edge) => Some(edge),
            Self::None
            | Self::Node(_)
            | Self::Body(_)
            | Self::Variable(_)
            | Self::Face(_)
            | Self::Vertex(_) => None,
        }
    }

    /// The picked vertex, when the selection is one.
    pub fn vertex(&self) -> Option<&VertexSelection> {
        match self {
            Self::Vertex(vertex) => Some(vertex),
            Self::None
            | Self::Node(_)
            | Self::Body(_)
            | Self::Variable(_)
            | Self::Face(_)
            | Self::Edge(_) => None,
        }
    }

    /// **The nodes this selection names**: the node itself, or for a
    /// picked entity the node that minted its name, the feature that
    /// made the entity ([`FaceSelection::feature`]) — a different node
    /// where the name was carried — and the node whose body was hit.
    /// The session keeps them spoken as the selection is made
    /// (`DocSession::selection_said`), so a sentence about a selection
    /// whose node was deleted since says the last label it had.
    pub fn nodes(
        &self,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> Vec<RecipeNodeId> {
        // The node that spelled the name, where it is this document's.
        let picked = |name: &StableName, feature: Option<RecipeNodeId>, on| {
            let spelled = match doc.read_at(on).whose(name) {
                pncad::select::Whose::Here => Some(name.node),
                pncad::select::Whose::Part(_) | pncad::select::Whose::Unknown => None,
            };
            spelled.into_iter().chain(feature).chain([on]).collect()
        };
        match self {
            Self::Node(id) => vec![*id],
            Self::Body(body) => vec![body.node()],
            Self::Face(face) => picked(&face.name, face.feature(doc), face.node),
            Self::Edge(edge) => picked(&edge.name, edge.feature(doc), edge.node),
            Self::Vertex(vertex) => picked(&vertex.name, vertex.feature(doc), vertex.node),
            Self::None | Self::Variable(_) => Vec::new(),
        }
    }

    /// Whether `doc` holds everything the selection names: its nodes
    /// ([`Self::nodes`]), the feature a picked entity is of among them, or
    /// its variable. Not whether a picked entity
    /// still resolves on them, which a run says.
    pub fn held_by(&self, doc: &pncad::document::Doc<pncad::document::ProfileProgram>) -> bool {
        match self {
            Self::Variable(var) => doc.var(*var).is_some(),
            Self::Face(_) | Self::Edge(_) | Self::Vertex(_) if self.node(doc).is_none() => false,
            _ => self.nodes(doc).into_iter().all(|id| doc.node(id).is_some()),
        }
    }

    /// The selected entity's stable name, when the selection is a
    /// picked entity — the one question the resolution check asks that
    /// does not care which kind was picked.
    pub fn entity_name(&self) -> Option<&StableName> {
        match self {
            Self::Face(face) => Some(&face.name),
            Self::Edge(edge) => Some(&edge.name),
            Self::Vertex(vertex) => Some(&vertex.name),
            Self::None | Self::Node(_) | Self::Body(_) | Self::Variable(_) => None,
        }
    }
}

/// Whether the selection still denotes something in the evaluation on
/// screen — the ratified resolution-failure semantics
/// (`docs/SELECT-DESIGN.md` §4), as a value.
///
/// **A vanished reference is a STATE, not an event.** Nothing clears
/// the selection when the thing it names stops existing (an undo goes
/// back to what its press replaced, `OpOutcome::selects`): the name
/// stays, this verdict changes, and the chrome renders the unresolved
/// state distinctly while the affordances that need a live entity
/// switch off. That is the whole of GQ7's recorded constraint (tools
/// survive the referenced entity vanishing) at v1's single-select
/// scope.
#[derive(Clone, Debug, PartialEq)]
pub enum Standing {
    /// There is nothing selected to resolve.
    Empty,
    /// A node selection, and whether the document still holds it.
    Node {
        /// The node.
        node: RecipeNodeId,
        /// Whether it is still in the recipe.
        present: bool,
    },
    /// A variable selection, and whether the document still declares
    /// it.
    Variable {
        /// The variable, as the document spoke it.
        var: SpokenVar,
        /// Whether it is still declared.
        present: bool,
    },
    /// A face selection, and the resolution verdict its name got.
    Face {
        /// The selection.
        face: FaceSelection,
        /// What the shipped resolution machinery answered, the node an
        /// indeterminate verdict waits on named as its row
        /// names it ([`crate::nodes::resolution_as_drawn`]) — `None`
        /// when there is no evaluation to answer against yet, which is
        /// neither "live" nor "vanished" and is not reported as
        /// either.
        ///
        /// Boxed for the reason [`super::Refusal::Edit`] is: a `Resolution`
        /// carrying a diagnosis and a tombstone is an order of
        /// magnitude wider than the other arms here, and this value is
        /// returned by value on every frame.
        ///
        /// Its `through` may be a mate, which is not the DAG ancestor
        /// `NodeStanding` documents
        /// (`work/wire/kernel-standing-names-a-cluster-refused-node-as-its-own-failure`).
        resolution: Option<Box<Resolution>>,
    },
    /// An edge selection, and the resolution verdict its name got.
    ///
    /// The same shape as [`Standing::Face`] because it is the same
    /// question asked of the same machinery: `resolve` takes a stable
    /// name and does not care which kind of entity minted it, so an
    /// edge selection survives its referent vanishing by exactly the
    /// face arm's rule rather than by a second implementation of it.
    Edge {
        /// The selection.
        edge: EdgeSelection,
        /// What the shipped resolution machinery answered, read as
        /// [`Standing::Face`]'s is — `None` when there is no evaluation
        /// to answer against yet.
        resolution: Option<Box<Resolution>>,
    },
    /// A vertex selection, and the resolution verdict its name got —
    /// [`Standing::Edge`]'s argument, unchanged.
    Vertex {
        /// The selection.
        vertex: VertexSelection,
        /// What the shipped resolution machinery answered, read as
        /// [`Standing::Face`]'s is.
        resolution: Option<Box<Resolution>>,
    },
}

/// **Whether a picked name's verdict still denotes its entity** — the
/// one reading of a [`Resolution`] every surface that holds a pick
/// makes: a live selection, an unresolved one, and a placement editor pick
/// that survives a landing.
///
/// A name that no longer denotes and a run that cannot say are both
/// "no": only a pick that resolves may be acted on.
pub fn resolves(resolution: &Resolution) -> bool {
    match resolution {
        Resolution::Resolved(_) => true,
        Resolution::Failed(_) | Resolution::Indeterminate(_) => false,
    }
}

impl Standing {
    /// Whether the selection denotes something the chrome may edit
    /// against.
    ///
    /// The one predicate the dependent affordances read. A face whose
    /// name did not resolve is NOT live; so is one with no evaluation
    /// behind it yet, because "we cannot tell" and "yes" are not the
    /// same answer and only one of them may enable a button.
    pub fn live(&self) -> bool {
        match self {
            Self::Empty => false,
            Self::Node { present, .. } | Self::Variable { present, .. } => *present,
            Self::Face { resolution, .. }
            | Self::Edge { resolution, .. }
            | Self::Vertex { resolution, .. } => resolution.as_deref().is_some_and(resolves),
        }
    }

    /// **What the chrome says about this selection's standing**, or
    /// `None` while it still denotes (or there is none). Each node said
    /// by `by`, so a node the shown document holds is a link where it is
    /// drawn; `landed` is the document the verdict was asked over.
    ///
    /// **Every arm is a state, never an error, and none is loud**: a
    /// selection that no longer denotes is the reader's pointer, not
    /// their work, and the pick is kept so it resolves again when its
    /// node does. Where a failed node is the reason, it is named as the
    /// row that carries the cause — the standing has already been read
    /// as its row reads it
    /// ([`crate::nodes::resolution_as_drawn`]), so a poisoned standing
    /// names the failed row it points at. A node the run does not hold
    /// is said against `landed`, never as the run's pairing: one the
    /// document does not hold (deleted, undone) is not in it. A name
    /// that no longer resolves says so in the resolution machinery's
    /// words; no evaluation yet is said as that.
    pub fn said(
        &self,
        landed: Option<&pncad::document::Doc<pncad::document::ProfileProgram>>,
        by: pncad::document::Speaker<'_>,
    ) -> Option<pncad::document::Sentence> {
        use pncad::document::{NodeStanding, Said, sentence};
        use pncad::select::AboutReference;
        let (noun, resolution) = match self {
            Self::Empty
            | Self::Node { present: true, .. }
            | Self::Variable { present: true, .. } => {
                return None;
            }
            Self::Node { present: false, .. } => return Some(sentence!("deleted")),
            Self::Variable {
                var,
                present: false,
            } => return Some(super::Refusal::undeclared_said(var, by)),
            Self::Face { resolution, .. } => ("face", resolution.as_deref()),
            Self::Edge { resolution, .. } => ("edge", resolution.as_deref()),
            Self::Vertex { resolution, .. } => ("vertex", resolution.as_deref()),
        };
        let this = format_args!("this {noun}");
        let Some(resolution) = resolution else {
            return Some(sentence!("no evaluation yet to resolve this against"));
        };
        Some(match resolution {
            Resolution::Resolved(_) => return None,
            // A minting node the document neither holds nor has a mint
            // of: an undo rolls the mint back with the node, so the
            // kernel's "never minted" is not this document's history to
            // tell (`Doc::has_minted`); it is said as not in it.
            Resolution::Failed(pncad::select::ResolutionFailure {
                error:
                    pncad::select::ResolveError::NodeGone {
                        edit: editor_core::resolve::RecipeEditRef::ForeignNode { node },
                        ..
                    },
                ..
            }) => sentence!(
                this,
                " was on ",
                by.node(*node),
                ", which is not in this document"
            ),
            // The same of the read a name is resolved in.
            Resolution::Failed(pncad::select::ResolutionFailure {
                error:
                    pncad::select::ResolveError::ReadGone {
                        read,
                        edit: pncad::select::ReadEdit::Foreign,
                        ..
                    },
                ..
            }) => {
                let read = read.to_string();
                sentence!(
                    this,
                    " was read in ",
                    read.as_str(),
                    ", which is not in this document"
                )
            }
            Resolution::Failed(failure) => {
                Said(&AboutReference(&failure.error, this), by).sentence()
            }
            Resolution::Indeterminate(cause) => match cause.standing {
                NodeStanding::Failed { node } | NodeStanding::Poisoned { through: node, .. } => {
                    sentence!(this, " waits on ", by.node(node), ", which failed")
                }
                NodeStanding::NotEvaluated { node } => {
                    sentence!(
                        this,
                        " waits on ",
                        by.node(node),
                        ", which has not evaluated yet"
                    )
                }
                // The run did not hold the node: said against the
                // landed document, never as the run's pairing.
                NodeStanding::NotInDocument { node } => match landed {
                    // The pick's own node, still in the document, defines
                    // no body by the number it was picked on
                    // (`nodes::pick_resolution`'s last arm).
                    Some(doc) if doc.node(node).is_some() => sentence!(
                        this,
                        " was picked on a body ",
                        by.node(node),
                        " no longer defines"
                    ),
                    // Deleted, undone, or a part's own node: the document
                    // does not hold it.
                    Some(_) | None => sentence!(
                        this,
                        " was on ",
                        by.node(node),
                        ", which is not in this document"
                    ),
                },
                NodeStanding::Members { .. } => {
                    sentence!(this, " cannot be resolved right now: ", Said(cause, by))
                }
            },
        })
    }

    /// The typed unresolved verdict, when the selection has one.
    ///
    /// `Some` exactly when a picked entity's name failed to resolve or
    /// the evaluation could not answer for it — the two arms that
    /// render distinctly, for a face and for an edge alike.
    pub fn unresolved(&self) -> Option<&Resolution> {
        match self {
            Self::Face { resolution, .. }
            | Self::Edge { resolution, .. }
            | Self::Vertex { resolution, .. } => resolution
                .as_deref()
                .filter(|resolution| !resolves(resolution)),
            Self::Empty | Self::Node { .. } | Self::Variable { .. } => None,
        }
    }
}

/// The selection holds the face or edge it picked.
impl Holds for Selection {
    fn held(&mut self) -> Vec<Held<'_>> {
        match self {
            Self::Face(face) => vec![Held::One(face)],
            Self::Edge(edge) => vec![Held::One(edge)],
            Self::Vertex(vertex) => vec![Held::One(vertex)],
            Self::None | Self::Node(_) | Self::Body(_) | Self::Variable(_) => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use pncad::document::{RecipeNodeId, SpokenVar, VarId, VarName};

    use pncad::document::Speaker;

    use super::Standing;

    /// **A selection whose referent is gone is said, and quietly**:
    /// a deleted node and an undeclared variable each have words, and a
    /// present one or none has none.
    #[test]
    fn a_vanished_node_or_parameter_is_said_and_a_present_one_is_not() {
        let node = |present| Standing::Node {
            node: RecipeNodeId::new(0, 3),
            present,
        };
        let standing = |present| Standing::Variable {
            var: SpokenVar::new(VarId::new(0, 7), Some(VarName::from_static("thickness"))),
            present,
        };
        let said = |standing: Standing| standing.said(None, Speaker::TAG).map(|s| s.to_string());
        assert_eq!(said(node(false)).as_deref(), Some("deleted"));
        assert_eq!(
            said(standing(false)).as_deref(),
            Some("variable thickness is not in this document")
        );
        assert_eq!(said(node(true)), None, "a present node");
        assert_eq!(said(standing(true)), None, "a declared variable");
        assert_eq!(said(Standing::Empty), None, "nothing selected");
    }
}
