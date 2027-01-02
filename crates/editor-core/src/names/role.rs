//! The N1 role vocabulary: [`StableName`], [`RolePath`], the closed
//! per-op [`RoleSeg`] enum, and the N2 [`Qualifier`] verdicts.
//!
//! # Organization (spec D2, reported choice)
//!
//! ONE closed enum with op-grouped variants, not per-op enums
//! composed: role arguments are themselves names (N1's composition),
//! so a heterogeneous `Vec<RoleSeg>` is the natural spine and a
//! single enum keeps it flat. Variants are grouped and documented by
//! op; each group is versioned with its op's contract.
//!
//! # Kind tagging (spec D1, reported choice)
//!
//! A RUNTIME kind tag ([`EntityKind`] field), not phantom typing:
//! coincidence rows, table keys, and (PR 4) hit-test returns all need
//! kind-heterogeneous collections, and the F3 serialization story
//! wants one concrete type. Kind agreement is enforced at emission
//! (the table refuses a name whose kind disagrees with its entity).
//!
//! **One caller does want the kind at COMPILE time**, and gets it from
//! a type beside the tag rather than instead of it: a mate side is
//! authored as a [`FaceName`], a `StableName` whose tag is `Face` by
//! construction, and so is an interface crossing's reference.
//! The tag is still the runtime fact everything else reads — the
//! wrapper adds a door, it does not replace the field — and it exists
//! for the one place where what the name denotes is fixed by the
//! statement being made rather than discovered from it.
//!
//! # Locators
//!
//! [`ProfileEdgeRef`]/[`ProfileVertexRef`] name a profile piece by what
//! made it, never by its position (`names/README.md`, "N1, the profile
//! pieces"): an authored piece by the [`StepId`] its step was minted
//! with and its role in that step's fixed list, and a section a
//! kernel door builds — a tube's outer circle or bore — by its place
//! in that construction, under the node that owns it. The sweep
//! emitters iterate CANONICAL segments (`crates/profile/README.md`
//! V3), and the naming anchor (`eval::anchor`) hands them the locator
//! each canonical segment answers to.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use super::canonical;
use super::nest::{Descent, Kept, Stopped, descend};
use crate::node::{RecipeNodeId, SectionId, StepId, StrutId};
use crate::var::VarId;

/// **The handle a role segment holds its argument [`StableName`] by**:
/// a shared, immutable name plus one word of ORDER CACHE.
///
/// # Why the name is shared
///
/// A role path is a derivation, so a survivor's name embeds its
/// operand's name, which embeds ITS operand's, as deep as the chain
/// runs. Held by value that costs one allocation per level of descent
/// on every copy, and a boolean step copies every surviving name.
/// Held here it is one refcount bump: a survivor's argument IS the
/// operand table's name, not a transcription of it, so cloning a name
/// costs its own path and nothing below it.
///
/// # Why it carries a stamp
///
/// The [`Ord`] a name table keys on is structural, and a structural
/// compare of two names of one chain walks to the level where they
/// first differ — the bottom, for two survivors of the same descent.
/// The stamp is the escape: [`NameTable::seal_order`] walks a finished
/// table in its own key order and writes each name's POSITION in it,
/// under an epoch identifying that walk. Two names stamped by ONE walk
/// compare by position in O(1), and the answer is the structural one
/// because the walk enumerated a structurally-ordered map. Two names
/// from different walks, or either one unstamped, fall back to the
/// structural compare.
///
/// So the stamp is a cache and never a decision: [`NameRef`]'s order
/// IS [`StableName`]'s order, at every pair, and no output can depend
/// on whether a name happened to be stamped (D9).
///
/// [`NameTable::seal_order`]: super::table::NameTable::seal_order
#[derive(Clone)]
pub struct NameRef(Arc<Held>);

/// The shared payload: the name, and its cached position in the table
/// that sealed it.
struct Held {
    name: StableName,
    /// `0` while unstamped; otherwise `(epoch << 32) | (position + 1)`
    /// — the `+ 1` keeps a stamped position 0 distinguishable from
    /// "unstamped" without a second word.
    stamp: AtomicU64,
}

/// The source of sealing epochs. Monotone and process-wide: an epoch
/// identifies ONE walk over ONE table, which is what makes "same
/// epoch" mean "positions from one structurally-ordered enumeration".
static EPOCH: AtomicU32 = AtomicU32::new(1);

/// A fresh sealing epoch, or `None` once the counter is exhausted.
///
/// **An epoch is never reused.** Reuse is the one way the stamped
/// compare could answer wrongly — two names from DIFFERENT walks
/// reading as one walk's positions — so the counter SATURATES rather
/// than wrapping, and every seal after that point declines to stamp.
/// Unstamped is always safe: those names compare structurally, which
/// is the answer the stamp is a cache of. `0` is never handed out
/// because it is the spelling of "unstamped".
pub(super) fn next_epoch() -> Option<u32> {
    EPOCH
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |e| {
            (e != u32::MAX).then_some(e + 1)
        })
        .ok()
}

impl NameRef {
    /// Shares `name`.
    #[must_use]
    pub fn new(name: StableName) -> Self {
        Self(Arc::new(Held {
            name,
            stamp: AtomicU64::new(0),
        }))
    }

    /// The name itself.
    #[must_use]
    pub fn name(&self) -> &StableName {
        &self.0.name
    }

    /// The name, mutably, when this handle is its only holder.
    pub(super) fn get_mut(&mut self) -> Option<&mut StableName> {
        Arc::get_mut(&mut self.0).map(|held| &mut held.name)
    }

    /// Records this name's `position` in the `epoch` walk, unless it
    /// already carries a stamp.
    ///
    /// Stamp-once is what keeps the invariant true when one name is
    /// shared by two tables: it keeps the positions of the walk that
    /// claimed it first, and the other table's rows simply compare
    /// structurally against it.
    pub(super) fn stamp(&self, epoch: u32, position: u32) {
        // `position + 1` occupies the LOW word and must not carry into
        // the epoch field: the single position that would is declined
        // rather than stamped, and an unstamped name compares
        // structurally, which is the answer this is a cache of.
        let Some(slot) = position.checked_add(1) else {
            return;
        };
        let packed = (u64::from(epoch) << 32) | u64::from(slot);
        let _ = self
            .0
            .stamp
            .compare_exchange(0, packed, Ordering::Relaxed, Ordering::Relaxed);
    }
}

#[cfg(test)]
impl NameRef {
    /// Whether a sealing walk has claimed this name — the one thing a
    /// test needs to see that the stamp is otherwise opaque about.
    pub(crate) fn stamped_for_tests(&self) -> bool {
        self.0.stamp.load(Ordering::Relaxed) != 0
    }
}

impl core::ops::Deref for NameRef {
    type Target = StableName;

    fn deref(&self) -> &StableName {
        &self.0.name
    }
}

impl AsRef<StableName> for NameRef {
    fn as_ref(&self) -> &StableName {
        &self.0.name
    }
}

// The table looks a bare name up in a map keyed by handles, so the
// handle borrows as the name it holds. `Ord`, `Eq` and `Hash` agree
// with the name's own on every pair (the stamp is a cache), which is
// exactly `Borrow`'s contract.
impl core::borrow::Borrow<StableName> for NameRef {
    fn borrow(&self) -> &StableName {
        &self.0.name
    }
}

impl From<StableName> for NameRef {
    fn from(name: StableName) -> Self {
        Self::new(name)
    }
}

// The five walks below read `Held` rather than `NameRef`, and each
// binds every one of its fields: a third field on `Held` is an E0027
// at all five and has to be given a rendering, a comparison or a
// stated reason to sit outside one. Without the patterns it would land
// outside every one of them with no error anywhere, which is what this
// buys — the handle's own field is the `Arc`, and reading THROUGH it
// ties these impls to nothing.
//
// **No census sees this and none can.** The arrival census keys on the
// impl's own self type, and every read here goes through `self.0` — a
// tuple index into a private inner type it does not resolve. It
// reports these impls as reading no field at all, and its own
// blind-spot list says so
// (`crates/test-utils/tests/hand_written_impl_census.rs`, which names
// this file as the standing example).
// `Deref`, `AsRef` and `Borrow` are not in the group: each hands back
// `&StableName`, so its return TYPE names the one field it projects
// and there is no list that could be short.
//
// `Serialize` is not in the group either and NOT for that reason — a
// style review caught this sentence claiming it was. It returns
// `Result<S::Ok, S::Error>`, which names nothing, and it projects
// `self.0.name` in its body: the same shape this group is about. It
// sits outside because the handle has no wire form at all, which the
// note above its impl states; that reason is about serialization, not
// about return types.
//
// `NameRef::name()` and `stamped_for_tests()` read `Held`'s fields too
// and are covered by nothing here. The group's scope is the impls
// BELOW it, which is itself a hand-written list of impls no
// declaration holds — a sixth walk added under `Ord` would inherit
// this claim without being in it. Recorded rather than closed.

// The rendering a `NameRef` gave: the name, with no wrapper of
// its own. Name digests are taken over this text.
impl core::fmt::Debug for NameRef {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // The stamp is a cache of an order, never part of the value
        // (D9), so it is outside the text a digest is taken over.
        let Held { name, stamp: _ } = &*self.0;
        name.fmt(f)
    }
}

impl core::fmt::Display for NameRef {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Held { name, stamp: _ } = &*self.0;
        name.fmt(f)
    }
}

impl PartialEq for NameRef {
    fn eq(&self, other: &Self) -> bool {
        // Stamp outside equality by D9: two names that differ only in
        // whether a walk stamped them are the same name.
        let Held { name, stamp: _ } = &*self.0;
        let Held {
            name: other_name,
            stamp: _,
        } = &*other.0;
        Arc::ptr_eq(&self.0, &other.0) || name == other_name
    }
}

impl Eq for NameRef {}

impl core::hash::Hash for NameRef {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        // Agrees with `PartialEq` above, so the stamp is outside this
        // for the same reason and must stay outside it.
        let Held { name, stamp: _ } = &*self.0;
        name.hash(state);
    }
}

impl Ord for NameRef {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        // An answer the handle settles itself is recorded for a name
        // walk comparing the level that holds it (`nest::settled`).
        if Arc::ptr_eq(&self.0, &other.0) {
            super::nest::settled(core::cmp::Ordering::Equal);
            return core::cmp::Ordering::Equal;
        }
        // Both fields are read here — the stamp as the O(1) cache of
        // the structural order, the name as the answer it caches.
        let Held { name, stamp } = &*self.0;
        let Held {
            name: other_name,
            stamp: other_stamp,
        } = &*other.0;
        let (a, b) = (
            stamp.load(Ordering::Relaxed),
            other_stamp.load(Ordering::Relaxed),
        );
        // One walk stamped both, so their positions ARE their
        // structural order. A zero stamp has epoch 0, which no walk
        // ever uses, so this arm cannot fire on an unstamped pair.
        if a != 0 && (a >> 32) == (b >> 32) {
            let order = (a as u32).cmp(&(b as u32));
            super::nest::settled(order);
            return order;
        }
        name.cmp(other_name)
    }
}

impl PartialOrd for NameRef {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

// Structurally, exactly as the boxed name serialized: the handle is a
// runtime sharing decision and has no wire form of its own (F3).
impl serde::Serialize for NameRef {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        self.0.name.serialize(ser)
    }
}

impl<'de> serde::Deserialize<'de> for NameRef {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        StableName::deserialize(de).map(Self::new)
    }
}

/// Entity kinds a [`StableName`] can denote (N1: bodies are
/// first-class alongside faces/edges/vertices, Q-h).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum EntityKind {
    /// A whole body.
    Body,
    /// A face.
    Face,
    /// An edge.
    Edge,
    /// A vertex.
    Vertex,
}

impl EntityKind {
    /// The kind as a prose noun — the one spelling every user-facing
    /// message uses, so a rendered kind never leans on `Debug`.
    pub(crate) fn noun(self) -> &'static str {
        match self {
            Self::Body => "body",
            Self::Face => "face",
            Self::Edge => "edge",
            Self::Vertex => "vertex",
        }
    }

    /// The indefinite article agreeing with [`EntityKind::noun`] — the
    /// value decides it ("an edge", "a face"), so a sentence that
    /// hard-codes one is wrong for some kind it can reach. Rendered as
    /// `"{} {}"` beside the noun, or beside a whole [`StableName`]
    /// whose kind this is. `Dimension`'s `article` is the same idiom
    /// and states the rule.
    pub(crate) fn article(self) -> &'static str {
        match self {
            Self::Body | Self::Face | Self::Vertex => "a",
            Self::Edge => "an",
        }
    }
}

/// Why a [`StableName`] could not be read as a [`FaceName`].
///
/// One field, because there is one fact: a name's kind is data on the
/// name, so the only thing the constructor can report is what it found
/// instead. `found` is the word every entity-kind refusal in this
/// crate spells its answer with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NotAFaceName {
    /// What the name denotes.
    pub found: EntityKind,
}

impl core::fmt::Display for NotAFaceName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the name denotes {} {}, and a face is required here",
            self.found.article(),
            self.found.noun()
        )
    }
}

impl core::error::Error for NotAFaceName {}

/// **A [`StableName`] that denotes a FACE, by construction.**
///
/// Not to be confused with `tess-meter`'s `FaceName`, a validated text
/// token in a mesh report: one short name, two unrelated types, and
/// `demos/tour` uses both — which is why that binary spells each by
/// full path.
///
/// A name's kind is data on the name — readable with no product, no
/// table and no evaluation — so a caller that requires a face can
/// require it in the TYPE rather than re-asking the question at every
/// door. [`crate::SitedFace`], the authored spelling of a mate side,
/// and an instance's interface crossings are made of it.
///
/// **Where a `FaceName` comes from — the whole census, and its one
/// home.** Three boundaries turn DATA into a face name and each calls
/// [`FaceName::new`], which is where the kind is still a question:
///
/// - the WIRE — this type's `Deserialize`, so a file whose interface
///   crossing names an edge refuses at the load door's own parse;
/// - the PYTHON binding's name-from-text door
///   (`pncad-py`'s `py::doc`), which answers the refusal as a typed
///   Python error;
/// - the VIEWER's picked face (`viewer`'s mate tool), where a pick is
///   data until the kind is asked.
///
/// Inside the crate a face name is never re-asked, only re-derived:
/// `FaceName::map_derivation` (crate-private, below) is the single
/// door, and its signature cannot change a kind. The `Rebind` repair
/// of a crossing's `outer` (`Node::rebind_payload_names`) is its
/// caller.
///
/// The inner name is reachable by [`Deref`](core::ops::Deref) and
/// [`AsRef`], never by a public field: a field could be assigned and
/// the invariant would last exactly until someone did.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
#[serde(transparent)]
pub struct FaceName(StableName);

impl FaceName {
    /// The checked constructor — the ONE way a `FaceName` is made.
    pub fn new(name: StableName) -> Result<Self, NotAFaceName> {
        if name.kind == EntityKind::Face {
            Ok(Self(name))
        } else {
            Err(NotAFaceName { found: name.kind })
        }
    }

    /// The name back out, owned.
    pub fn into_name(self) -> StableName {
        self.0
    }

    /// **The one in-crate way a face name is re-made**: this face's
    /// DERIVATION rewritten, its kind untouched.
    ///
    /// `rewrite` is handed the minting node and the role path — the
    /// whole of what a name derives from — and answers the new pair.
    /// It is never handed the KIND and cannot return one, so a rewrite
    /// that produced a non-face is not a state this signature can
    /// express: there is no arm to refuse, assert away or call
    /// unreachable. That is the difference from [`FaceName::new`],
    /// which is the door for data whose kind is still a question.
    ///
    /// # Errors
    ///
    /// Whatever `rewrite` answers — the rewrite's own miss, carried
    /// through unchanged.
    pub(crate) fn map_derivation<E>(
        &self,
        rewrite: impl FnOnce(RecipeNodeId, &[RoleSeg]) -> Result<(RecipeNodeId, RolePath), E>,
    ) -> Result<Self, E> {
        let (node, path) = rewrite(self.0.node, &self.0.path)?;
        Ok(Self(StableName {
            kind: self.0.kind,
            node,
            path,
        }))
    }
}

impl core::ops::Deref for FaceName {
    type Target = StableName;

    fn deref(&self) -> &StableName {
        &self.0
    }
}

impl AsRef<StableName> for FaceName {
    fn as_ref(&self) -> &StableName {
        &self.0
    }
}

// The name's own rendering, forwarded: a face name reads the same
// wherever it is held, and a wrapper that re-spelled it would be a
// second vocabulary for one fact.
impl core::fmt::Display for FaceName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
    }
}

// THE WIRE'S DOOR. `Deserialize` goes through [`FaceName::new`], so a
// file whose interface crossing names an edge is refused where the bytes are
// read — in the load door's own `PersistError::Unreadable` class,
// which is what "this build's types rejected these bytes" means — and
// no walk downstream has to re-ask the question.
impl<'de> serde::Deserialize<'de> for FaceName {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let name = StableName::deserialize(de)?;
        Self::new(name).map_err(serde::de::Error::custom)
    }
}

/// N1's stable name: a derivation path — the minting node plus an
/// op-typed role path. Float-free and arena-key-free by construction;
/// serialization is structural (F3, PR 6).
///
/// A name nests whole names inside its segments, as deep as its
/// derivation runs, so its `Drop`, `Clone`, `Debug`, `PartialEq`,
/// `Hash`, `Ord` and serde impls are written by hand, one level at a
/// time (`names::nest`), and none recurses on the nesting. `Clone`,
/// `PartialEq`, `Ord`, serde and `Debug` under `{:?}` and `{:#?}` give
/// the derived impls' answers; `Hash` is consistent with `Eq`.
pub struct StableName {
    /// The entity kind this name denotes (N1's `K`, runtime-tagged —
    /// module docs).
    pub kind: EntityKind,
    /// The recipe node whose operation minted the entity (for
    /// pass-through ops — the set `verbatim_edge` states — the
    /// ORIGINAL minting node: those ops contribute no segment).
    pub node: RecipeNodeId,
    /// The role path within that operation.
    pub path: RolePath,
}

// The human-readable rendering: the path as a structure is the machine
// channel; a person reads it in words ([`super::LeafRole`]), each node
// and step by its tag, in full (`the end cap of node 000000000003`).
// Article-led, so a sentence takes it as a noun phrase. This is
// [`crate::SiteSpeaker::name`] said by tag, the one spelling every sentence
// that names a name forwards.
impl core::fmt::Display for StableName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}",
            crate::sentence!(crate::spoken::Speaker::TAG.unread().name(self))
        )
    }
}

/// Where the trailing run of `Fragment` segments of `path` starts: the
/// length of what they qualify. The one reading of "a name with only
/// fragments after it", for a group's parent, its cutters, a seam row
/// and a name said in words alike.
pub(crate) fn fragment_tail_start(path: &[RoleSeg]) -> usize {
    path.iter()
        .rposition(|s| !matches!(s, RoleSeg::Fragment(_)))
        .map_or(0, |i| i + 1)
}

/// **The line edge `name` lies on** (N2): the name with every piece
/// qualifier (`Fragment(Ends)`) removed, at every depth of wrapping —
/// through each segment that carries one entity of an earlier node
/// ([`wrapped_edge`]). A name that is not an edge's is its own line,
/// and so is an edge's that holds no piece qualifier: the same handle
/// comes back.
///
/// Iterative, like the rest of a name's structural walks: a name nests
/// as deep as its derivation, with no bound.
#[must_use]
pub(crate) fn edge_line(name: &NameRef) -> NameRef {
    line_through(name, false)
}

