//! **The kernel's verb vocabulary** — one payload type per run door and
//! the closed [`VerbKind`] naming the operations that have been migrated
//! onto it, with the run dispatch and the parameter→field flow that only
//! the operation itself knows.
//!
//! # What it is NOT, yet
//!
//! It is not "every operation a recipe door can invoke", and reading it
//! that way would misjudge every later unit's cost. **What lives here**
//! is the blend pair, the two sweeps
//! (extrude and revolve), the boolean's three regularized ops, the
//! split, the shell and the draft. Every other door — transform, pattern, loft,
//! sweep along a path, measure — still runs the way it always did, and
//! is reached by `editor-core`'s lowering calling its op crate
//! directly. This crate is the SEAT the rest migrate onto, not a
//! description of where they are.
//!
//! **And a verb here need not be a verb the DOCUMENT can author.** The
//! vocabulary is complete per verb — its door, its record and its
//! refusal — whether or not a `Node` builds it, and every commitment
//! keyed on the vocabulary states what a kernel-only verb means rather
//! than skipping the row (`editor-core`'s content tag is an `Option`
//! for exactly that). Today every verb has a node; the shape stays for the next verb that ships kernel-first.
//!
//! The design's cost claim is scoped the same way and is not
//! demonstrated here: what these units show is that the migrated verbs
//! share the correspondence pattern and one tag function. Whether that
//! reduces the price of the NEXT verb is measured at the next verb.
//!
//! # What lives here, and what may never
//!
//! A verb's payload ([`Blend`], [`Boolean`], [`Members`], [`Extrude`],
//! [`Revolve`], [`Split`], [`Shell`], [`Draft`]) is the operation's parameters reified as plain data:
//! scalars at `T`, entity references as arena keys. Operand bodies are
//! NOT in the payload — they are borrowed at run time, and the payload's
//! type is the door that answers it instead (one body in and one out
//! for the blends, two bodies for the boolean, a list of member bodies
//! for the boolean's union and intersect over a list, one validated PROFILE for
//! the sweeps, one body in and TWO sides out for the split, and the
//! shell's and the draft's own doors — the blends' two ends at a scalar
//! that can certify — each a method of its payload type). Everything else a verb is committed to belongs to
//! whoever owns that commitment, not here: the content-key tag beside
//! `editor-core`'s memo machinery, the wire spelling on `Node`'s serde
//! derives, the Python constructor, the viewer's tree label. This
//! crate says nothing about any of them.
//!
//! That is the layering line drawn once and enforced by
//! `tests/layer_guard.rs`: no serde, no `Expr`, no `StableName`, no
//! `RecipeNodeId`. Those are the recipe vocabulary and they live above.
//! What may sit beside the arenas is LOWERED pure data compared only
//! for identity.
//!
//! # Why a crate of its own
//!
//! The vocabulary spans crates: the blend pair and the two sweeps are
//! `sweep`'s, the boolean, the split, the shell and the draft are `topo`'s, and more
//! follow. Hosting the enum in either op crate would make one of
//! them name the other's ops, so it sits above both and below
//! `editor-core`, which is the only consumer.
//!
//! # What the birth record is for
//!
//! Each door hands back its own family's per-entity birth record, typed:
//! [`VerbOut`] carries it beside the body, [`SplitOut`] beside the split's
//! two sides, and a sweep's bundle is its record with the body inside. A
//! verb without a birth record cannot join this vocabulary: the record is
//! what lets the document layer mint derivation-path names for what the
//! operation created, and an operation whose output cannot be named is one
//! no recipe can build on. A draft creates nothing and keeps every key, so
//! its record is the lineage that says so ([`topo::Lineage`]).
//!
//! # The name
//!
//! **A verb here is the KERNEL's — an operation on a body**, named by
//! [`VerbKind`]. [`profile::Verb`] is the sketch program's — which
//! transition a [`profile::Step`] takes; `editor-core`'s content-key
//! prose calls it the profile vocabulary. This crate has no type of
//! that name, so a bare `Verb` anywhere is the sketch program's.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
pub mod flow;
#[cfg(all(shared_generics, not(test)))]
mod mono_anchors;
mod run;
mod verb;

pub use flow::{EdgeScalar, FieldRole, FlowSource, ParamFlow, RoleFamily, ScalarParam};
pub use run::{BooleanRecord, DoorScalar, PairOut, PlacedPairOut, SplitOut, VerbError, VerbOut};
pub use verb::{Blend, Boolean, Draft, Extrude, Members, Revolve, Shell, Split, VerbKind};
