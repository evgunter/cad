//! **The Python word for a recipe node's KIND**, and the one
//! exhaustive match that mints it.
//!
//! `Doc.node_kind` is the read half of the `Node.*` constructor
//! family: a Python row that authored a recipe can ask what kind of
//! node an id holds without evaluating the document and without
//! reading its saved text.
//!
//! # Why the match is the mechanism
//!
//! The vocabulary below is drawn from ONE `match` over the kernel's
//! [`Node`] with **no wildcard arm**. A node kind added kernel-side
//! and given no Python word therefore does not compile, which is the
//! same device this crate's `surface_census` test module uses one
//! layer up: the witness is a match on the kernel tag, never a
//! hand-kept list that compiles green while short.
//!
//! A word is the READ half. That every variant can also be AUTHORED
//! — a `Node.*` constructor, or a listed reason there is none — is
//! the binding census's member rule
//! (`tests/test_binding_census.py`,
//! `test_every_member_of_a_matched_type_is_spelled_or_listed`).
//!
//! # The words are not the wire's words
//!
//! The saved text spells a node by its Rust variant identifier
//! (`"InstantiatePart"`), because that is serde's rendering of the enum
//! and it belongs to the persistence format's own compatibility
//! contract. The words here are snake_case, the convention every
//! other stable string this crate publishes already follows
//! ([`crate::tags`], `Value.kind`). The two vocabularies are
//! deliberately separate: a wire spelling may not move without a
//! format decision, and a Python word may not move without a public
//! API decision, and neither should be able to drag the other.
//!
//! # A node's kind is not its value's kind
//!
//! An extrude, a placement and a placed union all evaluate to a value
//! whose `kind` is `"body"` — that tag is the PAYLOAD's shape. Telling
//! the recipes apart is what this vocabulary is for.

use pncad::document::Node;

/// The stable Python word for `node`'s kind.
///
/// One word per [`Node`] variant.
///
/// The full vocabulary is pinned by
/// `the_node_kind_vocabulary_matches_its_committed_roster` in
/// `src/tests.rs` and listed for callers in `pncad.pyi`.
pub fn node_kind<P>(node: &Node<P>) -> &'static str {
    match node {
        Node::Profile(_) => "profile",
        Node::Path(_) => "path",
        Node::Extrude { .. } => "extrude",
        Node::Revolve { .. } => "revolve",
        Node::Tube { .. } => "tube",
        Node::HollowTube { .. } => "hollow_tube",
        Node::Loft { .. } => "loft",
        Node::Sweep { .. } => "sweep",
        Node::Fillet { .. } => "fillet",
        Node::Chamfer { .. } => "chamfer",
        Node::Shell { .. } => "shell",
        Node::Draft { .. } => "draft",
        Node::Import { .. } => "import",
        Node::Split { .. } => "split",
        Node::Mirror { .. } => "mirror",
        Node::Union { .. } => "union",
        Node::Intersect { .. } => "intersect",
        Node::Assemble { .. } => "assemble",
        Node::Subtract { .. } => "subtract",
        Node::Place { .. } => "place",
        Node::Datum { .. } => "datum",
        Node::World => "world",
        Node::Space => "space",
        Node::InstantiatePart { .. } => "instantiate_part",
        Node::Measure { .. } => "measure",
        Node::Assertion(_) => "assertion",
    }
}