/// **The line a side of a face's own loop is cited by** (N1): [`edge_line`],
/// read through a blend's cut too ([`RoleSeg::BandCut`]). What a band
/// leaves of an edge is that edge, shortened, and a shortened edge is cited
/// as itself.
#[must_use]
pub(crate) fn side_line(name: &NameRef) -> NameRef {
    line_through(name, true)
}

/// [`edge_line`], and with `cuts` [`side_line`].
fn line_through(name: &NameRef, cuts: bool) -> NameRef {
    let cut = |seg: &RoleSeg| cuts && matches!(seg, RoleSeg::BandCut(_));
    // Down the wrapper chain: each level's path with its piece
    // qualifiers popped, and whether popping changed it.
    let mut levels: Vec<(&NameRef, RolePath, bool)> = Vec::new();
    let mut cur = name;
    while cur.kind == EntityKind::Edge {
        let mut path = cur.path.clone();
        while matches!(path.last(), Some(RoleSeg::Fragment(Qualifier::Ends(_)))) {
            path.pop();
        }
        let popped = path.len() != cur.path.len();
        let inner = match (path.len(), cur.path.first()) {
            (1, Some(RoleSeg::BandCut(n))) if cuts => Some(n),
            (1, Some(seg)) => wrapped_edge(seg),
            _ => None,
        };
        levels.push((cur, path, popped));
        match inner {
            Some(n) => cur = n,
            None => break,
        }
    }
    // Back up: a level is rebuilt where it popped a qualifier or the
    // edge it wraps lies on a line other than itself.
    let mut line: Option<NameRef> = None;
    while let Some((orig, mut path, popped)) = levels.pop() {
        if line.is_some() && matches!(path.as_slice(), [seg] if cut(seg)) {
            continue;
        }
        let inner_moved = match (&line, path.as_mut_slice()) {
            (Some(l), [seg]) => match wrapped_edge_mut(seg) {
                Some(slot) if !Arc::ptr_eq(&slot.0, &l.0) => {
                    *slot = l.clone();
                    true
                }
                _ => false,
            },
            _ => false,
        };
        line = Some(if popped || inner_moved {
            NameRef::new(StableName {
                kind: orig.kind,
                node: orig.node,
                path,
            })
        } else {
            orig.clone()
        });
    }
    line.unwrap_or_else(|| name.clone())
}

/// **The lines that a side of a face's own loop is on**, `line` being its
/// [`side_line`]: those that an operation joined it out of (N3), or itself.
pub(crate) fn lines_of_side(line: &NameRef) -> Vec<NameRef> {
    joined_lines(line).unwrap_or_else(|| vec![line.clone()])
}

/// The lines that the line `line` joined (N3), each as it would be
/// spelled there alone: for an edge that an operation merged from several,
/// those, under every wrapper that `line` has over the set
/// ([`wrapped_edge`]). `None` for a line of one edge.
///
/// `line` is a [`side_line`], and so is each. Iterative, as it is.
fn joined_lines(line: &NameRef) -> Option<Vec<NameRef>> {
    let mut wrappers: Vec<&NameRef> = Vec::new();
    let mut at = line;
    let set = loop {
        match at.path.as_slice() {
            [RoleSeg::Merged(set)] => break set,
            [seg] => {
                wrappers.push(at);
                at = wrapped_edge(seg)?;
            }
            _ => return None,
        }
    };
    let each = set.iter().map(|one| {
        let mut one = side_line(&NameRef::new(one.clone()));
        for wrapper in wrappers.iter().rev() {
            let mut over = wrapper.name().clone();
            let [seg] = over.path.as_mut_slice() else {
                unreachable!("a wrapper is one segment")
            };
            let Some(slot) = wrapped_edge_mut(seg) else {
                unreachable!("a wrapper carries the edge it is over")
            };
            *slot = one;
            one = NameRef::new(super::canonical::form(over));
        }
        one
    });
    Some(each.collect())
}

/// The segments [`edge_line`] reads through, as one match over `$seg`
/// answering the earlier edge each carries: the one list behind
/// [`wrapped_edge`] and its mutable twin, which match ergonomics give a
/// shared or a mutable reference alike.
///
macro_rules! wrapped_edge_of {
    ($seg:expr) => {
        match $seg {
            RoleSeg::From { of: n, .. }
            | RoleSeg::SplitFragment { parent: n, .. }
            | RoleSeg::Member { of: n, .. }
            | RoleSeg::OfPart(n) => Some(n),
            _ => None,
        }
    };
}

/// The one earlier edge an edge's single segment `seg` carries, where
/// [`edge_line`] reads through it.
pub(crate) fn wrapped_edge(seg: &RoleSeg) -> Option<&NameRef> {
    wrapped_edge_of!(seg)
}

/// [`wrapped_edge`], mutably.
pub(super) fn wrapped_edge_mut(seg: &mut RoleSeg) -> Option<&mut NameRef> {
    wrapped_edge_of!(seg)
}

/// A sequence of role segments (N1). Usually length 1; composition
/// (`[From { .. }, Fragment(..)]`) grows it.
pub type RolePath = Vec<RoleSeg>;

/// Which end of the sweep vector a cap face closes. The sweep vector
/// is the extrusion vector (or the stacking from first section to
/// last), so both variants hold whichever way it points; the derived
/// `Ord` is the name table's key order and the declaration order is
/// that key order alone.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum CapEnd {
    /// Where the sweep vector ends: on the sketch plane translated by
    /// it.
    End,
    /// Where the sweep vector starts: on the sketch plane it is
    /// measured from.
    Start,
}

/// **Which of its step's pieces a profile piece is** — the role half
/// of a locator, from the fixed list its verb draws. The one type is
/// the profile crate's, which records it per segment as it replays;
/// its docs give the lists, and its `Display` is the one spelling a
/// user reads.
pub use profile::PieceRole;

/// **The wire spelling of [`PieceRole`]**: serde's derive for the
/// profile crate's type, which carries no serde of its own (the kernel
/// crates are serde-free). Externally tagged, one variant per role, so
/// a role reads back as the variant it was written as.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "profile::PieceRole")]
pub(crate) enum PieceRoleWire {
    Leg,
    RunIn,
    Arc,
    RunOut,
    Piece(u32),
}

/// **Which circle of a kernel-built section** — the tube doors'
/// section, whose shape the node kind fixes: one circle for a solid
/// tube, the outer circle and the bore for a hollow one.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum SectionCircle {
    /// The outer circle.
    Outer,
    /// A hollow section's bore.
    Bore,
}

/// **A profile edge — one piece of a profile — by what made it**,
/// never by its position.
///
/// - [`ProfileEdgeRef::Piece`] names what an author drew: the piece
///   `role` of the step minted `step`, as the member `member` of the
///   blocks enclosing it drew it. No loop index and no segment
///   index enters it, so a value edit, an outer/hole swap, a sense
///   flip or a `SetProgram` that keeps the step cannot move it; a role
///   the current values do not draw, or a step a `SetProgram` dropped,
///   denotes nothing (N1).
/// - [`ProfileEdgeRef::Section`] names what a kernel door built: piece
///   `role` of one circle of a section whose shape the minting node's
///   kind fixes (a tube's), so nothing can renumber it.
/// - [`ProfileEdgeRef::Edge`] names what a face's own loop reads: the
///   edge of the face, as the step minted `step` reads it
///   ([`crate::LoopEntry::OfFace`]). An edit that shortens the edge, or
///   that moves another of the face's, cannot move it.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ProfileEdgeRef {
    /// The piece `role` of the authored step `step`.
    Piece {
        /// The step's minted id.
        step: StepId,
        /// Which of the step's pieces.
        #[serde(with = "PieceRoleWire")]
        role: PieceRole,
        /// Which member of each block enclosing the step drew it,
        /// keyed as [`RoleSeg::Member`] is; empty outside any block,
        /// and then absent from the wire.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        member: MemberAt,
    },
    /// Piece `role` of one circle of a kernel-built section.
    Section {
        /// Which circle.
        circle: SectionCircle,
        /// Which of its pieces.
        #[serde(with = "PieceRoleWire")]
        role: PieceRole,
    },
    /// The side of a face's own loop that `edge` is.
    Edge {
        /// The id of the loop's one step.
        step: StepId,
        /// The edge, by its line ([`side_line`]), and by its ends too
        /// where the face holds more of that line.
        edge: NameRef,
    },
}

/// **The profile pieces one swept wall holds** (`names/README.md`, N1
/// "Swept walls over a run"): the run of pieces an extrude or a revolve
/// built one wall over, their locators in authored order, never empty. The
/// sides of a face's own loop have no authored order: they are a set, in
/// name order ([`PieceRun::ordered`]). A wall is over one loop, which is
/// drawn or a face's, so no run holds pieces of both kinds.
///
/// A one-piece run is spelled as that one locator, on the wire and in
/// words, so a name minted before runs existed reads back unchanged; a
/// run of several is spelled as the list.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PieceRun(Vec<ProfileEdgeRef>);

impl core::fmt::Debug for PieceRun {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.single() {
            Some(one) => one.fmt(f),
            None => f.debug_list().entries(&self.0).finish(),
        }
    }
}

impl PieceRun {
    /// The run of `pieces`, or `None` when there are none.
    #[must_use]
    pub fn new(pieces: Vec<ProfileEdgeRef>) -> Option<Self> {
        (!pieces.is_empty()).then_some(Self(pieces))
    }

    /// The run of one piece.
    #[must_use]
    pub fn one(piece: ProfileEdgeRef) -> Self {
        Self(vec![piece])
    }

    /// **The run in its canonical order**: one of a face's own sides in
    /// name order, each once, and one of authored pieces as it is.
    #[must_use]
    pub(crate) fn ordered(mut self) -> Self {
        let side = |piece: &ProfileEdgeRef| matches!(piece, ProfileEdgeRef::Edge { .. });
        if self.0.iter().all(side) {
            self.0.sort();
            self.0.dedup();
        }
        self
    }

    /// The pieces, in authored order, and a face's own sides in name order.
    #[must_use]
    pub fn pieces(&self) -> &[ProfileEdgeRef] {
        &self.0
    }

    /// The piece of a one-piece run.
    #[must_use]
    pub fn single(&self) -> Option<ProfileEdgeRef> {
        match self.0.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        }
    }

    /// Whether `piece` is one of the run's.
    #[must_use]
    pub fn holds(&self, piece: &ProfileEdgeRef) -> bool {
        self.0.contains(piece)
    }

    /// The run with each piece passed through `f`.
    ///
    /// # Errors
    ///
    /// The first error `f` returns.
    pub fn try_map<'a, E>(
        &'a self,
        f: impl FnMut(&'a ProfileEdgeRef) -> Result<ProfileEdgeRef, E>,
    ) -> Result<Self, E> {
        Ok(Self(self.0.iter().map(f).collect::<Result<_, _>>()?))
    }
}

impl From<ProfileEdgeRef> for PieceRun {
    fn from(piece: ProfileEdgeRef) -> Self {
        Self::one(piece)
    }
}

/// [`PieceRun`]'s wire spelling: the bare locator for one piece (a JSON
/// object, `ProfileEdgeRef`'s externally tagged form), the list for
/// several (a JSON array). The reader dispatches ONCE on the token it
/// meets — an object or an array — and never tries one arm and falls
/// back to the other, so a refusal inside a locator is the refusal that
/// decided the read (`persist::refusal`'s premise,
/// `scripts/gates/persist-no-backtracking.sh`).
impl serde::Serialize for PieceRun {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self.single() {
            Some(one) => one.serialize(s),
            None => self.0.serialize(s),
        }
    }
}

/// The one-dispatch reader behind [`PieceRun`]'s `Deserialize`.
struct PieceRunVisitor;

impl<'de> serde::de::Visitor<'de> for PieceRunVisitor {
    type Value = PieceRun;

    fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("a profile piece locator, or a non-empty list of them")
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<PieceRun, A::Error> {
        let one = <ProfileEdgeRef as serde::Deserialize>::deserialize(
            serde::de::value::MapAccessDeserializer::new(map),
        )?;
        Ok(PieceRun::one(one))
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<PieceRun, A::Error> {
        let mut pieces = Vec::new();
        while let Some(piece) = seq.next_element::<ProfileEdgeRef>()? {
            pieces.push(piece);
        }
        PieceRun::new(pieces)
            .ok_or_else(|| serde::de::Error::custom("a run of profile pieces holds at least one"))
    }
}

impl<'de> serde::Deserialize<'de> for PieceRun {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(PieceRunVisitor)
    }
}

/// **A profile vertex by what made it**: the vertex where the piece of
/// the same spelling starts, in authored order ([`ProfileEdgeRef`]'s
/// forms for what is drawn, read at the piece's start). A corner of a
/// face's own loop is said by the two sides that it lies between.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ProfileVertexRef {
    /// Where the piece `role` of the authored step `step` starts.
    Piece {
        /// The step's minted id.
        step: StepId,
        /// Which of the step's pieces starts here.
        #[serde(with = "PieceRoleWire")]
        role: PieceRole,
        /// The member, as [`ProfileEdgeRef::Piece`] holds it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        member: MemberAt,
    },
    /// Where piece `role` of one circle of a kernel-built section
    /// starts.
    Section {
        /// Which circle.
        circle: SectionCircle,
        /// Which of its pieces starts here.
        #[serde(with = "PieceRoleWire")]
        role: PieceRole,
    },
    /// The corner of a face's own loop between two of its sides.
    Between {
        /// The id of the loop's one step.
        step: StepId,
        /// The side that ends here as the face's walk goes, by its line
        /// ([`side_line`]), one that an operation joined as joined.
        from: NameRef,
        /// The side that starts here, likewise.
        to: NameRef,
    },
}

/// **A profile's region by what opens it** (`names/README.md`, N1 "The
/// caps of a region"): the authored step that opens the region's outer
/// loop, or the one region of a kernel-built section. How many regions
/// the profile holds, and where this one stands among them, does not
/// enter it.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub enum RegionRef {
    /// The region inside the loop the authored step `step` opens.
    Drawn {
        /// The step's minted id.
        step: StepId,
        /// The member, as [`ProfileEdgeRef::Piece`] holds it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        member: MemberAt,
    },
    /// A kernel-built section's region: it has one.
    Section,
}

impl RegionRef {
    /// The authored step that opens the region's outer loop, where it is
    /// one.
    #[must_use]
    pub fn step(&self) -> Option<StepId> {
        match self {
            Self::Drawn { step, .. } => Some(*step),
            Self::Section => None,
        }
    }
}

/// A piece outside any block prints as it did before pieces carried a
/// member: the member only where it has one. Committed test digests
/// read names and resolutions through this text
/// (`tests/fixture/digest.rs` `named` and `canonical`, `m4_pr4_ci.rs`,
/// `asm2b_multisolid.rs`).
macro_rules! piece_debug {
    ($T:ident, $sided:ident { $($side:ident),+ }) => {
        impl core::fmt::Debug for $T {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                match self {
                    Self::Piece { step, role, member } => {
                        let mut s = f.debug_struct("Piece");
                        s.field("step", step).field("role", role);
                        if !member.is_empty() {
                            s.field("member", member);
                        }
                        s.finish()
                    }
                    Self::Section { circle, role } => f
                        .debug_struct("Section")
                        .field("circle", circle)
                        .field("role", role)
                        .finish(),
                    Self::$sided { step, $($side),+ } => f
                        .debug_struct(stringify!($sided))
                        .field("step", step)
                        $(.field(stringify!($side), $side))+
                        .finish(),
                }
            }
        }
    };
}
piece_debug!(ProfileEdgeRef, Edge { edge });
piece_debug!(ProfileVertexRef, Between { from, to });

/// **What one section gives a loft's wall** ([`RoleSeg::LoftWall`]): the
/// piece the wall runs along there, or the one point both its struts pass
/// through.
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum LoftRim {
    /// A piece.
    Side(ProfileEdgeRef),
    /// A vertex: the wall comes to a point there.
    Corner(ProfileVertexRef),
    /// A point part way along this piece, which the wall comes to. The
    /// pieces do not say which point, and the struts that follow them do
    /// ([`RoleSeg::Between`]).
    Within(ProfileEdgeRef),
}

impl LoftRim {
    /// The piece the rim rests on: itself, the one that starts at the
    /// vertex, or the one the point is on.
    #[must_use]
    pub fn piece(&self) -> ProfileEdgeRef {
        match self {
            Self::Side(e) | Self::Within(e) => e.clone(),
            Self::Corner(v) => v.piece(),
        }
    }
}

/// **Where a part of a loft entity ends** ([`RoleSeg::Between`]).
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum PartEnd {
    /// Where the pieces do, at a vertex of every section it lies on.
    Vertex,
    /// At this strut of the loft's list.
    Strut(StrutId),
    /// At the strut of a wrapped loft where the sections face as this piece
    /// of this one does, as [`RoleSeg::AtFacing`] has it.
    Facing(SectionId, LoftFacing),
}

/// **What the author drew that a strut of a wrapped loft is at**
/// ([`crate::LoftMatch::Wrap`]): the strut is where the sections face as
/// this does. A wrapped loft lists no strut, so this stands where a
/// listed one's id does. An arc's start and end are as it is drawn.
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum LoftFacing {
    /// A straight side.
    Side(ProfileEdgeRef),
    /// An arc, at its start.
    ArcStart(ProfileEdgeRef),
    /// An arc, at its end.
    ArcEnd(ProfileEdgeRef),
    /// A vertex part way along a straight run, whose strut goes to a run
    /// parallel to it.
    Vertex(ProfileVertexRef),
}

impl LoftFacing {
    /// The piece it rests on: itself, or the one that starts at the
    /// vertex.
    #[must_use]
    pub fn piece(&self) -> ProfileEdgeRef {
        match self {
            Self::Side(e) | Self::ArcStart(e) | Self::ArcEnd(e) => e.clone(),
            Self::Vertex(v) => v.piece(),
        }
    }
}

impl ProfileEdgeRef {
    /// The authored step this piece belongs to, where it is one.
    #[must_use]
    pub fn step(&self) -> Option<StepId> {
        match self {
            Self::Piece { step, .. } | Self::Edge { step, .. } => Some(*step),
            Self::Section { .. } => None,
        }
    }

    /// The vertex where this piece starts; `None` for a side of a face's
    /// own loop, whose corners are said by both sides
    /// ([`ProfileVertexRef::Between`]).
    #[must_use]
    pub fn start(&self) -> Option<ProfileVertexRef> {
        Some(match self.clone() {
            Self::Piece { step, role, member } => ProfileVertexRef::Piece { step, role, member },
            Self::Section { circle, role } => ProfileVertexRef::Section { circle, role },
            Self::Edge { .. } => return None,
        })
    }

    /// The name it holds, where it holds one.
    pub(crate) fn name(&self) -> Option<&NameRef> {
        match self {
            Self::Edge { edge, .. } => Some(edge),
            Self::Piece { .. } | Self::Section { .. } => None,
        }
    }

    /// [`Self::name`], mutably.
    fn name_mut(&mut self) -> Option<&mut NameRef> {
        match self {
            Self::Edge { edge, .. } => Some(edge),
            Self::Piece { .. } | Self::Section { .. } => None,
        }
    }
}

impl ProfileVertexRef {
    /// The authored step whose piece starts here, where it is one.
    #[must_use]
    pub fn step(&self) -> Option<StepId> {
        match self {
            Self::Piece { step, .. } | Self::Between { step, .. } => Some(*step),
            Self::Section { .. } => None,
        }
    }

    /// The piece that starts here: at a corner of a face's own loop, the
    /// side that the walk goes on along, by its line.
    #[must_use]
    pub fn piece(&self) -> ProfileEdgeRef {
        match self.clone() {
            Self::Piece { step, role, member } => ProfileEdgeRef::Piece { step, role, member },
            Self::Section { circle, role } => ProfileEdgeRef::Section { circle, role },
            Self::Between { step, to, .. } => ProfileEdgeRef::Edge { step, edge: to },
        }
    }

    /// The names it holds, in order: the two sides of a face's corner.
    pub(crate) fn names(&self) -> Option<[&NameRef; 2]> {
        match self {
            Self::Between { from, to, .. } => Some([from, to]),
            Self::Piece { .. } | Self::Section { .. } => None,
        }
    }

    /// [`Self::names`], mutably.
    fn names_mut(&mut self) -> Option<[&mut NameRef; 2]> {
        match self {
            Self::Between { from, to, .. } => Some([from, to]),
            Self::Piece { .. } | Self::Section { .. } => None,
        }
    }
}

/// **What a name's profile locator denotes of a profile's partition**
/// ([`crate::program::ProfilePartition`], REFERENCES.md DM7), read whole: the
/// region a cap is, the
/// run an extrude's or a revolve's wall, rim, meridian or axis edge is
/// swept over, the corner its strut, cap vertex, latitude rim or pole
/// sits at, and the piece a loft pairs, whose seams sit at its
/// pieces' starts.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Referent {
    /// A piece.
    Piece(ProfileEdgeRef),
    /// The run one swept wall is built over.
    Wall(PieceRun),
    /// A vertex between two swept walls.
    Corner(ProfileVertexRef),
    /// A region, by the step that opens its outer loop.
    Region(RegionRef),
}

impl Referent {
    /// The pieces it rests on: a corner, the piece that starts there; a
    /// region, which rests on a step and no piece of it, none.
    pub(crate) fn pieces(&self) -> Vec<ProfileEdgeRef> {
        match self {
            Self::Piece(piece) => vec![piece.clone()],
            Self::Wall(run) => run.pieces().to_vec(),
            Self::Corner(vertex) => vec![vertex.piece()],
            Self::Region(_) => Vec::new(),
        }
    }

    /// The authored steps it rests on.
    pub(crate) fn steps(&self) -> Vec<StepId> {
        match self {
            Self::Region(region) => region.step().into_iter().collect(),
            Self::Piece(_) | Self::Wall(_) | Self::Corner(_) => self
                .pieces()
                .iter()
                .filter_map(ProfileEdgeRef::step)
                .collect(),
        }
    }
}

/// Which meridian of a revolve (the M2 band/pole/seam taxonomy).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum MeridianEnd {
    /// Partial: the start-cap side (on the sketch plane).
    Start,
    /// Partial: the end-cap side (sketch plane rotated by θ).
    End,
    /// Full: the `u = 0` seam chain (F13 seam role).
    Seam,
}

/// A split output half, by the tool plane's orientation (the plane's
/// normal side is `Above` — recipe-covariant: the tool is the split
/// node's own input).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum SplitHalf {
    /// Material on the tool plane's normal side.
    Above,
    /// Material on the opposite side.
    Below,
}

impl SplitHalf {
    /// Both halves, in output-body order.
    pub const ALL: [SplitHalf; 2] = [SplitHalf::Above, SplitHalf::Below];

    /// **The half's OUTPUT-BODY INDEX in a split's value** — the one
    /// definition of the mapping every reader of a split's table and
    /// value keys by: the emitter writes the rows under it, the
    /// product gather and the interrogation doors read the value by
    /// it, and a read of the split's port names it. `Above` is
    /// body 0 and `Below` is body 1 because that is the order the
    /// value's fields are declared in; nothing else fixes it, so
    /// nothing else may restate it.
    pub fn output_body(self) -> u32 {
        match self {
            SplitHalf::Above => 0,
            SplitHalf::Below => 1,
        }
    }

    /// **The split's output port this half is** ([`crate::Node::outputs`]):
    /// [`Self::output_body`], narrowed to a port — what a read of the
    /// half names ([`crate::Operand::Output`]).
    #[must_use]
    pub fn port(self) -> u8 {
        u8::try_from(self.output_body()).unwrap_or_else(|_| unreachable!("a split has two ports"))
    }

    /// The half's word, which is also the split's output port it is
    /// ([`crate::Node::outputs`]).
    pub fn name(self) -> &'static str {
        match self {
            SplitHalf::Above => "above",
            SplitHalf::Below => "below",
        }
    }

    /// The half that owns output body `index`, if either does — the
    /// inverse of [`SplitHalf::output_body`], DERIVED from it rather
    /// than written a second time.
    pub fn of_output_body(index: u32) -> Option<SplitHalf> {
        SplitHalf::ALL
            .into_iter()
            .find(|half| half.output_body() == index)
    }

    /// **The output-body index of this half of member `member`** of a
    /// split evaluated once per member (D10 `[repetition]`): the members
    /// in index order, each its two halves in turn, so a split evaluated
    /// once reads as its member 0 ([`Self::output_body`]). The one
    /// definition of the order; [`Self::of_member_body`] is its inverse.
    #[must_use]
    pub fn member_body(self, member: u32) -> u32 {
        member * 2 + self.output_body()
    }

    /// **Which member output body `index` of a split is a half of, and
    /// which half**: the inverse of [`Self::member_body`].
    #[must_use]
    pub fn of_member_body(index: u32) -> (u32, SplitHalf) {
        let half = SplitHalf::of_output_body(index % 2)
            .unwrap_or_else(|| unreachable!("a remainder of two is a half"));
        (index / 2, half)
    }
}

/// **A crossing's sense** (N2): where the crossed line's two sides at
/// the crossing lie against the closed body the crossing face belongs
/// to. A side lying on the face counts as inside.
///
/// An orientation is read, never chosen: a line of one edge is read as
/// the body that holds it stores the edge, and a line of several things
/// (a `Merged` line of flush edges, or a seam, whose two sides' loops
/// run opposite ways) is read along each of them, its transversal
/// crossing spelled [`Sense::Through`].
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Sense {
    /// The edge runs from outside the body into it.
    Enters,
    /// The edge runs from inside the body out of it.
    Leaves,
    /// The line lies outside the body on both sides: a touch from
    /// outside.
    Outside,
    /// The line lies in the closed body on both sides: a touch from
    /// inside.
    Inside,
    /// A transversal crossing of a line of several things: the things
    /// whose direction runs into the body, each flush edge by its name
    /// and each seam side by its face's, sorted and deduplicated.
    Through {
        /// The things on the line whose direction runs into the body.
        entering: Vec<NameRef>,
    },
}

impl Sense {
    /// The sense of the same crossing read along its one edge the other
    /// way: `Enters` and `Leaves` swap, and a touch or a `Through`,
    /// which reads no one direction, stays.
    #[must_use]
    pub fn flipped(self) -> Self {
        match self {
            Self::Enters => Self::Leaves,
            Self::Leaves => Self::Enters,
            other @ (Self::Outside | Self::Inside | Self::Through { .. }) => other,
        }
    }

    /// The sense of a Split's crossing of `edge` read against the other
    /// half: what runs into one half runs out of the other, so `Enters`
    /// and `Leaves` swap, a touch stays, and a `Through` names the
    /// line's things it did not.
    ///
    /// A split reads a seam edge by its two sides, whose loops run along
    /// it opposite ways, so exactly one side enters and the other half's
    /// `Through` names the other; a pair whose sides carry one name names
    /// it again. Any other line it reads as stored, in one direction.
    /// `None` for a `Through` neither reading gives: on a seam, one
    /// naming other than exactly one side; on any other line, any.
    #[must_use]
    pub(crate) fn other_half(&self, edge: &StableName) -> Option<Self> {
        let Self::Through { entering } = self else {
            return Some(self.clone().flipped());
        };
        let (a, b) = super::seam_pair::seam_edge_sides_carried(edge)?;
        let other = match entering.as_slice() {
            [x] if **x == a => b,
            [x] if **x == b => a,
            _ => return None,
        };
        Some(Self::Through {
            entering: vec![NameRef::new(other)],
        })
    }

    /// Whether the line passes through the body's boundary there.
    #[must_use]
    pub fn crosses(&self) -> bool {
        matches!(self, Self::Enters | Self::Leaves | Self::Through { .. })
    }
}

/// One line of a [`RoleSeg::EdgeCrossing`] run: the line, by the edge
/// it is cited as, and its sense there.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub struct RunLine {
    /// The line: an edge's name read as its line, or a seam edge's.
    pub line: NameRef,
    /// The line's sense at the vertex.
    pub sense: Sense,
}

/// An N2 fragment discriminator against recipe-covariant references.
/// NO values, NO bare indices: each cites names.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Qualifier {
    /// The divider walls a boolean's or a union's face piece borders,
    /// each cited by its parent's name, sorted and deduplicated (N2,
    /// `names::borders`): the faces across its edges where it meets an
    /// obstacle — a connected part of the parent face's region no piece
    /// holds — that borders two or more pieces. A pure function of the
    /// result's topology and the boolean's record of what it discarded;
    /// the pieces the wall set does not tell apart are N2's tie.
    Borders(Vec<StableName>),
    /// A Split's same-side face piece or vertex copy, by what it keeps
    /// of its parent: for a face piece, the parent face's boundary edges
    /// it holds a stretch of; for a vertex copy, the operand vertex's
    /// own edges it is an end of a piece of. Both read by descent alone.
    /// Each cited by its name without piece qualifiers, sorted and
    /// deduplicated (N2). Equal sets are N2's tie.
    Keeps(Vec<StableName>),
    /// The names of an edge piece's two end vertices as the node
    /// publishes them, sorted, a repeat kept (N2): the qualifier of
    /// every piece of a parent edge its parent's name does not settle.
    /// Pieces with equal pairs are N2's tie.
    Ends(Vec<StableName>),
}

/// Which support of a rim blend an entity lies on (M6-5). A pair of
/// structural ROLES, not a geometric classification: the surgery knows
/// which support is which from the chain it resolved, and a rim
/// between two supports of the SAME kind — two cones meeting at a
/// latitude circle — has no kind that tells them apart.
///
/// [`RimSupport::Host`] is the PLANAR support wherever the rim has
/// one, so a caller selecting the flat side of a plane–sphere rim
/// selects the host; a rim whose supports both curve takes the
/// resolved link's own first side.
///
/// **The planarity boundary is where this vocabulary is NOT
/// covariant, and it is load-bearing enough to state here.** Because
/// the host is defined by planarity, an edit that carries a support
/// ACROSS planarity re-decides which arc each role addresses, while
/// the rim's own name and the selection naming it stay word for word
/// the same. Every edit that does not cross that boundary leaves both
/// roles fixed. The instability is INHERITED, not introduced — the
/// retired kind vocabulary moved on exactly the same edits — but it is
/// worse in one respect and the record should say so: a renamed KIND
/// makes a stored selection stop resolving, loudly, where a swapped
/// ROLE silently retargets it to the other arc of the same rim.
/// Pinned by `blend5_r1_probes` and `blend5_r2_probes`.
///
/// # The kernel twin, and why this is not it
///
/// `sweep::blend::naming::RimSide` is the same two roles, recorded by
/// the surgery as it carves; `names::emit_blend` maps one onto the
/// other by an identity match. The duplication is deliberate and the
/// emitter's match is the SEAM.
///
/// This side is what a file remembers: persisted, so its spelling is
/// file data and cannot move without every saved document moving with
/// it. The kernel side is a birth record of arena keys with no serde,
/// free to be re-spelled with the surgery. Collapsing them would
/// either drag serde down into the kernel — which G1 layering forbids
/// the other way round too, since the kernel must not depend on
/// `editor-core` — or let a surgery refactor silently re-spell every
/// saved document. With the seam, a rename on the kernel side that
/// the emitter still maps touches no file. The fuller statement lives
/// at `RimSide`'s own declaration.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
// INERT as it stands, and kept deliberately: an externally-tagged enum
// of unit-only variants already rejects an unknown variant name
// unconditionally, so this attribute guards only a FUTURE variant that
// carries fields. Its siblings above carry it for the same reason;
// issue #1308 owns the workspace-wide disposition.
pub enum RimSupport {
    /// The HOST support: the planar one wherever the rim has one (on a
    /// ladder rim, the face carrying the rim as a ring), otherwise the
    /// resolved link's own first side.
    Host,
    /// The MATE support: the other side of the same rim (on a ladder
    /// rim, the cap the rim bounds).
    Mate,
}

/// **The accumulation's side of a union fold step** ([`RoleSeg::From`]):
/// a read no document mints, since mint ordinals count from one. The
/// union descends through it to the member read at its foot, and no
/// table it publishes holds it.
pub(crate) const FOLD_A: VarId = VarId::new(0, 0);

/// **The joining member's side of a union fold step**, as [`FOLD_A`].
pub(crate) const FOLD_B: VarId = VarId::new(0, 1);

/// **The body a cut of several tools continues, in its fold**: the read
/// its names are keyed by there, as [`FOLD_A`]. It is a seat and no read,
/// since the cut's tools can be read through the variable its body is.
/// What the cut publishes holds none
/// (`names::emit_union::pass_on_kept`).
pub(crate) const FOLD_KEPT: VarId = VarId::new(0, 2);

/// Whether `read` is one of a union fold step's two sides
/// ([`FOLD_A`], [`FOLD_B`]) rather than a read a document holds.
pub(crate) fn is_fold_side(read: VarId) -> bool {
    read == FOLD_A || read == FOLD_B
}

/// The crease past a [`RoleSeg::Turn`]: before it, the edge is the
/// other.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum EdgeTurnTo {
    /// Its two faces meet at a convex corner past it.
    Convex,
    /// At a concave one.
    Concave,
}

/// One op-typed role segment (N1; closed enum, spec D2). Grouped by
/// op; each group versions with its op's contract.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub enum RoleSeg {
    // ---- Shared ----
    /// The single output body of a body-producing op (extrude,
    /// revolve, boolean). Q-h: a body's name is the node + the role
    /// that minted it.
    OutputBody,

    // ---- Extrude ----
    /// A cap face: the cap end, and the region of the profile it is.
    Cap(CapEnd, RegionRef),
    /// A side-wall face swept from a run of profile pieces on one
    /// carrier (N1, "Swept walls over a run").
    Lateral(PieceRun),
    /// A cap–wall rim edge: the cap end, and the run of profile pieces
    /// its wall sweeps (N1, "Swept walls over a run").
    RimEdge(CapEnd, PieceRun),
    /// A strut (join) edge swept from a profile vertex.
    LateralEdge(ProfileVertexRef),
    /// A cap vertex over a profile vertex.
    CapVertex(CapEnd, ProfileVertexRef),

    // ---- Loft ----
    /// A loft wall: each section it spans, by its id, with what the
    /// section gives the wall ([`LoftRim`]), in section order — every
    /// section, or a degree-1 slab's two. A loft's caps, rims and cap
    /// vertices are the extrude's roles, each spelled with its own end
    /// section's locator.
    LoftWall(Vec<(SectionId, LoftRim)>),
    /// A loft seam: the wall–wall edge through the vertices the skin
    /// paired, each with its section's id, in section order.
    LoftSeam(Vec<(SectionId, ProfileVertexRef)>),
    /// An edge of an interior section's ring, between two slabs' walls:
    /// the section's id, and the piece it lies on there.
    LoftSectionEdge(SectionId, ProfileEdgeRef),
    /// A vertex of an interior section: the section's id, and the
    /// profile vertex it lies on there.
    LoftSectionVertex(SectionId, ProfileVertexRef),
    /// **One sub-arc piece of a loft or screw sweep entity**, composed AFTER the
    /// segment that names the whole (`[LoftWall(..), SubArc(q)]` a face,
    /// `[RimEdge(..), SubArc(q)]` or `[LoftSectionEdge(..), SubArc(q)]`
    /// an edge): piece `q`, counting from zero along the segment, of a
    /// segment the loft cuts at its wall's sub-arc joints
    /// (`crates/sweep/README.md`, "Walls"). A segment of one piece
    /// carries none. A screw sweep cuts the segment that is all of its
    /// loop, and no other, in two: its faces are `[Lateral(..), SubArc(q)]`.
    SubArc(u32),
    /// **A sub-arc joint of a loft or screw sweep entity**, composed after the segment
    /// that names the whole, as [`RoleSeg::SubArc`]: the joint between
    /// pieces `q − 1` and `q`. After `LoftWall` it is the seam edge
    /// between those two walls (after `Lateral`, a screw's), after `RimEdge` the cap vertex, and
    /// after `LoftSectionEdge` the interior section's vertex.
    SubArcJoint(u32),
    /// **A part of a loft entity between two struts**, composed after the
    /// segment that names the whole by its pieces and before any
    /// [`RoleSeg::SubArc`]: a wall, a rim edge or an interior section's
    /// edge, by the strut it starts at and the one it ends at, walking the
    /// loop on (`names/README.md`, N1). Where both are at vertices of every
    /// section the entity lies on, the pieces alone name it and it carries
    /// none.
    Between(PartEnd, PartEnd),
    /// **What of a loft lies at a strut that ends part way along a side**,
    /// composed after the segment that names what the strut starts: after
    /// `LoftWall` the seam, after `RimEdge` the cap vertex, and after
    /// `LoftSectionEdge` the interior section's vertex.
    AtStrut(StrutId),
    /// **[`RoleSeg::AtStrut`] of a wrapped loft**, whose struts no list
    /// numbers: at the strut where the sections face as this piece of this
    /// one does. Where several sections have a piece that does, it is the
    /// one of the least id.
    AtFacing(SectionId, LoftFacing),
    /// **The vertex where a loft's edge ends because the way its two
    /// faces meet changes** (DESIGN `[topology.conventions]`), composed
    /// after every segment that names the whole edge: which way the edge
    /// turns there, a seam's from the first section on and a rim's or an
    /// interior section's edge's the way its loop is walked. The edge's
    /// pieces are named by their ends ([`Qualifier::Ends`]), as any
    /// edge's are.
    Turn(EdgeTurnTo),
    /// **One leg's piece of a path sweep entity**, composed after the
    /// extrude role that names the whole along the path:
    /// `[Lateral(..), Leg(k)]` the wall leg `k` sweeps, and
    /// `[LateralEdge(..), Leg(k)]` its strut. Legs count as the sweep
    /// reads the path: its legs in order, a corner between two of them
    /// a leg of its own. A wall that runs on across a joint is one face,
    /// named by the first leg it is built on.
    Leg(u32),
    /// **A path sweep joint**, composed after the same heads as
    /// [`RoleSeg::Leg`]: the joint into leg `k` from the leg before it.
    /// After `Lateral` it is the ring edge between the two legs' walls,
    /// after `LateralEdge` the ring vertex between their struts.
    LegJoint(u32),

    // ---- Revolve (M2 band/pole/seam taxonomy) ----
    /// A wall (band) face swept from a run of profile pieces on one
    /// carrier (N1, "Swept walls over a run").
    Band(PieceRun),
    /// A latitude (rim) edge at a profile vertex (partial: wedge
    /// arcs; full: full-period rims).
    BandRim(ProfileVertexRef),
    /// A meridian edge (per meridian, per wall run).
    Meridian(MeridianEnd, PieceRun),
    /// A meridian vertex: the copy of a profile vertex on a wedge
    /// cap plane (partial) or the surviving meridian vertex (full).
    MeridianVertex(MeridianEnd, ProfileVertexRef),
    /// A wedge cap face (partial revolve; `Start`/`End` only), and the
    /// region of the profile it is.
    RevolveCap(MeridianEnd, RegionRef),
    /// An on-axis (pole) vertex at a profile vertex on the axis.
    Pole(ProfileVertexRef),
    /// The shared axis edge of a run of on-axis profile pieces
    /// (partial).
    AxisEdge(PieceRun),

    // ---- Carried in from an input ----
    /// **An entity an operation carries in from an input** (DM4; N1):
    /// `read` is the variable the input slot holds and `of` the
    /// entity's name in that variable's table. One segment serves every
    /// operation that gathers bodies: a union's, an intersect's and a
    /// `⊔`'s members, and each of a cut's tools. The body that a cut, a
    /// blend or a shell continues is not carried in: its names pass on as
    /// they are ([`VerbatimEdge::Continued`]).
    ///
    /// The key is the read, never the inner name's minting node: a
    /// placement adds no name segment, so two members that are
    /// placements of one body carry identical tables and only the read
    /// tells them apart. Nor is it the operation the read reaches: two
    /// outputs of one operation are two variables, so a union of a
    /// split's two halves names them apart. No position is recorded,
    /// so removing a member leaves every other member's names as they
    /// were. A read spelled twice is one key, and its two members glue
    /// to each other (REFERENCES DM5).
    ///
    /// Inside a union's fold the two operands of a step are keyed by
    /// [`FOLD_A`] and [`FOLD_B`], which no document mints; the union
    /// descends through them to the member read at their foot, and no
    /// table it publishes holds either.
    From {
        /// The variable the input slot holds.
        read: VarId,
        /// The entity's name in that variable's table.
        of: NameRef,
    },
    /// A zip-minted seam entity: the crossing of an A-operand entity
    /// and a B-operand entity. An edge is face × face. A vertex is
    /// face × face (every incident seam line agreeing on one face pair);
    /// an edge meeting a face is a [`RoleSeg::Crossing`], and two edges
    /// meeting an [`RoleSeg::EdgeCrossing`]. Several pieces of one seam
    /// edge carry a `Fragment(Ends)` after it. A seam JUNCTION — the
    /// vertex where k ≥ 2 seam lines meet and no operand edge does — is
    /// named by the sorted run of those lines' face × face `Seam`
    /// segments, one segment per line and nothing after them.
    ///
    /// Each side is the parent of the face beside it as the minting
    /// node's own table names it (N3): an unmerged face's `From` its
    /// input's read came in through, a merged face's `Merged` set. The
    /// two sides are in name order at every node — a pair boolean, a
    /// union (`names::canonical`, at the mint, the collapse and after
    /// any rewrite), and a split, which mints one for an edge its join
    /// made over section chords and whole operand edges across a merged
    /// face, between that face's `Merged` set and the face across it —
    /// so `a` is the lesser name, and which input a side came from is in
    /// the side's own name. A seam between two faces of one input, which
    /// only a union makes (the other input filled the gap between them
    /// and was consumed), is spelled the same way. Several of one pair
    /// in a split's half carry a `Fragment(Ends)`.
    Seam {
        /// The lesser side's name.
        a: NameRef,
        /// The greater side's name.
        b: NameRef,
    },
    /// A vertex where an edge of one side of a boolean or union meets a
    /// face of the other, crossing or touching it, by the edge, the
    /// face and the edge's [`Sense`] against the closed body the face
    /// belongs to (N2). Crossings that share this name tie (N4).
    Crossing {
        /// The crossed edge.
        edge: NameRef,
        /// The crossing face.
        face: NameRef,
        /// The edge's sense at the vertex.
        sense: Sense,
    },
    /// A vertex where two or more lines meet (N2): the RUN of those
    /// lines in name order, each a [`RunLine`]. A line is an edge cut at
    /// the vertex, edges that run flush on one line counted once, as
    /// their `Merged` set; at a union, and where a cut united its tool's
    /// parts, it is also a seam through the vertex whose two faces bound
    /// none of those edges, cited as a seam edge is. Each carries its [`Sense`] against the closed bodies of
    /// the other entries' members. Vertices that share a run tie (N4).
    EdgeCrossing(Vec<RunLine>),
    /// An F7 merged face, an edge a boolean's output stage joined
    /// across several operand or member edges, or a union's edge or
    /// vertex that several members hold at once (`names/README.md`,
    /// "Flush edges at a union"): the sorted, FLAT set of constituent
    /// names retires into this name (N3; canonical order = name order). A
    /// constituent is never itself a BARE merged name, through any
    /// `From` wrapping — a merge of a merged face lists the
    /// faces, never the merge, and an edge set lists edges. The one
    /// carve-out, stated here and
    /// pointed at from every other site: a FRAGMENT of a merged face
    /// (`[Merged(set), Fragment(q)]`) is a face in its own right, a
    /// legitimate constituent, and is not nesting.
    Merged(Vec<StableName>),
    /// A fragment discriminator, composed AFTER the parent-bearing
    /// segment: `[From { read, of: f }, Fragment(q)]` reads "the
    /// q-qualified fragment of face f of `read`" (N2).
    Fragment(Qualifier),

    // ---- Split ----
    //
    // A name is scoped by the variable that holds its body (N1, the
    // scope): each half is its own output with its own table, so no
    // split role says which half — the variable a reader reads does.
    /// A split output body: the body of the half whose table holds it.
    SplitBody,
    /// The tool plane, as the parent of the faces a split's cut drew in
    /// a half (N2, a Split's section faces): one such face is the bare
    /// `SectionFace`, several are each told apart by `Fragment(Borders)`,
    /// and a merged group holding the plane cites it bare among its
    /// constituents (N3).
    SectionFace,
    /// A section-boundary edge: where the section meets an operand
    /// face (argument: the operand face's name). Each half owns its own
    /// coincident copy, in its own table.
    SectionEdge {
        /// The operand face the section boundary runs across.
        face: NameRef,
    },
    /// A fragment of an operand entity carved by the split: faces cut
    /// by the section, edges crossing the plane. Which half holds it is
    /// the kernel's own decided classification against the tool plane
    /// (N2): the fragment is in that half's table, and a plane edit
    /// that flips it moves it to the other table rather than renaming
    /// it (N5's `PredicateFlip`). Several in one half: faces append
    /// `Fragment(Keeps)`, edges `Fragment(Ends)`.
    SplitFragment {
        /// The operand entity's name.
        parent: NameRef,
    },
    /// A crossing vertex minted where the tool plane crossed an
    /// operand edge (argument: the operand edge's name; each half
    /// keeps its own coincident copy, in its own table), with the
    /// edge's [`Sense`] against that half (N2).
    CrossingVertex {
        /// The operand edge the plane crossed.
        edge: NameRef,
        /// The edge's sense against the half that holds the copy.
        sense: Sense,
    },
    /// A half's copy of an operand vertex the tool plane passed THROUGH:
    /// each half keeps a coincident copy, in its own table, the operand
    /// identity read through the null-pair copy rows. A half holding
    /// several copies (a pinch: one per piece of material at the point)
    /// appends `Fragment(Keeps)` to each (N2).
    OnToolVertex {
        /// The operand vertex the plane passed through.
        of: NameRef,
    },

    // ---- Fillet (M6-5: the composition surgery's vocabulary) ----
    //
    // Every segment carries the SOURCE entity's OWN stable name, so a
    // fillet name composes covariantly under an upstream bump exactly
    // as the boolean emitter's `From`/`Seam` do: the target's names
    // move, and these move with them, without this emitter deciding
    // anything about geometry.
    /// The blend face rounding a source edge.
    BlendFace(NameRef),
    /// The octant (sphere patch) rounding a source vertex.
    CornerFace(NameRef),
    /// A trimline: where a blend meets ONE of its two supports. Both
    /// arguments are needed — one source edge yields two trimlines,
    /// discriminated by which support they lie in.
    TrimEdge {
        /// The source edge being blended.
        edge: NameRef,
        /// The support face the trimline lies in.
        support: NameRef,
    },
    /// A blend foot: where a support's two trimlines meet, retracted
    /// from the source vertex where the band ends. One such vertex
    /// yields one foot per incident support, whether the band ends at
    /// a corner or at a cut-off.
    FootVertex {
        /// The source vertex the band ends at.
        vertex: NameRef,
        /// The support face the foot lies in.
        support: NameRef,
    },
    /// **The arc where a blend band closes at a source vertex**, keyed
    /// by the source edge whose blend it bounds.
    ///
    /// A structural role, not a geometric classification. The octant
    /// seam — three convex edges, the arc parting the band from the
    /// octant [`RoleSeg::CornerFace`] names — and the transverse
    /// cut-off — a ruled band meeting a cap, the arc parting the band
    /// from the cap — are two CONFIGURATIONS of the one role, told
    /// apart by the body and by the minting node rather than by this
    /// word, the reading [`RimSupport`] states for its own pair.
    /// `(vertex, edge)` is unique under both: a source vertex is one
    /// configuration or the other and never both.
    EndArc {
        /// The source vertex the band closes at.
        vertex: NameRef,
        /// The source edge whose blend the arc bounds.
        edge: NameRef,
    },
    /// **The mitre where two blend bands meet at a turn**: two of a
    /// source vertex's three edges blended in one call, the bands meeting
    /// along their intersection. Keyed by the vertex alone: a trivalent
    /// vertex has at most one turn, and the request fixes its two edges.
    Mitre {
        /// The source vertex the two bands turn at.
        vertex: NameRef,
    },
    /// **Where a turn's unrequested edge now ends**: the mitre's lower
    /// end, on that edge. One name whether the two bands' feet on it
    /// coincide or not; the trimlines' crossing on the shared face is the turn's
    /// [`RoleSeg::FootVertex`] on that face.
    TurnFoot {
        /// The source vertex the two bands turn at.
        vertex: NameRef,
    },
    /// The one blend face a CLOSED chain of several source edges is
    /// carved into, its torus or frustum band
    /// (argument: the chain's source edges as a sorted set — a rim is a
    /// cycle with no distinguished first edge, and an open chain's walk
    /// order depends on which link seeded it, so the SET is the
    /// covariant identity; the N3 [`RoleSeg::Merged`] precedent, same
    /// canonical order). A one-link open band is a
    /// [`RoleSeg::BlendFace`].
    BandFace(Vec<StableName>),
    /// A band trimline on one support (a rim edge yields one per
    /// side).
    BandTrim {
        /// The source rim edge this arc replaces.
        edge: NameRef,
        /// Which support the arc lies on.
        support: RimSupport,
    },
    /// A band foot: the HOST-support vertex retracted from a source
    /// rim vertex. (Named by role, not kind: a rim between two curved
    /// walls has no planar support and still mints one — pinned by
    /// `blend5_r1_probes`.)
    BandFoot(NameRef),
    /// The vertex where the band's MATE-side trimline crossed a source
    /// edge running off the rim (on a ladder rim, a cap meridian). Both
    /// arguments are needed, for the reason [`RoleSeg::BandSlit`]
    /// states: two rims at the two ends of one meridian segment each
    /// cross that segment's seam, once per band. One band can cross one
    /// line twice, at the two ends of the stretch it takes, so the
    /// crossing carries the line's sense, as every crossing of a line by
    /// a face does (N2). Crossings that share all three tie (N4).
    BandCross {
        /// The source edge the trimline crossed.
        edge: NameRef,
        /// The band whose trimline crossed it: its chain's source
        /// edges as a sorted set. On a closed rim of one support pair
        /// that is the set the band's [`RoleSeg::BandFace`] carries; on
        /// a mixed chain it is the whole chain, while a run of its links
        /// carried across a cut names its face by the run alone
        /// (`sweep::blend::BlendNaming::bands`).
        band: Vec<StableName>,
        /// The line's sense against the stretch the band takes: a
        /// trimline cuts it, so it crosses and never touches.
        sense: Sense,
    },
    /// The surviving piece of a source edge the band's trimline cut —
    /// on a ladder rim a cap meridian, on a ruled band a cap rim edge.
    BandCut(NameRef),
    /// **A mixed rim's section**: the circle arc along which the bands
    /// of a closed chain's two links on different supports meet, G1, at
    /// the source vertex the links joined at — from the host foot there
    /// to the mate foot. Keyed by that vertex alone: a junction joins two
    /// links of one chain.
    BandSection {
        /// The source junction vertex.
        vertex: NameRef,
    },
    /// A band's SLIT: the double-traversed torus meridian that keeps
    /// the annular band RING-FREE (`sweep::blend::surgery`'s donut
    /// representation). Both arguments are needed: two rims at the two
    /// ends of one meridian segment each slit that segment's seam, so
    /// one source edge yields a slit per band, discriminated by which
    /// band slit it — the [`RoleSeg::BandTrim`] shape, with the band in
    /// the support's place.
    BandSlit {
        /// The source edge whose severed piece became it.
        edge: NameRef,
        /// The band that slit it: its closed chain's source edges as a
        /// sorted set, the set that band's [`RoleSeg::BandFace`]
        /// carries. A band has exactly one slit, so this alone is
        /// unique per slit.
        band: Vec<StableName>,
    },

    // ---- Shell (the hollowing verb's vocabulary) ----
    //
    // Every segment carries the SOURCE entity's OWN stable name from
    // the target's table, so a shell name composes covariantly under
    // an upstream bump exactly as the blend segments do: the target's
    // names move, and these move with them. The outer wall is not
    // here — a survivor keeps its operand key and is named
    // as the operand names it, because it IS the same entity.
    /// **The cavity twin of a source entity**: the face, edge or
    /// vertex the inward offset minted for the named one. A designated
    /// face's own twin dies in the rim surgery and is never named; its
    /// boundary's twins survive as the rim's ring and are named here,
    /// as twins of the boundary edges — a ring is a cycle of twins, not
    /// a role of its own.
    Inner(NameRef),
    /// **The rim at the opened face's outer boundary**, named for the
    /// FIRST face designated on that chart — the face the chart's
    /// members merged onto, whose own name vanishes with the merge.
    /// `Rim(mouth)` is what a selector says for "the mouth's rim".
    ///
    /// **The rule for a rim's faces**, written here alone. A name says which
    /// outline the face stands at, read from the far side of its walls: the
    /// one whose walls end in it (`topo::RimPlace`).
    ///
    /// - The face at the outer boundary, where that is one face, is the
    ///   `Rim`, whole or cut short by a wall that rises beside it.
    /// - The face at a hole and not at the outer boundary, where the opened
    ///   face has one hole and that is one face, is the [`Self::HoleRim`],
    ///   whole or cut short.
    /// - Any other is a [`Self::RimStrip`], by its edges.
    /// - The end of a wall that rises from the opened face's edge is no part
    ///   of that face, and is a [`Self::WallEnd`] by its edges, always.
    ///
    /// So an edit that leaves no face at an outline, or several, takes the
    /// name away, and what stands at another outline never gets it. The
    /// count of an outline's faces decides whether it has a name, and never
    /// which outline's a name is.
    /// A name goes where its outline does: where walls rise from all of the
    /// outer boundary but one side, the `Rim` is the face at that side, and
    /// an edit that opens another side in its place takes it there.
    Rim(NameRef),
    /// **The rim at the opened face's one hole** ([`Self::Rim`] has the
    /// rule). On a chart that wraps between two boundaries it is the band at
    /// the second.
    HoleRim {
        /// The first designated face of the chart the hole is in.
        of: NameRef,
        /// Always zero, as there is one hole: the field is in the hash of
        /// every stored name.
        hole: u32,
    },

    // ---- Repetition ----
    /// **A family's member** (D10 `[repetition]`): the entity `of` as
    /// the member at `at` holds it.
    Member {
        /// Each index the family reaches, outermost first, at the
        /// member's value.
        at: MemberAt,
        /// The member's own name of the entity.
        of: NameRef,
    },

    // ---- Blend (appended: a variant's index feeds a name's hash) ----
    /// **A mixed corner's host foot**: where a pair band's trimline on
    /// the face the pair shares meets the arc of the link resting on that
    /// face and on the odd band, at a source vertex whose three edges mix
    /// convexity and are all blended. Both keys are needed: the corner
    /// has two such feet, both on the one shared face, so the vertex
    /// alone names two entities and a [`RoleSeg::FootVertex`]'s face does
    /// not tell them apart; the pair edge whose band ends there does.
    HostFoot {
        /// The source mixed corner vertex.
        vertex: NameRef,
        /// The source pair edge whose band ends at the foot.
        edge: NameRef,
    },

    // ---- Any op (appended: a variant's index feeds a name's hash) ----
    /// **A closed edge's conventional vertex** (`topo::is_conventional_vertex`),
    /// named for that edge alone: the vertex has no identity of its own
    /// (`names/README.md`, "A conventional vertex"), so its name cites
    /// no member, position or fold step, and it resolves to the edge.
    ConventionalVertex(NameRef),
    /// **An entity of the part that this instance copies**, by its name in
    /// the part, in the part's ids ([`crate::names::PlacedPart`]). The mark
    /// says which copy, and nothing of where the copy went since.
    OfPart(NameRef),

    // ---- Shell (appended: a variant's index feeds a name's hash) ----
    /// **Any other face of the rim** ([`Self::Rim`] has the rule), named for
    /// the edges that bound it, a sorted set: an edge of the opened face by
    /// its own name, and an edge of the hollow by its [`Self::Inner`].
    RimStrip(Vec<StableName>),
    /// **A vertex where the opened face's outline crosses the hollow's.**
    RimCrossing {
        /// The opened face's edge there.
        edge: NameRef,
        /// The source edge whose cavity twin crosses it. Where the inset made
        /// one twin of several edges, their [`Self::Merged`] set, and where it
        /// parted an edge's twin, that edge, whichever piece crosses.
        hollow: NameRef,
        /// Whether the opened face's outline, walked with the face on its
        /// left, runs into the hollow's there: an arc can cross a line
        /// twice.
        enters: bool,
    },
    /// **The end of a wall that rises from the opened face's edge**, which
    /// looks into the hollow: named as a [`Self::RimStrip`] is, for the
    /// edges that bound it, whether the wall stands all the way round, a
    /// pocket's, or along a part of the edge. On a void, whose hollow is round it,
    /// the two change places: the rim is what the hollow covers past the
    /// opened face, and this is what is left of the face itself.
    WallEnd(Vec<StableName>),
}

/// **Where a member stands in its family** ([`RoleSeg::Member`]), or
/// which member of each block enclosing a profile step drew a piece
/// ([`ProfileEdgeRef::Piece`]): each index reached, outermost first, by
/// its variable, at the member's value. Empty outside any family or
/// block.
pub type MemberAt = Vec<(VarId, u32)>;

/// **The band face swept from the profile piece `piece`** on the
/// revolve at `node` (in a full revolve's wire case, a curved wall's
/// `[0, π)` half) — [`RoleSeg::Band`] over the one-piece run.
///
/// This and its four siblings are the MINTING direction of the
/// vocabulary [`SegPat::tag`](crate::SegPat::tag) matches in. A
/// selection that is ANSWERED — [`select`](fn@crate::select),
/// [`all_faces`](fn@super::all_faces) — needs an evaluation to answer
/// from; a selection that is AUTHORED, a shell's open list or a
/// fillet's frozen selection, is written before any evaluation of the
/// minting node exists, so its names are spelled. Each builder fixes
/// the [`EntityKind`] its role always denotes, which is the field a
/// hand-spelled name gets wrong silently until emission refuses it.
#[must_use]
pub fn band(node: RecipeNodeId, piece: ProfileEdgeRef) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node,
        path: vec![RoleSeg::Band(piece.into())],
    }
}

/// **The latitude rim at the profile vertex `vertex`** —
/// [`RoleSeg::BandRim`], the edge between the bands of the piece
/// ending there and the piece starting there. An [`EntityKind::Edge`].
#[must_use]
pub fn band_rim(node: RecipeNodeId, vertex: ProfileVertexRef) -> StableName {
    StableName {
        kind: EntityKind::Edge,
        node,
        path: vec![RoleSeg::BandRim(vertex)],
    }
}

/// **The meridian vertex at `end`** — [`RoleSeg::MeridianVertex`]:
/// the copy of the profile vertex `vertex` on a wedge cap plane
/// ([`MeridianEnd::Start`], [`MeridianEnd::End`]) on a partial
/// revolve, or the surviving meridian vertex ([`MeridianEnd::Seam`])
/// on a full one. An [`EntityKind::Vertex`].
#[must_use]
pub fn meridian_vertex(
    end: MeridianEnd,
    node: RecipeNodeId,
    vertex: ProfileVertexRef,
) -> StableName {
    StableName {
        kind: EntityKind::Vertex,
        node,
        path: vec![RoleSeg::MeridianVertex(end, vertex)],
    }
}

/// **The name that the entity `inner` of a gathered body takes at
/// `node`**: [`RoleSeg::From`] the read `read` that the body came through,
/// as a union's member or a cut's tool. The kind is `inner`'s, since it is
/// the same entity.
#[must_use]
pub fn carried(node: RecipeNodeId, read: VarId, inner: StableName) -> StableName {
    StableName {
        kind: inner.kind,
        node,
        path: vec![RoleSeg::From {
            read,
            of: NameRef::new(inner),
        }],
    }
}

/// **The read a segment carries, if any** — the third question about a
/// segment's payload, beside "which names does it embed" and "which
/// side does it name".
///
/// One variant answers: [`RoleSeg::From`]'s read. It matters because
/// such an id is a LOCAL reference like the minting node — it must be
/// re-mapped when a subgraph is copied into another document, fed to
/// the naming key, and held to the document's variables when a file is
/// read — and a walk that only visits embedded NAMES cannot see it.
///
/// The match is EXHAUSTIVE on purpose (the `walk_names` rule): a
/// future variant carrying an id must be classified here or the
/// compile breaks, rather than defaulting to "carries none" and
/// crossing a re-map with an id from another document's space.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn read_edge(seg: &RoleSeg) -> Option<VarId> {
    match seg {
        RoleSeg::From { read, .. } => Some(*read),
        name_free_seg!() | locator_seg!() => None,
        RoleSeg::Seam { .. }
        | RoleSeg::Crossing { .. }
        | RoleSeg::EdgeCrossing(_)
        | RoleSeg::Merged(_)
        | RoleSeg::Fragment(_)
        | RoleSeg::SectionEdge { .. }
        | RoleSeg::SplitFragment { .. }
        | RoleSeg::CrossingVertex { .. }
        | RoleSeg::OnToolVertex { .. }
        | RoleSeg::BlendFace(_)
        | RoleSeg::CornerFace(_)
        | RoleSeg::TrimEdge { .. }
        | RoleSeg::FootVertex { .. }
        | RoleSeg::EndArc { .. }
        | RoleSeg::HostFoot { .. }
        | RoleSeg::Mitre { .. }
        | RoleSeg::TurnFoot { .. }
        | RoleSeg::BandSection { .. }
        | RoleSeg::BandFace(_)
        | RoleSeg::BandTrim { .. }
        | RoleSeg::BandFoot(_)
        | RoleSeg::BandCross { .. }
        | RoleSeg::BandCut(_)
        | RoleSeg::BandSlit { .. }
        | RoleSeg::Inner(_)
        | RoleSeg::Rim(_)
        | RoleSeg::HoleRim { .. }
        | RoleSeg::Member { .. }
        | RoleSeg::ConventionalVertex(_)
        | RoleSeg::RimStrip(_)
        | RoleSeg::RimCrossing { .. }
        | RoleSeg::WallEnd(_)
        | RoleSeg::OfPart(_) => None,
    }
}

/// **One name-carrying edge of the recipe** (N1): a node that adds no
/// segment to the names it carries, so every name it publishes from
/// below keeps its original minter. Which edge it is decides which of
/// the input's names come through.
#[derive(Debug)]
pub enum VerbatimEdge<'a> {
    /// The entities of the split target the split leaves intact: a
    /// [`Node::Split`](crate::node::Node::Split). Which ones those are
    /// is the geometry's answer, not the recipe's: a walk that holds a
    /// name the split carries follows it to `target`, and one that asks
    /// which names come through does not follow it.
    Intact {
        /// The split target's read.
        target: crate::VarId,
    },
    /// Every entity of the body reflected: a
    /// [`Node::Mirror`](crate::node::Node::Mirror). Its names are the
    /// source's, but its material is the source's image across `plane`,
    /// so a walk that reads a pose follows this edge only as a map: one
    /// that fixes the plane, and so every entity on it.
    Reflected {
        /// The source's read.
        body: crate::VarId,
        /// The mirror plane.
        plane: &'a crate::pose::RoleRead<crate::VarId>,
    },
    /// Every face, edge and vertex of the body drafted: a
    /// [`Node::Draft`](crate::node::Node::Draft), which moves its walls
    /// and the cells at them and makes none (`docs/DRAFT-DESIGN.md`,
    /// DR5). A face it did not select holds its surface; every other
    /// cell a walk reads is this node's own. The drafted body's own row
    /// is minted at the draft.
    Drafted {
        /// The body drafted: what the walls are selected in, `None` where
        /// the selection is no more.
        body: Option<crate::VarId>,
        /// The selection of the walls.
        walls: crate::VarId,
    },
    /// Every entity that the operation keeps of the one body it changes
    /// in place: a cut's, a fillet's, a chamfer's and a shell's. What it
    /// makes, merges or divides is named at it, so which names come
    /// through is the geometry's answer, as an [`Self::Intact`]'s is. The
    /// result is a new body: a walk that asks whose body this is stops
    /// here, and one that holds a name follows it to `body`.
    Continued {
        /// The body continued, `None` where the selection that says it is
        /// no more.
        body: Option<crate::VarId>,
    },
    /// Every entity of the source, copied (D10 `[placement.placement]`):
    /// a [`Node::Place`](crate::node::Node::Place)'s copy of its
    /// `source`. The copy's own body row is minted at the copying node. An
    /// instance's copy is none: it marks every name itself.
    Copied {
        /// The source's read.
        source: crate::VarId,
    },
}

impl VerbatimEdge<'_> {
    /// **The body read whose names the edge carries**: the split's
    /// target, the mirror's body, the body a draft's walls are selected
    /// in, the body an operation continues, the copy's source. `None` for a
    /// draft whose walls are no selection the document holds.
    #[must_use]
    pub fn carried_read(&self) -> Option<crate::VarId> {
        match *self {
            Self::Intact { target } => Some(target),
            Self::Reflected { body, .. } => Some(body),
            Self::Drafted { body, .. } | Self::Continued { body } => body,
            Self::Copied { source } => Some(source),
        }
    }
}

/// **The name-carrying edge `node` of `doc` is, if any**: a placement's copy,
/// a split's intact entities, a mirror's image, a drafted body's cells,
/// what a cut, a blend or a shell keeps of its body
/// (N1's pass-through ops). Every other node
/// is classified as re-minting what it carries.
///
/// The walks that read the set here: the mate member walk
/// (`mate::member::walk`) and the coincidence door's walk to a cell's
/// construction (`coincide::construction`), which differ only in where
/// each stops, and the takeover door's walk to every node that carries
/// a re-pointed copy's names (`take_over::chains`). The compiler holds
/// them together: this match is exhaustive, so a new node kind does not
/// compile until it is classified here. The first two match
/// [`VerbatimEdge`] without a wildcard, so a new kind of edge does not
/// compile until each decides what to do with it; `chains` follows
/// every edge alike, through [`VerbatimEdge::carried_read`], whose own
/// match is the one a new kind of edge has to pass.
///
/// What the compiler cannot hold — that this classification agrees
/// with what the evaluator actually passes through (`eval::wire`'s
/// `wire_split`) — is held at runtime by
/// `tests/names_verbatim_edge_evaluator.rs`, per edge over an evaluated
/// corpus: an `Intact`, a `Drafted` or a `Continued` node publishes both kinds, and a `None` node
/// heads every row itself. Every node kind the corpus can evaluate is sampled
/// with rows, except the kinds that publish none at all, which that
/// suite names and holds at zero.
#[must_use]
pub fn verbatim_edge<'n, P>(
    doc: &crate::doc::Doc<P>,
    node: &'n crate::node::Node<P>,
) -> Option<VerbatimEdge<'n>> {
    use crate::node::Node;
    match node {
        Node::Split { target, .. } => Some(VerbatimEdge::Intact {
            target: target.read,
        }),
        Node::Mirror { body, plane } => Some(VerbatimEdge::Reflected {
            body: body.read,
            plane,
        }),
        Node::Draft { walls, .. } => Some(VerbatimEdge::Drafted {
            body: doc
                .selection(*walls)
                .map(|select| doc.selected_body(select).read),
            walls: *walls,
        }),
        Node::Fillet { selection, .. } | Node::Chamfer { selection, .. } => {
            Some(continued(doc, *selection))
        }
        Node::Shell { open, .. } => Some(match open {
            crate::ShellOpen::Closed { target } => VerbatimEdge::Continued {
                body: Some(target.read),
            },
            crate::ShellOpen::Faces(opening) => continued(doc, opening.faces),
        }),
        Node::Subtract { from, .. } => Some(VerbatimEdge::Continued {
            body: Some(from.read),
        }),
        Node::Place { source, .. } => Some(VerbatimEdge::Copied {
            source: source.read,
        }),
        // It marks every name of its copy with its own id.
        Node::InstantiatePart { .. } => None,
        // A datum's frame has no cells to name.
        Node::Datum { .. } => None,
        Node::Profile(_)
        | Node::Path(_)
        | Node::Extrude { .. }
        | Node::Revolve { .. }
        | Node::Tube { .. }
        | Node::HollowTube { .. }
        | Node::Loft { .. }
        | Node::Sweep { .. }
        | Node::Union { .. }
        | Node::Intersect { .. }
        | Node::Assemble { .. }
        | Node::World
        | Node::Space
        | Node::Measure { .. }
        | Node::Assertion(_) => None,
    }
}

/// The edge of an operation that continues the body `selection` selects
/// in.
fn continued<P>(doc: &crate::doc::Doc<P>, selection: crate::VarId) -> VerbatimEdge<'static> {
    VerbatimEdge::Continued {
        body: doc
            .selection(selection)
            .map(|select| doc.selected_body(select).read),
    }
}

/// The [`RoleSeg`] variants that embed no [`StableName`], as a
/// PATTERN rather than a predicate.
///
/// Several matches classify segments by this partition and each does
/// something different with the other half — the name walk visits,
/// the selector collects, the member-edge read answers `None`, and
/// the attribution walk ([`fn@super::attribute`]) stops. Only the
/// negative answer is common, so only the negative answer is shared,
/// and it is shared as an or-pattern so that none of them loses its
/// exhaustiveness: a variant added to [`RoleSeg`] and not added here
/// breaks every one of those builds, exactly as spelling the list out
/// at each site did. What changes is that classifying it name-free is
/// ONE decision at one site instead of one per match that can be made
/// differently. (No count of those matches is carried here: a count
/// in prose has gone stale before, and `rg 'name_free_seg!'` is the
/// census.)
///
/// It is the union of two lists that are each ONE decision of their
/// own: [`inert_seg`], the variants that carry neither a name nor a
/// profile locator, and [`strut_seg`], the one that carries a strut's id.
/// The variants that carry a profile locator are a third list
/// ([`locator_seg`]) and are not name-free: a side of a face's own loop
/// is said by the name of the edge that it is
/// ([`ProfileEdgeRef::Edge`]), so a walk of a name's names reads the
/// locators too ([`RoleSeg::each_locator`]).
///
/// A `fn` returning `bool` would not do: a caller may forget to call
/// a predicate, and the property this list carries is the one the
/// compiler holds.
macro_rules! name_free_seg {
    () => {
        $crate::names::inert_seg!() | $crate::names::strut_seg!()
    };
}

/// The [`RoleSeg`] variants that carry NEITHER a [`StableName`] nor a
/// profile locator: the sweep, split and section primitives a rewrite
/// of either kind crosses verbatim. One half of [`name_free_seg`].
macro_rules! inert_seg {
    () => {
        $crate::names::RoleSeg::OutputBody
            | $crate::names::RoleSeg::SplitBody
            | $crate::names::RoleSeg::SectionFace
            | $crate::names::RoleSeg::SubArc(_)
            | $crate::names::RoleSeg::SubArcJoint(_)
            | $crate::names::RoleSeg::Turn(_)
            | $crate::names::RoleSeg::Leg(_)
            | $crate::names::RoleSeg::LegJoint(_)
    };
}

/// The [`RoleSeg`] variants that carry a [`ProfileEdgeRef`] or a
/// [`ProfileVertexRef`] or a [`RegionRef`] DIRECTLY — the ones the emitters of the swept
/// verbs mint (an extrude, a revolve, a loft, a sweep along a path or a
/// screw; which of them is the minting node's to say), the ones
/// `eval::anchor` re-anchors and the ones the whole-program edit's segment
/// map moves. A locator may hold a name ([`ProfileEdgeRef::Edge`],
/// [`ProfileVertexRef::Between`]), and no other part of such a segment
/// does. A variant that
/// begins to carry a locator has to be added here or every rewrite
/// walk stops compiling, which is the point.
macro_rules! locator_seg {
    () => {
        $crate::names::RoleSeg::Cap(..)
            | $crate::names::RoleSeg::RevolveCap(..)
            | $crate::names::RoleSeg::Lateral(_)
            | $crate::names::RoleSeg::RimEdge(..)
            | $crate::names::RoleSeg::LateralEdge(_)
            | $crate::names::RoleSeg::CapVertex(..)
            | $crate::names::RoleSeg::LoftWall(_)
            | $crate::names::RoleSeg::LoftSeam(_)
            | $crate::names::RoleSeg::LoftSectionEdge(..)
            | $crate::names::RoleSeg::LoftSectionVertex(..)
            | $crate::names::RoleSeg::Between(..)
            | $crate::names::RoleSeg::AtFacing(..)
            | $crate::names::RoleSeg::Band(_)
            | $crate::names::RoleSeg::BandRim(_)
            | $crate::names::RoleSeg::Meridian(..)
            | $crate::names::RoleSeg::MeridianVertex(..)
            | $crate::names::RoleSeg::Pole(_)
            | $crate::names::RoleSeg::AxisEdge(_)
    };
}

/// The [`RoleSeg`] variants that carry the id of a loft's strut and
/// nothing else, the last part of [`name_free_seg`]: a rewrite between
/// documents maps it ([`SegRewrite::strut`]).
macro_rules! strut_seg {
    () => {
        $crate::names::RoleSeg::AtStrut(_)
    };
}

impl StableName {
    /// **Whether a name pattern may leave segment `at` out** (`names/README.md`,
    /// N1). The one place that says so:
    ///
    /// - one that says which piece a name is ([`RoleSeg::is_piece`]);
    /// - the ends of a seam, or of a set of flush edges. Such an edge states
    ///   them wherever another shares its line, divided or not (N2), so what a
    ///   pattern of the seam finds does not turn on what lies beside it;
    /// - the ends of an edge that only the kernel divided, where it turns
    ///   ([`RoleSeg::Turn`]).
    ///
    /// The head is never left out, since it says what the pieces are pieces of.
    pub(crate) fn leaves_out(&self, at: usize) -> bool {
        let (before, seg) = (&self.path[..at], &self.path[at]);
        match (before.last(), seg) {
            (None, _) => false,
            (
                Some(RoleSeg::Seam { .. } | RoleSeg::Merged(_)),
                RoleSeg::Fragment(Qualifier::Ends(_)),
            ) => true,
            (Some(_), RoleSeg::Fragment(Qualifier::Ends(ends))) => {
                self.only_turns_divide(before, ends)
            }
            (Some(_), seg) => seg.is_piece(),
        }
    }

    /// Whether the piece between `ends` of this name's edge, `edge` being its
    /// path whole, ends where the edge turns and at no cut: one end or both is
    /// a turn of the edge, and the operation that made the edge made them both.
    /// A cut is a later operation's, and so are the ends that it makes.
    fn only_turns_divide(&self, edge: &[RoleSeg], ends: &[StableName]) -> bool {
        let turn = |end: &StableName| {
            let last = end.path.split_last();
            last.is_some_and(|(seg, of)| matches!(seg, RoleSeg::Turn(_)) && of == edge)
        };
        ends.iter().all(|end| end.node == self.node) && ends.iter().any(turn)
    }
}

impl RoleSeg {
    /// **Whether this segment says which PIECE a name is**: a part of the
    /// same thing that the segments before it name, of its kind and in its
    /// role (`names/README.md`, N1). A name pattern may leave it out
    /// ([`NamePat`](super::NamePat)'s `path`).
    ///
    /// - A joint, a strut's end and a turn are where a part ends, and no
    ///   part. `names::words`' `cuts` asks the wider question, whether a
    ///   segment is *said* of the whole before it, and so takes them in.
    /// - Every wall and strut of a path sweep says its [`RoleSeg::Leg`], so
    ///   there is no whole beside it, and a pattern that leaves the leg out
    ///   finds none of them rather than some.
    /// - [`RoleSeg::Fragment`] is relied on to tell a divided thing from a
    ///   whole one, and the segment alone does not say what divided it
    ///   ([`StableName::leaves_out`] reads that off the name).
    ///
    /// Exhaustive, so that a new variant answers here.
    pub(crate) fn is_piece(&self) -> bool {
        match self {
            Self::SubArc(_) | Self::Between(..) => true,
            Self::OutputBody
            | Self::Cap(..)
            | Self::Lateral(..)
            | Self::RimEdge(..)
            | Self::LateralEdge(..)
            | Self::CapVertex(..)
            | Self::LoftWall(..)
            | Self::LoftSeam(..)
            | Self::LoftSectionEdge(..)
            | Self::LoftSectionVertex(..)
            | Self::SubArcJoint(..)
            | Self::AtStrut(..)
            | Self::AtFacing(..)
            | Self::Turn(..)
            | Self::Leg(..)
            | Self::LegJoint(..)
            | Self::Band(..)
            | Self::BandRim(..)
            | Self::Meridian(..)
            | Self::MeridianVertex(..)
            | Self::RevolveCap(..)
            | Self::Pole(..)
            | Self::AxisEdge(..)
            | Self::From { .. }
            | Self::Seam { .. }
            | Self::Crossing { .. }
            | Self::EdgeCrossing(..)
            | Self::Merged(..)
            | Self::Fragment(..)
            | Self::SplitBody
            | Self::SectionFace
            | Self::SectionEdge { .. }
            | Self::SplitFragment { .. }
            | Self::CrossingVertex { .. }
            | Self::OnToolVertex { .. }
            | Self::BlendFace(..)
            | Self::CornerFace(..)
            | Self::TrimEdge { .. }
            | Self::FootVertex { .. }
            | Self::EndArc { .. }
            | Self::Mitre { .. }
            | Self::TurnFoot { .. }
            | Self::BandFace(..)
            | Self::BandTrim { .. }
            | Self::BandFoot(..)
            | Self::BandCross { .. }
            | Self::BandCut(..)
            | Self::BandSection { .. }
            | Self::BandSlit { .. }
            | Self::Inner(..)
            | Self::Rim(..)
            | Self::HoleRim { .. }
            | Self::RimStrip(..)
            | Self::RimCrossing { .. }
            | Self::WallEnd(_)
            | Self::Member { .. }
            | Self::HostFoot { .. }
            | Self::ConventionalVertex(..)
            | Self::OfPart(..) => false,
        }
    }
}

pub(crate) use inert_seg;
pub(crate) use locator_seg;
pub(crate) use name_free_seg;
pub(crate) use strut_seg;

/// **What a rewrite of a role path does to each thing a segment
/// carries** — the holes in the one walk [`RoleSeg::rewrite`]
/// makes over [`RoleSeg`]'s shape.
///
/// Every walk of a name's path is an implementor of this trait (the
/// implementors list is the census, and is not restated here: a
/// re-mapping of ids across a refactoring, a citing of whole member
/// edges, a collection of the steps a name spells and a recarrying of
/// carries are examples). What differs between them is only what each
/// does with a locator, a carried name, a carry with its read and a
/// member edge; what they share — which variant carries which, and putting
/// the rewritten path back in canonical form
/// ([`StableName::rewrite_path`], through `names::canonical`) — is the
/// walk, written once. This trait is the part that differs.
///
/// Every method defaults to the identity, because "not this rewrite's
/// concern" IS the identity: the union's citing moves member edges and
/// nothing else, the step collection reads locators and moves nothing.
/// A rewrite that descends into a carried name says so from its own
/// [`SegRewrite::carried`] ([`Carry::Descend`]); the walk then rewrites
/// that name's path through the same rewriter and hands the result to
/// [`SegRewrite::descended`]. A rewriter that must not descend (the
/// union's: a member's own name is final in the member) simply does
/// not say so. The walk keeps the names it is descending on its own
/// stack ([`StableName::rewrite_path`]), since a name nests as deep as
/// its derivation.
pub(crate) trait SegRewrite {
    /// What stops the rewrite; [`core::convert::Infallible`] where
    /// nothing can.
    type Error;

    /// A profile edge locator the segment carries directly, the name it
    /// holds already passed through [`SegRewrite::carried`]. The walk
    /// moves a piece's member through [`SegRewrite::index`] after this
    /// answers, so an implementor leaves the member as it is.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn edge(&mut self, e: ProfileEdgeRef) -> Result<ProfileEdgeRef, Self::Error> {
        Ok(e)
    }

    /// A profile vertex locator the segment carries directly; its
    /// member is moved after this answers, as [`SegRewrite::edge`]'s is.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn vertex(&mut self, v: ProfileVertexRef) -> Result<ProfileVertexRef, Self::Error> {
        Ok(v)
    }

    /// A region locator the segment carries directly; its member is
    /// moved after this answers, as [`SegRewrite::edge`]'s is.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn region(&mut self, r: RegionRef) -> Result<RegionRef, Self::Error> {
        Ok(r)
    }

    /// A segment that carries a profile locator ([`locator_seg`]),
    /// whole, before its locators are passed through
    /// [`SegRewrite::edge`], [`SegRewrite::vertex`] and
    /// [`SegRewrite::region`].
    fn located(&mut self, seg: &RoleSeg) {
        let _ = seg;
    }

    /// A loft section's id the segment carries directly. Required, with
    /// no identity default: a rewriter that moves a name between
    /// documents maps its section ids or refuses, and one that keeps a
    /// name in its document says so by returning `s`, so no rewriter
    /// passes an id through unmapped by omission.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn section(&mut self, s: SectionId) -> Result<SectionId, Self::Error>;

    /// The id of a loft's strut the segment carries directly. Required, as
    /// [`SegRewrite::section`] is.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn strut(&mut self, s: StrutId) -> Result<StrutId, Self::Error>;

    /// What becomes of a name the segment carries ([`Carry`]), asked with
    /// where it is carried ([`Level`]): the node that spelled the name
    /// holding the segment and, for a [`RoleSeg::From`]'s, the read, as
    /// the segment spells it (before [`SegRewrite::read`] moves it).
    ///
    /// Which [`Carry`] it is may depend on all of that, and is asked at
    /// each place the name is carried. What a name descended into becomes
    /// does not, and is kept for wherever it is carried again: its own
    /// walk starts at its own node, and [`SegRewrite::descended`] is not
    /// told where it is carried.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn carried(&mut self, level: Level<'_>) -> Result<Carry, Self::Error> {
        let _ = level;
        Ok(Carry::Keep)
    }

    /// **What an instance marked** ([`RoleSeg::OfPart`]), at `instance`: a
    /// name of its part, in the part's ids. It is kept, since no id of it
    /// is this document's, whatever the ids say: a part and its host can
    /// have minted one. A rewriter that takes a part's names over says so.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn marked(&mut self, instance: RecipeNodeId, of: &StableName) -> Result<Carry, Self::Error> {
        let _ = (instance, of);
        Ok(Carry::Keep)
    }

    /// A carried name this rewriter descends into, once its path has
    /// been rewritten through it (`walked`): `None` leaves `n` as it
    /// is, `Some` replaces it.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn descended(
        &mut self,
        n: &StableName,
        walked: StableName,
    ) -> Result<Option<StableName>, Self::Error> {
        let _ = n;
        Ok(Some(walked))
    }

    /// The read of a [`RoleSeg::From`] — a bare variable id, which is
    /// not a name and which a rewrite of the document's id space has to
    /// move too. `at` is the node that spelled the name holding the
    /// segment, whose read it is.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn read(&mut self, at: RecipeNodeId, r: VarId) -> Result<VarId, Self::Error> {
        let _ = at;
        Ok(r)
    }

    /// An index of a [`RoleSeg::Member`] — a bare variable id the
    /// member's values are of, which a rewrite of the document's id
    /// space has to move too; its value is the recipe's, and crosses.
    ///
    /// # Errors
    ///
    /// The rewriter's own.
    fn index(&mut self, index: VarId) -> Result<VarId, Self::Error>;
}

/// What a rewrite does with a name a segment carries.
pub(crate) enum Carry {
    /// Leave it as it is (and cost no clone).
    Keep,
    /// Put this name in its place.
    Replace(StableName),
    /// Rewrite its path through the same rewriter, and put what
    /// [`SegRewrite::descended`] answers in its place.
    Descend,
}

/// A rewriter, with the answers for the carried names already
/// descended.
struct Deep<'d, 's, W: SegRewrite> {
    w: &'d mut W,
    /// The node the level being walked is spelled at.
    at: RecipeNodeId,
    kept: &'d Kept<Option<StableName>>,
    /// While a level lists the names it descends into first
    /// ([`Descent::first`]): a carried name not descended yet is listed
    /// and left as it is, and the walk goes on.
    listing: Option<&'d mut Vec<&'s StableName>>,
}

impl<'s, W: SegRewrite> Deep<'_, 's, W> {
    /// **A member's indices through [`SegRewrite::index`]**, wherever a
    /// name holds one: a [`RoleSeg::Member`]'s, and a piece's
    /// ([`Self::edge`], [`Self::vertex`]).
    fn indices(&mut self, member: &mut MemberAt) -> Result<(), Stopped<'s, W::Error>> {
        for (index, _) in member {
            *index = self.w.index(*index).map_err(Stopped::Refused)?;
        }
        Ok(())
    }

    /// What a wrapped loft's strut faces as, its locator through the
    /// rewriter.
    fn facing(&mut self, at: &'s LoftFacing) -> Result<LoftFacing, Stopped<'s, W::Error>> {
        Ok(match at {
            LoftFacing::Side(e) => LoftFacing::Side(self.edge(e)?),
            LoftFacing::ArcStart(e) => LoftFacing::ArcStart(self.edge(e)?),
            LoftFacing::ArcEnd(e) => LoftFacing::ArcEnd(self.edge(e)?),
            LoftFacing::Vertex(v) => LoftFacing::Vertex(self.vertex(v)?),
        })
    }

    /// Where a part of a loft entity ends, what it carries through the
    /// rewriter.
    fn part_end(&mut self, end: &'s PartEnd) -> Result<PartEnd, Stopped<'s, W::Error>> {
        Ok(match end {
            PartEnd::Vertex => PartEnd::Vertex,
            PartEnd::Strut(s) => PartEnd::Strut(self.w.strut(*s).map_err(Stopped::Refused)?),
            PartEnd::Facing(s, at) => PartEnd::Facing(self.section(*s)?, self.facing(at)?),
        })
    }

    /// `n` through the rewriter: `None` where it is kept.
    fn through_name(
        &mut self,
        n: &'s StableName,
    ) -> Result<Option<StableName>, Stopped<'s, W::Error>> {
        self.through(None, n)
    }

    /// The name a `From` carries in from `read`, through the rewriter:
    /// `None` where it is kept.
    fn through_carry(
        &mut self,
        read: VarId,
        n: &'s StableName,
    ) -> Result<Option<StableName>, Stopped<'s, W::Error>> {
        self.through(Some(read), n)
    }

    /// `n` as the rewriter's answer for it leaves it.
    fn through(
        &mut self,
        read: Option<VarId>,
        n: &'s StableName,
    ) -> Result<Option<StableName>, Stopped<'s, W::Error>> {
        let carry = self.w.carried(Level { read, name: n });
        self.taken(n, carry)
    }

    /// The name an instance marked, through the rewriter
    /// ([`SegRewrite::marked`]): `None` where it is kept.
    fn through_mark(
        &mut self,
        n: &'s StableName,
    ) -> Result<Option<StableName>, Stopped<'s, W::Error>> {
        let carry = self.w.marked(self.at, n);
        self.taken(n, carry)
    }

    /// `n` as `carry` leaves it.
    fn taken(
        &mut self,
        n: &'s StableName,
        carry: Result<Carry, W::Error>,
    ) -> Result<Option<StableName>, Stopped<'s, W::Error>> {
        match carry.map_err(Stopped::Refused)? {
            Carry::Keep => Ok(None),
            Carry::Replace(next) => Ok(Some(next)),
            Carry::Descend => match (self.kept.get(n), &mut self.listing) {
                (Some(answer), _) => Ok(answer.clone()),
                (None, Some(listed)) => {
                    listed.push(n);
                    Ok(None)
                }
                (None, None) => Err(Stopped::Needs(n)),
            },
        }
    }

    /// A profile edge locator through the rewriter: the name it holds
    /// first, as any name the segment carries, then the locator.
    fn edge(&mut self, e: &'s ProfileEdgeRef) -> Result<ProfileEdgeRef, Stopped<'s, W::Error>> {
        let mut now = e.clone();
        if let (Some(slot), Some(name)) = (now.name_mut(), e.name()) {
            *slot = rewrite_ref(name, self)?;
        }
        let mut e = self.w.edge(now).map_err(Stopped::Refused)?;
        if let ProfileEdgeRef::Piece { member, .. } = &mut e {
            self.indices(member)?;
        }
        Ok(e)
    }

    /// A profile vertex locator through the rewriter, as [`Self::edge`].
    fn vertex(
        &mut self,
        v: &'s ProfileVertexRef,
    ) -> Result<ProfileVertexRef, Stopped<'s, W::Error>> {
        let mut now = v.clone();
        if let (Some(slots), Some(names)) = (now.names_mut(), v.names()) {
            for (slot, name) in slots.into_iter().zip(names) {
                *slot = rewrite_ref(name, self)?;
            }
        }
        let mut v = self.w.vertex(now).map_err(Stopped::Refused)?;
        if let ProfileVertexRef::Piece { member, .. } = &mut v {
            self.indices(member)?;
        }
        Ok(v)
    }

    fn region(&mut self, r: RegionRef) -> Result<RegionRef, Stopped<'s, W::Error>> {
        let mut r = self.w.region(r).map_err(Stopped::Refused)?;
        if let RegionRef::Drawn { member, .. } = &mut r {
            self.indices(member)?;
        }
        Ok(r)
    }

    fn section(&mut self, s: SectionId) -> Result<SectionId, Stopped<'s, W::Error>> {
        self.w.section(s).map_err(Stopped::Refused)
    }

    fn read(&mut self, r: VarId) -> Result<VarId, Stopped<'s, W::Error>> {
        self.w.read(self.at, r).map_err(Stopped::Refused)
    }
}

/// [`StableName::rewrite_path`] as a [`Descent`]: a level is its path
/// rebuilt through the rewriter, and a carried name it descends into is
/// kept as [`SegRewrite::descended`] answers it.
struct Rewriting<'w, W>(&'w mut W);

impl<'s, W: SegRewrite> Descent<'s> for Rewriting<'_, W> {
    type Level = StableName;
    type Kept = Option<StableName>;
    type Error = W::Error;

    /// The level walked as far as the rewriter lets it, every carried
    /// name it descends into listed in the order the walk meets it. A
    /// refusal ends the list: the level's own run meets it again after
    /// the names listed before it are descended, which is where a walk
    /// that recursed would have met it.
    fn first(
        &mut self,
        name: &'s StableName,
        kept: &Kept<Option<StableName>>,
        out: &mut Vec<&'s StableName>,
    ) {
        let listed = name.walk(&mut Deep {
            w: self.0,
            at: name.node,
            kept,
            listing: Some(out),
        });
        drop(listed);
    }

    fn level(
        &mut self,
        name: &'s StableName,
        kept: &Kept<Option<StableName>>,
    ) -> Result<StableName, Stopped<'s, W::Error>> {
        name.walk(&mut Deep {
            w: self.0,
            at: name.node,
            kept,
            listing: None,
        })
    }

    fn keep(
        &mut self,
        name: &'s StableName,
        walked: StableName,
    ) -> Result<Option<StableName>, W::Error> {
        self.0.descended(name, walked)
    }
}

/// One carried name through the rewriter, kept as it is where the
/// rewriter leaves it.
fn rewrite_ref<'s, W: SegRewrite>(
    n: &'s NameRef,
    w: &mut Deep<'_, 's, W>,
) -> Result<NameRef, Stopped<'s, W::Error>> {
    Ok(match w.through_name(n.name())? {
        Some(next) => NameRef::new(next),
        None => n.clone(),
    })
}

/// A sense through the rewriter: a `Through`'s things, each kept as it
/// is where the rewriter leaves it, in the order the path's canonical
/// form restores.
fn rewrite_sense<'s, W: SegRewrite>(
    sense: &'s Sense,
    w: &mut Deep<'_, 's, W>,
) -> Result<Sense, Stopped<'s, W::Error>> {
    Ok(match sense {
        Sense::Through { entering } => Sense::Through {
            entering: entering
                .iter()
                .map(|n| rewrite_ref(n, w))
                .collect::<Result<_, _>>()?,
        },
        plain @ (Sense::Enters | Sense::Leaves | Sense::Outside | Sense::Inside) => plain.clone(),
    })
}

/// A SET of names through the rewriter, each kept as it is where the
/// rewriter leaves it. The set's order is the path's canonical form's
/// to restore, not this walk's.
fn rewrite_set<'s, W: SegRewrite>(
    v: &'s [StableName],
    w: &mut Deep<'_, 's, W>,
) -> Result<Vec<StableName>, Stopped<'s, W::Error>> {
    v.iter()
        .map(|n| Ok(w.through_name(n)?.unwrap_or_else(|| n.clone())))
        .collect()
}

impl RoleSeg {
    /// **This segment rebuilt through `w`** — the one walk over
    /// [`RoleSeg`]'s shape that every rewrite of a role path goes
    /// through ([`SegRewrite`] says which three).
    ///
    /// A segment rebuilt alone is NOT canonical: its sets, its `Borders`
    /// walls, a seam's sides and a `Through` sense's things are in
    /// whatever order the rewrite left them. So the walk is private to [`StableName::rewrite_path`],
    /// which rebuilds the whole path and puts it in canonical form.
    ///
    /// The match is EXHAUSTIVE on purpose, with no wildcard (the
    /// `walk_names` rule): a variant added to [`RoleSeg`] says here
    /// which of the three things it carries — a locator, a name, or
    /// neither — or stops the build. A catch-all would let a new
    /// locator cross a re-anchor stale, or a new carried name cross a
    /// split with an id from another document's space, silently. The
    /// inert half is [`inert_seg`]'s one decision; the locator half is
    /// [`locator_seg`]'s list, spelled arm by arm because each arm
    /// rebuilds its own payload.
    ///
    /// # Errors
    ///
    /// Whatever `w` refuses, at the first thing it refuses.
    #[allow(clippy::too_many_lines)] // one arm per RoleSeg variant, each short
    fn rewrite<'s, W: SegRewrite>(
        &'s self,
        w: &mut Deep<'_, 's, W>,
    ) -> Result<RoleSeg, Stopped<'s, W::Error>> {
        use RoleSeg as R;
        if matches!(self, locator_seg!()) {
            w.w.located(self);
        }
        Ok(match self {
            R::AtStrut(s) => R::AtStrut(w.w.strut(*s).map_err(Stopped::Refused)?),
            // Neither a locator nor a name: verbatim.
            inert_seg!() => self.clone(),
            // The locators.
            R::Cap(c, r) => R::Cap(*c, w.region(r.clone())?),
            R::RevolveCap(m, r) => R::RevolveCap(*m, w.region(r.clone())?),
            R::Lateral(run) => R::Lateral(run.try_map(|e| w.edge(e))?),
            R::RimEdge(c, run) => R::RimEdge(*c, run.try_map(|e| w.edge(e))?),
            R::LateralEdge(v) => R::LateralEdge(w.vertex(v)?),
            R::CapVertex(c, v) => R::CapVertex(*c, w.vertex(v)?),
            R::LoftWall(es) => R::LoftWall(
                es.iter()
                    .map(|(s, rim)| {
                        let rim = match rim {
                            LoftRim::Side(e) => LoftRim::Side(w.edge(e)?),
                            LoftRim::Within(e) => LoftRim::Within(w.edge(e)?),
                            LoftRim::Corner(v) => LoftRim::Corner(w.vertex(v)?),
                        };
                        Ok((w.section(*s)?, rim))
                    })
                    .collect::<Result<_, Stopped<'s, W::Error>>>()?,
            ),
            R::LoftSeam(vs) => R::LoftSeam(
                vs.iter()
                    .map(|(s, v)| Ok((w.section(*s)?, w.vertex(v)?)))
                    .collect::<Result<_, Stopped<'s, W::Error>>>()?,
            ),
            R::LoftSectionEdge(s, e) => R::LoftSectionEdge(w.section(*s)?, w.edge(e)?),
            R::LoftSectionVertex(s, v) => R::LoftSectionVertex(w.section(*s)?, w.vertex(v)?),
            R::Between(from, to) => R::Between(w.part_end(from)?, w.part_end(to)?),
            R::AtFacing(s, at) => R::AtFacing(w.section(*s)?, w.facing(at)?),
            R::Band(run) => R::Band(run.try_map(|e| w.edge(e))?),
            R::BandRim(v) => R::BandRim(w.vertex(v)?),
            R::Meridian(m, run) => R::Meridian(*m, run.try_map(|e| w.edge(e))?),
            R::MeridianVertex(m, v) => R::MeridianVertex(*m, w.vertex(v)?),
            R::Pole(v) => R::Pole(w.vertex(v)?),
            R::AxisEdge(run) => R::AxisEdge(run.try_map(|e| w.edge(e))?),
            // The carried names.
            // BOTH halves: the read is a local id like the minting node,
            // and a rewrite of the id space moves it too.
            // The name is asked with the read it is carried in from
            // ([`SegRewrite::carried`]), so no rewriter depends on the
            // order these two are visited in.
            R::From { read, of } => R::From {
                read: w.read(*read)?,
                of: match w.through_carry(*read, of.name())? {
                    Some(next) => NameRef::new(next),
                    None => of.clone(),
                },
            },
            R::Seam { a, b } => R::Seam {
                a: rewrite_ref(a, w)?,
                b: rewrite_ref(b, w)?,
            },
            R::Crossing { edge, face, sense } => R::Crossing {
                edge: rewrite_ref(edge, w)?,
                face: rewrite_ref(face, w)?,
                sense: rewrite_sense(sense, w)?,
            },
            R::EdgeCrossing(run) => R::EdgeCrossing(
                run.iter()
                    .map(|l| {
                        Ok(RunLine {
                            line: rewrite_ref(&l.line, w)?,
                            sense: rewrite_sense(&l.sense, w)?,
                        })
                    })
                    .collect::<Result<_, Stopped<'s, W::Error>>>()?,
            ),
            R::Merged(v) => R::Merged(rewrite_set(v, w)?),
            R::Fragment(q) => R::Fragment(match q {
                Qualifier::Borders(walls) => Qualifier::Borders(rewrite_set(walls, w)?),
                Qualifier::Keeps(edges) => Qualifier::Keeps(rewrite_set(edges, w)?),
                Qualifier::Ends(ends) => Qualifier::Ends(rewrite_set(ends, w)?),
            }),
            R::SectionEdge { face } => R::SectionEdge {
                face: rewrite_ref(face, w)?,
            },
            R::SplitFragment { parent } => R::SplitFragment {
                parent: rewrite_ref(parent, w)?,
            },
            R::CrossingVertex { edge, sense } => R::CrossingVertex {
                edge: rewrite_ref(edge, w)?,
                sense: rewrite_sense(sense, w)?,
            },
            R::OnToolVertex { of } => R::OnToolVertex {
                of: rewrite_ref(of, w)?,
            },
            R::BlendFace(n) => R::BlendFace(rewrite_ref(n, w)?),
            R::ConventionalVertex(n) => R::ConventionalVertex(rewrite_ref(n, w)?),
            R::OfPart(n) => R::OfPart(match w.through_mark(n.name())? {
                Some(next) => NameRef::new(next),
                None => n.clone(),
            }),
            R::CornerFace(n) => R::CornerFace(rewrite_ref(n, w)?),
            R::TrimEdge { edge, support } => R::TrimEdge {
                edge: rewrite_ref(edge, w)?,
                support: rewrite_ref(support, w)?,
            },
            R::FootVertex { vertex, support } => R::FootVertex {
                vertex: rewrite_ref(vertex, w)?,
                support: rewrite_ref(support, w)?,
            },
            R::EndArc { vertex, edge } => R::EndArc {
                vertex: rewrite_ref(vertex, w)?,
                edge: rewrite_ref(edge, w)?,
            },
            R::Mitre { vertex } => R::Mitre {
                vertex: rewrite_ref(vertex, w)?,
            },
            R::TurnFoot { vertex } => R::TurnFoot {
                vertex: rewrite_ref(vertex, w)?,
            },
            R::BandSection { vertex } => R::BandSection {
                vertex: rewrite_ref(vertex, w)?,
            },
            R::HostFoot { vertex, edge } => R::HostFoot {
                vertex: rewrite_ref(vertex, w)?,
                edge: rewrite_ref(edge, w)?,
            },
            R::BandFace(v) => R::BandFace(rewrite_set(v, w)?),
            R::BandTrim { edge, support } => R::BandTrim {
                edge: rewrite_ref(edge, w)?,
                support: *support,
            },
            R::BandFoot(n) => R::BandFoot(rewrite_ref(n, w)?),
            R::BandCross { edge, band, sense } => R::BandCross {
                edge: rewrite_ref(edge, w)?,
                band: rewrite_set(band, w)?,
                sense: rewrite_sense(sense, w)?,
            },
            R::BandCut(n) => R::BandCut(rewrite_ref(n, w)?),
            R::BandSlit { edge, band } => R::BandSlit {
                edge: rewrite_ref(edge, w)?,
                band: rewrite_set(band, w)?,
            },
            R::Inner(n) => R::Inner(rewrite_ref(n, w)?),
            R::Rim(n) => R::Rim(rewrite_ref(n, w)?),
            R::HoleRim { of, hole } => R::HoleRim {
                of: rewrite_ref(of, w)?,
                hole: *hole,
            },
            R::RimStrip(v) => R::RimStrip(rewrite_set(v, w)?),
            R::WallEnd(v) => R::WallEnd(rewrite_set(v, w)?),
            R::RimCrossing {
                edge,
                hollow,
                enters,
            } => R::RimCrossing {
                edge: rewrite_ref(edge, w)?,
                hollow: rewrite_ref(hollow, w)?,
                enters: *enters,
            },
            R::Member { at, of } => R::Member {
                at: {
                    let mut at = at.clone();
                    w.indices(&mut at)?;
                    at
                },
                of: rewrite_ref(of, w)?,
            },
        })
    }
}

impl StableName {
    /// This name with every segment of its path rebuilt through `w`
    /// ([`RoleSeg::rewrite`]), then put back in canonical form; the
    /// kind and the minting node are not the path's and are kept.
    ///
    /// The canonical form is `names::canonical`'s, the one the emitters
    /// mint: a rewrite that moves the names in a name-ordered position
    /// (a set, a `Borders` set, a junction's run, a seam's two
    /// sides, a `Through` sense's things) can change their order, and a
    /// name the emitter would not mint for the same entity resolves to
    /// nothing.
    ///
    /// A carried name `w` descends into ([`Carry::Descend`]) is
    /// rewritten the same way, and a name nests as deep as its
    /// derivation, so the walk keeps the names it is descending on its
    /// own stack (`names::nest::descend`): a level first lists the
    /// carried names it descends into, each is descended, and the level
    /// is then walked once, every name already descended answered from
    /// what was kept. A rewriter is asked the same questions twice on a
    /// level, so what it answers must be a function of the question.
    ///
    /// # Errors
    ///
    /// Whatever `w` refuses, at the first thing it refuses.
    pub(crate) fn rewrite_path<W: SegRewrite>(self, w: &mut W) -> Result<StableName, W::Error> {
        descend(&self, &mut Rewriting(w))
    }

    /// One level of [`StableName::rewrite_path`]: this name's path
    /// rebuilt through `w`, in canonical form. While the level only
    /// lists what it descends into, the canonical form is left out.
    fn walk<'s, W: SegRewrite>(
        &'s self,
        w: &mut Deep<'_, 's, W>,
    ) -> Result<StableName, Stopped<'s, W::Error>> {
        let path = self
            .path
            .iter()
            .map(|seg| seg.rewrite(w))
            .collect::<Result<_, _>>()?;
        let StableName { kind, node, .. } = self;
        let now = StableName {
            kind: *kind,
            node: *node,
            path,
        };
        if w.listing.is_some() {
            return Ok(now);
        }
        Ok(canonical::form(now))
    }

    /// **What this name spells in its own document**: each level's node,
    /// every read that a level carries, and what its profile locators
    /// denote. What stands under an instance's mark is its part's, which
    /// answers for it. `minted` says which nodes the document minted
    /// ([`crate::Doc::spells`]): a level of any other is not walked.
    pub(crate) fn spelled(&self, minted: &dyn Fn(RecipeNodeId) -> bool) -> SpelledIds {
        let mut walk = Locators {
            spelled: SpelledIds::default(),
            minted,
        };
        if minted(self.node) {
            walk.spelled.nodes.insert(self.node);
            let Ok(_) = self.clone().rewrite_path(&mut walk);
        }
        walk.spelled
    }

    /// **The instance whose copy this names an entity of**, and the name
    /// that its part has for it, in the part's ids; `None` for a name that
    /// holds no mark. A piece that an operation cut of it is of it too.
    #[must_use]
    pub fn copied(&self) -> Option<(RecipeNodeId, &NameRef)> {
        match self.path.first() {
            Some(RoleSeg::OfPart(of)) => Some((self.node, of)),
            _ => None,
        }
    }
}

/// **A name carried in another's path**, as a rewriter is asked of it
/// ([`SegRewrite::carried`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Level<'n> {
    /// The read it was carried in from, for a [`RoleSeg::From`]'s.
    pub(crate) read: Option<VarId>,
    /// The name.
    pub(crate) name: &'n StableName,
}

/// **The ids a name spells in its own document**
/// ([`StableName::spelled`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SpelledIds {
    /// The node of every level walked, the outer name's among them.
    pub(crate) nodes: std::collections::BTreeSet<RecipeNodeId>,
    /// Every read a walked level carries (`From`'s).
    pub(crate) reads: std::collections::BTreeSet<VarId>,
    /// What the walked levels' profile locators denote: what a
    /// `SetProgram` asks of each name the document holds (REFERENCES.md
    /// DM7), whether the new program's partition still holds what the
    /// old one's did.
    pub(crate) referents: std::collections::BTreeSet<Referent>,
}

impl SpelledIds {
    /// Every authored step a walked level spells a piece of, or the
    /// region it opens.
    pub(crate) fn steps(&self) -> std::collections::BTreeSet<StepId> {
        self.referents.iter().flat_map(Referent::steps).collect()
    }
}

/// The walk behind [`StableName::spelled`]: every locator
/// segment read whole for what it denotes ([`RoleSeg::referents`]),
/// every carried name of a node that `minted` answers for descended (its
/// node and reads recorded), nothing rewritten.
struct Locators<'p> {
    spelled: SpelledIds,
    minted: &'p dyn Fn(RecipeNodeId) -> bool,
}

impl SegRewrite for Locators<'_> {
    type Error = core::convert::Infallible;

    /// Nothing is rewritten: the walk only collects what it reads.
    fn section(&mut self, s: SectionId) -> Result<SectionId, Self::Error> {
        Ok(s)
    }

    fn strut(&mut self, s: StrutId) -> Result<StrutId, Self::Error> {
        Ok(s)
    }

    fn located(&mut self, seg: &RoleSeg) {
        self.spelled.referents.extend(seg.referents());
    }

    fn carried(&mut self, level: Level<'_>) -> Result<Carry, Self::Error> {
        Ok(if (self.minted)(level.name.node) {
            self.spelled.nodes.insert(level.name.node);
            Carry::Descend
        } else {
            Carry::Keep
        })
    }

    fn read(&mut self, _: RecipeNodeId, r: VarId) -> Result<VarId, Self::Error> {
        self.spelled.reads.insert(r);
        Ok(r)
    }

    fn descended(
        &mut self,
        _: &StableName,
        _: StableName,
    ) -> Result<Option<StableName>, Self::Error> {
        Ok(None)
    }

    /// An index is the document's own: stepping a piece keeps it.
    fn index(&mut self, index: VarId) -> Result<VarId, Self::Error> {
        Ok(index)
    }
}

/// One locator a segment carries ([`RoleSeg::each_locator`]).
#[derive(Clone, Copy)]
pub(crate) enum Locator<'a> {
    /// A profile edge's.
    Edge(&'a ProfileEdgeRef),
    /// A profile vertex's.
    Vertex(&'a ProfileVertexRef),
}

impl<'a> Locator<'a> {
    /// The names it holds, in declaration order.
    pub(crate) fn each_name(self, f: &mut impl FnMut(&'a NameRef)) {
        match self {
            Self::Edge(e) => e.name().into_iter().for_each(f),
            Self::Vertex(v) => v.names().into_iter().flatten().for_each(f),
        }
    }
}

/// [`Locator`], mutably.
pub(crate) enum LocatorMut<'a> {
    Edge(&'a mut ProfileEdgeRef),
    Vertex(&'a mut ProfileVertexRef),
}

impl<'a> LocatorMut<'a> {
    /// [`Locator::each_name`], mutably.
    pub(crate) fn each_name(self, f: &mut impl FnMut(&'a mut NameRef)) {
        match self {
            Self::Edge(e) => e.name_mut().into_iter().for_each(f),
            Self::Vertex(v) => v.names_mut().into_iter().flatten().for_each(f),
        }
    }
}

/// The walk of the locators a segment carries, in declaration order, for
/// a shared or a mutable borrow alike: `$iter` is the borrow's `iter`.
/// Exhaustive ([`locator_seg`]'s list, then the rest by name).
macro_rules! each_locator_of {
    ($seg:expr, $f:expr, $L:ident, $iter:ident) => {{
        use RoleSeg as R;
        let f = $f;
        macro_rules! facing {
            ($at:expr) => {
                match $at {
                    LoftFacing::Side(e) | LoftFacing::ArcStart(e) | LoftFacing::ArcEnd(e) => {
                        f($L::Edge(e))
                    }
                    LoftFacing::Vertex(v) => f($L::Vertex(v)),
                }
            };
        }
        match $seg {
            R::Lateral(run)
            | R::RimEdge(_, run)
            | R::Band(run)
            | R::Meridian(_, run)
            | R::AxisEdge(run) => run.0.$iter().for_each(|e| f($L::Edge(e))),
            R::LateralEdge(v)
            | R::CapVertex(_, v)
            | R::BandRim(v)
            | R::MeridianVertex(_, v)
            | R::Pole(v)
            | R::LoftSectionVertex(_, v) => f($L::Vertex(v)),
            R::LoftWall(rims) => rims.$iter().for_each(|(_, rim)| match rim {
                LoftRim::Side(e) | LoftRim::Within(e) => f($L::Edge(e)),
                LoftRim::Corner(v) => f($L::Vertex(v)),
            }),
            R::LoftSeam(vs) => vs.$iter().for_each(|(_, v)| f($L::Vertex(v))),
            R::LoftSectionEdge(_, e) => f($L::Edge(e)),
            R::Between(from, to) => {
                for end in [from, to] {
                    match end {
                        PartEnd::Facing(_, at) => facing!(at),
                        PartEnd::Vertex | PartEnd::Strut(_) => {}
                    }
                }
            }
            R::AtFacing(_, at) => facing!(at),
            name_free_seg!()
            | R::From { .. }
            | R::Seam { .. }
            | R::Crossing { .. }
            | R::EdgeCrossing(_)
            | R::Merged(_)
            | R::Fragment(_)
            | R::SectionEdge { .. }
            | R::SplitFragment { .. }
            | R::CrossingVertex { .. }
            | R::OnToolVertex { .. }
            | R::BlendFace(_)
            | R::CornerFace(_)
            | R::TrimEdge { .. }
            | R::FootVertex { .. }
            | R::EndArc { .. }
            | R::HostFoot { .. }
            | R::Mitre { .. }
            | R::TurnFoot { .. }
            | R::BandSection { .. }
            | R::BandFace(_)
            | R::BandTrim { .. }
            | R::BandFoot(_)
            | R::BandCross { .. }
            | R::BandCut(_)
            | R::BandSlit { .. }
            | R::Inner(_)
            | R::Rim(_)
            | R::HoleRim { .. }
            | R::RimCrossing { .. }
            | R::RimStrip(_)
            | R::WallEnd(_)
            | R::Member { .. }
            | R::ConventionalVertex(_)
            | R::OfPart(_) => {}
            // A region is a step, and holds no piece.
            R::Cap(..) | R::RevolveCap(..) => {}
        }
    }};
}

impl RoleSeg {
    /// **Every profile locator this segment carries, in declaration
    /// order**; none for a segment that is no [`locator_seg`].
    pub(crate) fn each_locator<'a>(&'a self, f: &mut impl FnMut(Locator<'a>)) {
        each_locator_of!(self, f, Locator, iter);
    }

    /// [`Self::each_locator`], mutably.
    pub(crate) fn each_locator_mut<'a>(&'a mut self, f: &mut impl FnMut(LocatorMut<'a>)) {
        each_locator_of!(self, f, LocatorMut, iter_mut);
    }

    /// **The profile pieces this segment's own locators rest on**: the
    /// run a swept wall, rim, meridian or axis edge is built over, the
    /// piece that starts at a corner it sits at, the pieces a loft
    /// pairs; none for a cap, which is a region's ([`RegionRef`]), and
    /// none for a segment that carries no locator. The cited names a
    /// segment carries (a `From`'s, a `Merged` set's) are not this
    /// segment's locators, and are not walked.
    #[must_use]
    pub fn pieces(&self) -> Vec<ProfileEdgeRef> {
        self.referents().iter().flat_map(Referent::pieces).collect()
    }

    /// **What this segment's own profile locators denote** ([`Referent`]):
    /// a run-carrying segment its run, a vertex an extrude or a revolve
    /// builds only at a corner that corner, a cap its region, a loft's
    /// pairings their pieces; nothing for a segment that carries no locator. A segment
    /// added to [`RoleSeg`] is classified here or this stops compiling.
    fn referents(&self) -> Vec<Referent> {
        use RoleSeg as R;
        match self {
            R::Lateral(run)
            | R::RimEdge(_, run)
            | R::Band(run)
            | R::Meridian(_, run)
            | R::AxisEdge(run) => vec![Referent::Wall(run.clone())],
            R::LateralEdge(v)
            | R::CapVertex(_, v)
            | R::BandRim(v)
            | R::MeridianVertex(_, v)
            | R::Pole(v) => vec![Referent::Corner(v.clone())],
            R::Cap(_, r) | R::RevolveCap(_, r) => vec![Referent::Region(r.clone())],
            R::LoftWall(rims) => rims
                .iter()
                .map(|(_, r)| Referent::Piece(r.piece()))
                .collect(),
            R::LoftSectionEdge(_, e) => vec![Referent::Piece(e.clone())],
            R::LoftSeam(vs) => vs.iter().map(|(_, v)| Referent::Piece(v.piece())).collect(),
            R::LoftSectionVertex(_, v) => vec![Referent::Piece(v.piece())],
            R::AtFacing(_, at) => vec![Referent::Piece(at.piece())],
            R::Between(from, to) => [from, to]
                .into_iter()
                .filter_map(|end| match end {
                    PartEnd::Facing(_, at) => Some(Referent::Piece(at.piece())),
                    PartEnd::Vertex | PartEnd::Strut(_) => None,
                })
                .collect(),
            inert_seg!()
            | strut_seg!()
            | R::From { .. }
            | R::Seam { .. }
            | R::Crossing { .. }
            | R::EdgeCrossing(_)
            | R::Merged(_)
            | R::Fragment(_)
            | R::SectionEdge { .. }
            | R::SplitFragment { .. }
            | R::CrossingVertex { .. }
            | R::OnToolVertex { .. }
            | R::BlendFace(_)
            | R::CornerFace(_)
            | R::TrimEdge { .. }
            | R::FootVertex { .. }
            | R::EndArc { .. }
            | R::Mitre { .. }
            | R::TurnFoot { .. }
            | R::BandSection { .. }
            | R::HostFoot { .. }
            | R::BandFace(_)
            | R::BandTrim { .. }
            | R::BandFoot(_)
            | R::BandCross { .. }
            | R::BandCut(_)
            | R::BandSlit { .. }
            | R::Inner(_)
            | R::Rim(_)
            | R::HoleRim { .. }
            | R::Member { .. }
            | R::ConventionalVertex(_)
            | R::RimStrip(_)
            | R::RimCrossing { .. }
            | R::WallEnd(_)
            | R::OfPart(_) => Vec::new(),
        }
    }
}

/// The [`RoleSeg`] variants a BOOLEAN emitter never mints, as a
/// PATTERN rather than a predicate.
///
/// A union's value is a fold of the pair verb, so a fold table is a
/// boolean table and this is the same list for both. It is a list of what
/// is minted, and in a fold's tables of what heads a name at all, since
/// every operand enters a fold under a key ([`RoleSeg::From`]). The table
/// that a cut publishes is no such table: a name that the cut passes on
/// stands in it under the head that its maker gave it. Two matches
/// classify segments by it and each does something different with the
/// half it does recognize — the rewrite descends a name's head
/// (`emit_union`'s `collapse`) and rebuilds its tail. Only the
/// negative answer is common, so only the negative answer is
/// shared, and it is shared as an or-pattern for the reason
/// [`name_free_seg`] is: neither match loses its exhaustiveness, so a
/// variant added to [`RoleSeg`] and not added here still stops the
/// build. What changes is that "the boolean emitter does not mint
/// this" is ONE decision at one site instead of two that can be made
/// differently.
///
/// The five it leaves out are the boolean table's own vocabulary:
/// [`RoleSeg::OutputBody`], [`RoleSeg::From`], [`RoleSeg::Seam`],
/// [`RoleSeg::Merged`]
/// and [`RoleSeg::Fragment`]. Each of the two matches decides those
/// for itself, because that is exactly where they differ:
/// a `From` keyed by a fold side is the fold's INTERNAL space
/// (descended through by the rewrite), a `Seam` heads a name alone or as a junction's
/// run of lines, and a `Fragment` is a tail segment rather than a head
/// one.
macro_rules! never_in_a_boolean_table {
    () => {
        $crate::names::RoleSeg::Cap(..)
            | $crate::names::RoleSeg::Lateral(_)
            | $crate::names::RoleSeg::RimEdge(..)
            | $crate::names::RoleSeg::LateralEdge(_)
            | $crate::names::RoleSeg::CapVertex(..)
            | $crate::names::RoleSeg::LoftWall(_)
            | $crate::names::RoleSeg::LoftSeam(_)
            | $crate::names::RoleSeg::LoftSectionEdge(..)
            | $crate::names::RoleSeg::LoftSectionVertex(..)
            | $crate::names::RoleSeg::SubArc(_)
            | $crate::names::RoleSeg::SubArcJoint(_)
            | $crate::names::RoleSeg::Turn(_)
            | $crate::names::RoleSeg::AtStrut(_)
            | $crate::names::RoleSeg::Between(..)
            | $crate::names::RoleSeg::AtFacing(..)
            | $crate::names::RoleSeg::Leg(_)
            | $crate::names::RoleSeg::LegJoint(_)
            | $crate::names::RoleSeg::Band(_)
            | $crate::names::RoleSeg::BandRim(_)
            | $crate::names::RoleSeg::Meridian(..)
            | $crate::names::RoleSeg::MeridianVertex(..)
            | $crate::names::RoleSeg::RevolveCap(..)
            | $crate::names::RoleSeg::Pole(_)
            | $crate::names::RoleSeg::AxisEdge(_)
            | $crate::names::RoleSeg::SplitBody
            | $crate::names::RoleSeg::SectionFace
            | $crate::names::RoleSeg::SectionEdge { .. }
            | $crate::names::RoleSeg::SplitFragment { .. }
            | $crate::names::RoleSeg::CrossingVertex { .. }
            | $crate::names::RoleSeg::OnToolVertex { .. }
            | $crate::names::RoleSeg::BlendFace(_)
            | $crate::names::RoleSeg::CornerFace(_)
            | $crate::names::RoleSeg::TrimEdge { .. }
            | $crate::names::RoleSeg::FootVertex { .. }
            | $crate::names::RoleSeg::EndArc { .. }
            | $crate::names::RoleSeg::HostFoot { .. }
            | $crate::names::RoleSeg::Mitre { .. }
            | $crate::names::RoleSeg::TurnFoot { .. }
            | $crate::names::RoleSeg::BandSection { .. }
            | $crate::names::RoleSeg::BandFace(_)
            | $crate::names::RoleSeg::BandTrim { .. }
            | $crate::names::RoleSeg::BandFoot(_)
            | $crate::names::RoleSeg::BandCross { .. }
            | $crate::names::RoleSeg::BandCut(_)
            | $crate::names::RoleSeg::BandSlit { .. }
            | $crate::names::RoleSeg::Inner(_)
            | $crate::names::RoleSeg::Rim(_)
            | $crate::names::RoleSeg::HoleRim { .. }
            | $crate::names::RoleSeg::Member { .. }
            | $crate::names::RoleSeg::RimStrip(_)
            | $crate::names::RoleSeg::RimCrossing { .. }
            | $crate::names::RoleSeg::WallEnd(_)
            | $crate::names::RoleSeg::OfPart(_)
    };
}

pub(crate) use never_in_a_boolean_table;

#[cfg(test)]
mod tests {
    use super::{
        CapEnd, EntityKind, LoftRim, MeridianEnd, NameRef, PieceRole, ProfileEdgeRef, RegionRef,
        RoleSeg, SectionCircle, StableName, band, band_rim, carried, meridian_vertex,
    };
    use crate::node::{RecipeNodeId, StepId};

    /// The node every pin below mints against.
    const N: RecipeNodeId = RecipeNodeId::new(0, 7);

    /// The vertex where a drawn piece starts.
    fn start_of(piece: &ProfileEdgeRef) -> super::ProfileVertexRef {
        let Some(start) = piece.start() else {
            unreachable!("a drawn piece starts at its own vertex")
        };
        start
    }

    /// The two locator forms every pin below is written at: an
    /// authored piece and a kernel-built section's piece.
    fn edges() -> [ProfileEdgeRef; 2] {
        [
            ProfileEdgeRef::Piece {
                step: StepId::new(0, 3),
                role: PieceRole::RunOut,
                member: Vec::new(),
            },
            ProfileEdgeRef::Section {
                circle: SectionCircle::Bore,
                role: PieceRole::Piece(1),
            },
        ]
    }

    /// A builder mints EXACTLY the name a caller would spell by hand.
    /// One pin per builder, each written the long way — the
    /// spelling they replace at their consumers — at both locator
    /// forms, so a builder cannot drift from the vocabulary without
    /// this file disagreeing with itself.
    #[test]
    fn band_mints_the_hand_spelled_face() {
        for e in edges() {
            assert_eq!(
                band(N, e.clone()),
                StableName {
                    kind: EntityKind::Face,
                    node: N,
                    path: vec![RoleSeg::Band(e.into())],
                }
            );
        }
    }

    #[test]
    fn band_rim_mints_the_hand_spelled_edge() {
        for e in edges() {
            assert_eq!(
                band_rim(N, start_of(&e)),
                StableName {
                    kind: EntityKind::Edge,
                    node: N,
                    path: vec![RoleSeg::BandRim(start_of(&e))],
                }
            );
        }
    }

    #[test]
    fn meridian_vertex_mints_the_hand_spelled_vertex() {
        for e in edges() {
            assert_eq!(
                meridian_vertex(MeridianEnd::Seam, N, start_of(&e)),
                StableName {
                    kind: EntityKind::Vertex,
                    node: N,
                    path: vec![RoleSeg::MeridianVertex(MeridianEnd::Seam, start_of(&e))],
                }
            );
        }
    }

    /// **A piece's vertex is spelled as the piece is**: the vertex
    /// locator a piece starts at carries the same form, step or circle,
    /// and role — and its wire text is the edge's, which is what lets
    /// one piece text name both.
    #[test]
    #[allow(clippy::expect_used)]
    fn a_pieces_start_is_spelled_as_the_piece() {
        for e in edges() {
            let v = start_of(&e);
            assert_eq!(v.step(), e.step());
            assert_eq!(
                serde_json::to_string(&v).expect("serializes"),
                serde_json::to_string(&e).expect("serializes")
            );
        }
        assert_eq!(
            serde_json::to_string(&edges()[0]).expect("serializes"),
            r#"{"Piece":{"step":"0:0000000000000003","role":"RunOut"}}"#
        );
        assert_eq!(
            serde_json::to_string(&edges()[1]).expect("serializes"),
            r#"{"Section":{"circle":"Bore","role":{"Piece":1}}}"#
        );
    }

    /// **A piece's member rides the wire only where it has one**: a
    /// piece outside any block writes the text a document saved before
    /// members existed, and that text reads back as it; a member's
    /// piece and its start round-trip with the member, and are other
    /// pieces than the one outside any block, and than each other.
    #[test]
    #[allow(clippy::expect_used)]
    fn a_pieces_member_rides_the_wire_only_where_it_has_one() {
        use std::collections::BTreeSet;
        let piece = |member| ProfileEdgeRef::Piece {
            step: StepId::new(0, 3),
            role: PieceRole::RunOut,
            member,
        };
        let saved = r#"{"Piece":{"step":"0:0000000000000003","role":"RunOut"}}"#;
        let read: ProfileEdgeRef = serde_json::from_str(saved).expect("an old piece reads");
        assert_eq!(read, piece(Vec::new()), "an old piece reads with no member");
        assert_eq!(
            serde_json::to_string(&piece(Vec::new())).expect("serializes"),
            saved,
            "a piece outside any block writes no member"
        );
        let index = crate::VarId::new(1, 9);
        let members = [vec![(index, 0)], vec![(index, 1)]];
        for at in &members {
            let e = piece(at.clone());
            let text = serde_json::to_string(&e).expect("serializes");
            assert!(text.contains(r#""member":"#), "a member is written: {text}");
            let back: ProfileEdgeRef = serde_json::from_str(&text).expect("reads back");
            assert_eq!(back, e, "the member round-trips: {text}");
            let v = start_of(&e);
            let back: super::ProfileVertexRef =
                serde_json::from_str(&serde_json::to_string(&v).expect("serializes"))
                    .expect("reads back");
            assert_eq!(back, v, "the start keeps the member");
            assert_eq!(back.piece(), e, "and is the piece's start");
            let wall = band(N, e);
            let back: StableName =
                serde_json::from_str(&serde_json::to_string(&wall).expect("serializes"))
                    .expect("reads back");
            assert_eq!(back, wall, "a name round-trips with its piece's member");
        }
        let names: BTreeSet<StableName> = [Vec::new(), members[0].clone(), members[1].clone()]
            .into_iter()
            .map(|at| band(N, piece(at)))
            .collect();
        assert_eq!(
            names.len(),
            3,
            "pieces that differ only in member are other names"
        );
        let corners: BTreeSet<_> = names
            .iter()
            .map(|n| match &n.path[..] {
                [RoleSeg::Band(run)] => start_of(&run.pieces()[0]),
                _ => unreachable!("built as a band"),
            })
            .collect();
        assert_eq!(corners.len(), 3, "and their starts are other corners");
    }

    /// **A rewrite moves a piece's member indices as it moves a
    /// family member's**: every index id passes through
    /// [`super::SegRewrite::index`], on an edge's member and on a
    /// vertex's, and the values stay.
    #[test]
    fn a_rewrite_moves_a_pieces_member_indices() {
        struct Shift;
        impl super::SegRewrite for Shift {
            type Error = core::convert::Infallible;
            fn section(
                &mut self,
                s: crate::node::SectionId,
            ) -> Result<crate::node::SectionId, Self::Error> {
                Ok(s)
            }
            fn strut(&mut self, s: crate::StrutId) -> Result<crate::StrutId, Self::Error> {
                Ok(s)
            }
            fn index(&mut self, index: crate::VarId) -> Result<crate::VarId, Self::Error> {
                Ok(crate::VarId::new(index.0.ordinal() + 1, index.0.digest()))
            }
        }
        let (from, to) = (crate::VarId::new(1, 9), crate::VarId::new(2, 9));
        let piece = |at| ProfileEdgeRef::Piece {
            step: StepId::new(0, 3),
            role: PieceRole::Leg,
            member: vec![(at, 4)],
        };
        let wall = |at| band(N, piece(at));
        let corner = |at| band_rim(N, start_of(&piece(at)));
        let Ok(moved) = wall(from).rewrite_path(&mut Shift);
        assert_eq!(moved, wall(to), "an edge's member index moves");
        let Ok(moved) = corner(from).rewrite_path(&mut Shift);
        assert_eq!(moved, corner(to), "a vertex's member index moves");
        let caps = |at| {
            let region = || RegionRef::Drawn {
                step: StepId::new(0, 3),
                member: vec![(at, 4)],
            };
            [
                RoleSeg::Cap(CapEnd::End, region()),
                RoleSeg::RevolveCap(MeridianEnd::End, region()),
            ]
            .map(|seg| StableName {
                kind: EntityKind::Face,
                node: N,
                path: vec![seg],
            })
        };
        for (old, new) in caps(from).into_iter().zip(caps(to)) {
            let Ok(moved) = old.rewrite_path(&mut Shift);
            assert_eq!(moved, new, "a cap's member index moves");
        }
    }

    /// **A piece prints its member only where it has one**, so a piece
    /// outside any block prints the text the committed digests read.
    #[test]
    fn a_piece_prints_its_member_only_where_it_has_one() {
        let piece = |member| ProfileEdgeRef::Piece {
            step: StepId::new(0, 3),
            role: PieceRole::RunOut,
            member,
        };
        let bare = format!("{:?}", piece(Vec::new()));
        assert!(!bare.contains("member"), "{bare}");
        let held = format!("{:?}", piece(vec![(crate::VarId::new(1, 9), 2)]));
        assert!(held.contains("member: ["), "{held}");
        assert_eq!(
            format!("{:?}", start_of(&piece(Vec::new()))),
            bare,
            "a start prints as its piece"
        );
    }

    /// **A name's piece steps are its own path's and every carried
    /// name's**.
    #[test]
    fn piece_steps_read_the_name_and_what_it_carries() {
        let wall = |node: u64, step: u64| StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, node),
            path: vec![RoleSeg::Lateral(
                ProfileEdgeRef::Piece {
                    step: StepId::new(0, step),
                    role: PieceRole::Leg,
                    member: Vec::new(),
                }
                .into(),
            )],
        };
        let carried_wall = carried(RecipeNodeId::new(0, 9), crate::VarId::new(1, 9), wall(1, 4));
        assert_eq!(
            carried_wall
                .spelled(&|_| true)
                .steps()
                .into_iter()
                .collect::<Vec<_>>(),
            vec![StepId::new(0, 4)]
        );
        let [_, section] = edges();
        let section = band(N, section);
        assert!(
            section.spelled(&|_| true).steps().is_empty(),
            "a section has no step"
        );
    }

    /// **Every locator segment is read whole for what it denotes of a
    /// partition** (REFERENCES.md DM7): each run-carrying segment as
    /// its run, each vertex an extrude or a revolve builds only at a
    /// corner as that corner, and a loft's pairings as their pieces,
    /// on the name's own path and inside a name it carries.
    #[test]
    fn each_locator_segment_denotes_its_run_its_corner_or_its_piece() {
        #![allow(clippy::expect_used)]
        use super::{CapEnd, MeridianEnd as M, PieceRun, Referent};
        let piece = |step: u64| ProfileEdgeRef::Piece {
            step: StepId::new(0, step),
            role: PieceRole::Leg,
            member: Vec::new(),
        };
        let run = PieceRun::new(vec![piece(3), piece(4)]).expect("two pieces");
        let v = start_of(&piece(4));
        let section = crate::node::SectionId::new(0, 2);
        let wall = Referent::Wall(run.clone());
        let corner = Referent::Corner(v.clone());
        let rows: Vec<(RoleSeg, Vec<Referent>)> = vec![
            (RoleSeg::Lateral(run.clone()), vec![wall.clone()]),
            (
                RoleSeg::RimEdge(CapEnd::End, run.clone()),
                vec![wall.clone()],
            ),
            (RoleSeg::Band(run.clone()), vec![wall.clone()]),
            (RoleSeg::Meridian(M::Start, run.clone()), vec![wall.clone()]),
            (RoleSeg::AxisEdge(run.clone()), vec![wall.clone()]),
            (RoleSeg::LateralEdge(v.clone()), vec![corner.clone()]),
            (
                RoleSeg::CapVertex(CapEnd::Start, v.clone()),
                vec![corner.clone()],
            ),
            (RoleSeg::BandRim(v.clone()), vec![corner.clone()]),
            (
                RoleSeg::MeridianVertex(M::End, v.clone()),
                vec![corner.clone()],
            ),
            (RoleSeg::Pole(v.clone()), vec![corner]),
            (
                RoleSeg::LoftWall(vec![
                    (section, LoftRim::Side(piece(3))),
                    (section, LoftRim::Corner(v.clone())),
                ]),
                vec![Referent::Piece(piece(3)), Referent::Piece(piece(4))],
            ),
            (
                RoleSeg::LoftSectionEdge(section, piece(3)),
                vec![Referent::Piece(piece(3))],
            ),
            (
                RoleSeg::LoftSeam(vec![(section, v.clone())]),
                vec![Referent::Piece(piece(4))],
            ),
            (
                RoleSeg::LoftSectionVertex(section, v.clone()),
                vec![Referent::Piece(piece(4))],
            ),
            (RoleSeg::OutputBody, vec![]),
        ];
        for (seg, want) in rows {
            let kind = if matches!(seg, RoleSeg::Lateral(_) | RoleSeg::Band(_)) {
                EntityKind::Face
            } else {
                EntityKind::Edge
            };
            let name = StableName {
                kind,
                node: N,
                path: vec![seg.clone()],
            };
            let want: std::collections::BTreeSet<Referent> = want.into_iter().collect();
            assert_eq!(name.spelled(&|_| true).referents, want, "{seg:?}");
            let outer = carried(RecipeNodeId::new(0, 9), crate::VarId::new(1, 9), name);
            assert_eq!(outer.spelled(&|_| true).referents, want, "{seg:?}, carried");
        }
    }

    /// **What stands under an instance's mark is no name of this
    /// document's**, though its ids be this document's: a rewriter does not
    /// see it, and it spells nothing here. *Breaks if* a mark is descended
    /// as any other carry is. The same name under a `Member` is seen.
    #[test]
    fn a_rewriter_keeps_what_stands_under_a_mark() {
        struct Sees(Vec<RecipeNodeId>);
        impl super::SegRewrite for Sees {
            type Error = core::convert::Infallible;
            fn carried(&mut self, level: super::Level<'_>) -> Result<super::Carry, Self::Error> {
                self.0.push(level.name.node);
                Ok(super::Carry::Descend)
            }
            fn section(
                &mut self,
                s: crate::node::SectionId,
            ) -> Result<crate::node::SectionId, Self::Error> {
                Ok(s)
            }
            fn strut(
                &mut self,
                s: crate::node::StrutId,
            ) -> Result<crate::node::StrutId, Self::Error> {
                Ok(s)
            }
            fn index(&mut self, index: crate::VarId) -> Result<crate::VarId, Self::Error> {
                Ok(index)
            }
        }
        let inner = band_rim(N, start_of(&edges()[0]));
        let [copy, outer] = [8, 9].map(|n| RecipeNodeId::new(0, n));
        let under = |node, seg: RoleSeg| StableName {
            kind: inner.kind,
            node,
            path: vec![seg],
        };
        let of = || NameRef::new(inner.clone());
        let member = RoleSeg::Member {
            at: Vec::new(),
            of: of(),
        };
        for (seg, want) in [(RoleSeg::OfPart(of()), vec![copy]), (member, vec![copy, N])] {
            let name = carried(outer, crate::VarId::new(1, 7), under(copy, seg));
            let mut sees = Sees(Vec::new());
            let Ok(same) = name.clone().rewrite_path(&mut sees);
            // A level is asked again once what it carries is descended.
            sees.0.sort();
            sees.0.dedup();
            let mut want = want;
            want.sort();
            assert_eq!((same, &sees.0), (name.clone(), &want));
            let nodes: Vec<_> = name.spelled(&|_| true).nodes.into_iter().collect();
            let mut want: Vec<_> = want.into_iter().chain([outer]).collect();
            want.sort();
            assert_eq!(nodes, want);
        }
    }

    /// `carried` takes the INNER name's kind, which is the one field
    /// of a pass-through wrapper a caller can get wrong: the pin
    /// wraps an edge and asserts the wrapper is an edge.
    #[test]
    fn carried_mints_the_hand_spelled_wrapper_and_keeps_the_kind() {
        let inner = band_rim(N, start_of(&edges()[0]));
        let outer = RecipeNodeId::new(0, 9);
        assert_eq!(
            carried(outer, crate::VarId::new(1, 7), inner.clone()),
            StableName {
                kind: EntityKind::Edge,
                node: outer,
                path: vec![RoleSeg::From {
                    read: crate::VarId::new(1, 7),
                    of: NameRef::new(inner),
                }],
            }
        );
    }
}
