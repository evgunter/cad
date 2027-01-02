//! The per-face patch memo behind [`crate::tessellate_with`]: a face
//! whose inputs are bit-identical to one already meshed is placed from
//! the memo instead of run through its lane.
//!
//! # Why this is sound
//!
//! Per-face tessellation is a pure function of the face's inputs and
//! nothing else (crate docs, *Watertightness and the memo-key
//! contract*), and D9 makes "same bits ⇒ same patch" a theorem rather
//! than a hope. So a memo keyed by those bits can answer for the lane,
//! and the ONE defect this design can have is a key that omits an
//! input the lane reads. [`FaceInputs`] states the key as the list of
//! inputs each lane reads; `tests/index_memo.rs` in `viewer` is the
//! differential that proves it across edits, and `tests/patch_memo.rs`
//! here mutates each input singly.
//!
//! # The key, per lane
//!
//! Everything below is folded as BYTES: `f64`s by their bit pattern
//! (so `-0.0` and `0.0` differ, and NaN equals itself), every
//! sequence length-prefixed, every enum variant tagged. Arena keys —
//! `FaceKey`, `EdgeKey`, mesh vertex ids — are NOT in the key: they
//! are lineage-scoped, and a memo that outlives an evaluation must not
//! depend on them. Where a lane reads a mesh id it reads it for its
//! IDENTITY (which boundary points are the same point), and that
//! structure is folded as a relabeling: the face's boundary id
//! sequence numbered by first occurrence.
//!
//! Common to every lane:
//! - δ (the chordal tolerance; every lane's step and the certificates'
//!   bar derive from it) and the ambient tolerance's ε and k (the lanes'
//!   `Eps`, the planar lane's frame band and the chart lane's band
//!   derive from those);
//! - the surface's KIND (the dispatch reads it);
//! - for each loop in face order (outer, then rings), for each edge in
//!   walk order: its traversal direction, its certified carrier
//!   (`Curve3`) and parameter interval, its chord points' positions,
//!   and the identity relabeling of its chord ids.
//!
//! The planar lane reads nothing more: its chart frame comes from the
//! boundary, not from the stored plane.
//!
//! The chart lane additionally reads the surface's fields (an
//! `Approx` face's fit, which is the geometry the lane meshes, and the
//! screw that it describes, whose cells and chart size a wall's lattice),
//! the face's `sense` (its polygon's orientation check,
//! `trimmed::trim_orientation`, and its outward normal), each edge's
//! chord PARAMETERS (it evaluates pcurves on that
//! schedule), each half-edge's image where the face's domain places it
//! (`topo::Body::face_lift`: the loop's lift, and a ring's moved into its
//! outer loop's sheet). No lane reads anything about the faces across its
//! edges: a side two faces both make is split where the patches join
//! (`crate::join`), from what the patch itself holds.
//!
//! # The entry identity a consumer can cache against
//!
//! A hit compares the entry's full key bytes, so the fact a hit
//! establishes is stronger than "the digests agree": the face's inputs
//! ARE the stored face's inputs, byte for byte. [`StoredPatchId`]
//! carries that fact out of the memo — one identity per entry, minted
//! at the insert that created it and reported for every face answered
//! from it — so a consumer that caches something derived from a face's
//! PLACED corners (the pick index's per-patch triangle table and BVH)
//! can key that cache by the id and reuse it with no comparison of its
//! own. Its type docs carry the argument from key bytes to corners.
//!
//! # Eviction and D9
//!
//! Eviction is generational: [`PatchMemo::end_picture`] drops every
//! entry not used since the previous call, so the memo holds one
//! picture's worth of patches and cannot grow. A caller that reuses a
//! whole body's mesh without re-tessellating it keeps that body's
//! faces alive with [`PatchMemo::keep`].
//!
//! The map is keyed by a fixed 128-bit FNV-1a digest of the key bytes
//! (two independent bases), never by `std`'s per-process hasher; a
//! lookup by content influences nothing, and the one iteration
//! (eviction) is order-independent. A digest collision would be a
//! wrong mesh, so every entry carries its full key bytes and a hit
//! compares them — a false hit is impossible by construction.
//!
//! The FNV constants here are one of the tree's many copies, and the
//! picture/open/close counter machinery is re-spelled by
//! `editor_core::PickMemo`; both are named for consolidation in
//! `work/perf/fnv-digest-and-memo-machinery-copies.md`.

use std::collections::HashMap;

use geom::surfaces::screw::{Screw, SweptByScrew};
use geom::{
    Curve3, CurveData, DatumValue, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface, SurfaceData,
};
use geom_brep::{
    Channel, FocalImage, FramedCarrier, Pcurve, ProjectedChart, SpiricImage, WallTorus,
};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3, Tol, Vec2, Vec3};
use topo::{Body, FaceKey};

use crate::boundary::loop_half_edges;
use crate::chords::ChordPass;
use crate::sizing::Eps;
use crate::tessellate::{Lane, Patch, PatchVertex};
use crate::types::TessellateError;

/// A face's content digest: 128 bits of FNV-1a over its key bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PatchDigest([u64; 2]);

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
/// The second lane's basis: the golden-ratio constant XORed in, so
/// the two 64-bit digests start from independent states.
const HI_TWEAK: u64 = 0x9e37_79b9_7f4a_7c15;

impl PatchDigest {
    fn of(bytes: &[u8]) -> Self {
        let mut lo = FNV_OFFSET;
        let mut hi = FNV_OFFSET ^ HI_TWEAK;
        for &b in bytes {
            lo ^= u64::from(b);
            lo = lo.wrapping_mul(FNV_PRIME);
            hi ^= u64::from(b);
            hi = hi.wrapping_mul(FNV_PRIME);
        }
        Self([lo, hi])
    }
}

/// The identity of one memo entry, minted at the insert that created
/// it and never reused.
///
/// **The invariant.** A face is reported under an id only where its
/// placed corners are its entry's: a patch the join split
/// (`crate::join`) carries points no entry holds, and is reported under
/// none. Two faces reported under one id have the same
/// key bytes — a hit compares the entry's FULL key, so this is decided
/// on the far side of that comparison, which a digest is not — and
/// therefore the same PLACED corners, bit for bit: a face's corners
/// are its interior points, copied verbatim out of the entry, plus its
/// boundary points, which [`StoredPatch::place`] reads at
/// [`FaceInputs::boundary_ids`]'s slots, and both sequences come off
/// [`FaceInputs::walk`] — the face's one boundary walk, which the key
/// folds a position for at every slot the id sequence holds an id at.
/// So a consumer caching anything derived from a face's placed corners
/// (the pick index's per-patch table and BVH, `editor_core`'s
/// `PickMemo`) keys it by this and owes no comparison of its own.
///
/// **Scope, and the thing the type cannot check.** An id names an
/// entry of ONE [`PatchMemo`]; the value carries no memo identity, so
/// ids minted by two memos collide silently and a consumer that mixed
/// them would serve one memo's geometry for the other's face. What
/// holds it in this tree is structural: a `PickMemo` owns its
/// `PatchMemo`, its table level is private, and the door that takes
/// both a `PatchKeys` and the memo (`MeshPick::build_with`) is
/// `pub(crate)` and is only ever handed that memo's own keys. A new
/// consumer owes the same pairing by construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StoredPatchId(u64);

/// One face's row in [`PatchKeys`].
///
/// `PartialEq` is deliberately NOT derived here: see [`PatchKeys`]'s.
#[derive(Clone, Copy, Debug)]
struct FaceRow {
    digest: PatchDigest,
    stored: Option<StoredPatchId>,
}

/// One tessellation's faces, in face-arena order: each face's digest —
/// what [`PatchMemo::keep`] takes to keep a reused body's faces alive
/// — and the id of the memo entry its patch came from or became, where
/// there is one ([`StoredPatchId`]).
///
/// The id is absent where the memo holds no entry for the face (its
/// lane refused, or it named a shared id outside its own boundary walk:
/// the key-completeness defect [`PatchMemo::record`] names), and where
/// the face has an entry but the join split its patch, so that its
/// placed corners are not the entry's (`crate::join`).
///
/// **Equality is over the digests alone, and the ids are excluded on
/// purpose.** A digest is a function of the face's inputs, so two
/// tessellations of the same faces carry equal keys however they were
/// produced; a [`StoredPatchId`] is a fact about ONE memo's history —
/// which entry answered, and when it was minted — so folding it into
/// `==` would make keys from two memos unequal for faces that are
/// byte-identical, and would quietly turn every `assert_eq!` on
/// `PatchKeys` into an assertion about memo history. A caller that
/// wants the ids compared compares [`PatchKeys::stored_ids`].
#[derive(Clone, Debug, Default)]
pub struct PatchKeys(Vec<FaceRow>);

impl PartialEq for PatchKeys {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl Eq for PatchKeys {}

impl PatchKeys {
    /// One row per face.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the tessellation had no faces.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The digests, in face-arena order.
    pub fn iter(&self) -> impl Iterator<Item = PatchDigest> + '_ {
        self.0.iter().map(|row| row.digest)
    }

    /// The digest of the face at position `i`, if the tessellation
    /// had one.
    pub fn get(&self, i: usize) -> Option<PatchDigest> {
        self.0.get(i).map(|row| row.digest)
    }

    /// The memo entry the face at position `i` was answered from or
    /// stored as — the identity its placed corners are bit-identical
    /// under ([`StoredPatchId`]) — and `None` where there is none or the
    /// join split the face's patch.
    pub fn stored(&self, i: usize) -> Option<StoredPatchId> {
        self.0.get(i).and_then(|row| row.stored)
    }

    /// Every entry id the tessellation reports, in face-arena order,
    /// skipping the faces it reports none for ([`Self::stored`]).
    pub fn stored_ids(&self) -> impl Iterator<Item = StoredPatchId> + '_ {
        self.0.iter().filter_map(|row| row.stored)
    }

    /// Names no entry for the face at position `i`: its placed corners are
    /// not the entry's (the join split it, `crate::join`).
    ///
    /// # Panics
    ///
    /// Where no face is at `i`: the fold names only faces it placed, so
    /// one out of range is a bug.
    pub(crate) fn unstore(&mut self, i: usize) {
        let Some(row) = self.0.get_mut(i) else {
            unreachable!(
                "face {i} of {}: the join names only faces it placed",
                self.0.len()
            );
        };
        row.stored = None;
    }

    pub(crate) fn push(&mut self, digest: PatchDigest, stored: Option<StoredPatchId>) {
        self.0.push(FaceRow { digest, stored });
    }
}

/// One memoised face: its key bytes (compared on every hit), its
/// patch, the identity it is reported under and the picture it was
/// last used in.
struct Entry {
    key: Vec<u8>,
    patch: StoredPatch,
    /// Minted at this insert, never reused ([`StoredPatchId`]).
    id: StoredPatchId,
    picture: u64,
}

/// The memo. Owned by whoever owns the previous picture; see the
/// module docs for the key and the eviction rule.
#[derive(Default)]
pub struct PatchMemo {
    entries: HashMap<PatchDigest, Entry>,
    /// The next entry identity to mint. Monotone for the memo's whole
    /// life, so an id names one insert and a replaced entry's id is
    /// never handed out again ([`StoredPatchId`]).
    next_id: u64,
    /// The picture being built: entries used carry this stamp.
    picture: u64,
    /// Whether the last picture was closed and nothing has started the
    /// next: the counters below then describe the closed picture, and
    /// the next use zeroes them.
    closed: bool,
    hits: usize,
    misses: usize,
}

/// **The dump is held to the declaration**: `Self` is destructured
/// exhaustively, so a field added to [`PatchMemo`] is an E0027
/// unbound-pattern error rather than a value silently absent from every
/// dump. `entries` is carried as its COUNT — the fact a dump is asked
/// for, where the map itself is every patch's triangles.
///
/// Two fields are not carried at all, so this ends in
/// `finish_non_exhaustive`: `finish` claims every field is shown and
/// these are not. `next_id` is the mint counter, an implementation
/// detail of identity rather than a fact about the memo's contents;
/// `closed` qualifies the counters beside it and is the one a reader of
/// `hits`/`misses` would want — `work/tesslane/memo-dumps-hide-the-closed-bit-the-counters-depend-on.md`.
impl core::fmt::Debug for PatchMemo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            entries,
            next_id: _,
            picture,
            closed: _,
            hits,
            misses,
        } = self;
        f.debug_struct("PatchMemo")
            .field("entries", &entries.len())
            .field("picture", picture)
            .field("hits", hits)
            .field("misses", misses)
            .finish_non_exhaustive()
    }
}

impl PatchMemo {
    /// An empty memo.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many faces the memo holds.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the memo holds nothing.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The memo's heap footprint, approximately: every entry's key
    /// bytes, its identity, its interior points, its triangles and the
    /// chart corners its splits read (`crate::join::Splits`). A
    /// measurement door, not a budget.
    pub fn bytes(&self) -> usize {
        self.entries
            .values()
            .map(|e| {
                e.key.len()
                    + core::mem::size_of::<StoredPatchId>()
                    + e.patch.interior.len() * core::mem::size_of::<Point3<f64>>()
                    + e.patch.triangles.len() * core::mem::size_of::<[StoredVertex; 3]>()
                    + e.patch.splits.bytes()
            })
            .sum()
    }

    /// Faces answered from the memo in the current picture — or, once
    /// [`PatchMemo::end_picture`] has closed it and nothing has started
    /// the next, in that closed picture.
    pub fn hits(&self) -> usize {
        self.hits
    }

    /// Faces run through their lane, over the same picture
    /// [`PatchMemo::hits`] counts.
    pub fn misses(&self) -> usize {
        self.misses
    }

    /// The first use after a close starts the next picture's counts.
    fn open(&mut self) {
        if self.closed {
            self.closed = false;
            self.hits = 0;
            self.misses = 0;
        }
    }

    /// Mark `keys`' faces as part of the picture being built, so
    /// [`PatchMemo::end_picture`] keeps them: the caller reused a
    /// whole tessellation and its faces were never looked up.
    pub fn keep(&mut self, keys: &PatchKeys) {
        self.open();
        for digest in keys.iter() {
            if let Some(entry) = self.entries.get_mut(&digest) {
                entry.picture = self.picture;
            }
        }
    }

    /// Close the picture: drop every entry not used in it. The memo
    /// then holds exactly the faces of the picture just built, and its
    /// counts describe that picture until the next one starts.
    pub fn end_picture(&mut self) {
        let picture = self.picture;
        self.entries.retain(|_, entry| entry.picture == picture);
        self.picture += 1;
        self.closed = true;
    }

    /// Stores `patch` under `digest`, replacing whatever that digest
    /// held, and answers the identity the new entry is reported under.
    fn insert(&mut self, digest: PatchDigest, key: Vec<u8>, patch: StoredPatch) -> StoredPatchId {
        self.open();
        let picture = self.picture;
        let id = StoredPatchId(self.next_id);
        self.next_id += 1;
        self.entries.insert(
            digest,
            Entry {
                key,
                patch,
                id,
                picture,
            },
        );
        id
    }

    /// The patch under `digest`, if the memo holds one whose FULL key
    /// bytes match — so a digest collision is a miss and not a wrong
    /// patch.
    fn stored(&self, digest: PatchDigest, key: &[u8]) -> Option<(&StoredPatch, StoredPatchId)> {
        match self.entries.get(&digest) {
            Some(entry) if entry.key == key => Some((&entry.patch, entry.id)),
            _ => None,
        }
    }

    /// The memo's PURE half of one face: its key, its boundary walk,
    /// and the stored entry itself when the memo holds one.
    ///
    /// `&self` only — no counter, no picture stamp, no insert — which
    /// is what lets it run inside `tessellate`'s per-face parallel map
    /// (D9 idiom 1). Everything it decides travels to the arena-order
    /// fold: the [`Placement`] the fold performs, and the [`FaceMemo`]
    /// [`PatchMemo::record`] applies.
    ///
    /// **A hit borrows rather than builds.** The entry is handed to the
    /// fold as `&StoredPatch` and placed straight into the mesh arena
    /// there, so the map allocates no patch for it — the two `Vec`s a
    /// restored patch used to cost were allocated on a worker and freed
    /// on the caller, which is the per-face price
    /// `work/perf/parallel-map-costs-a-fixed-price-on-a-cheap-body.md`
    /// measures. What the hit still allocates is its key and its
    /// boundary walk, and neither is avoidable: the key IS the lookup
    /// and the boundary is what the stored corners are renamed against.
    ///
    /// `inputs` is the face's key; its boundary id sequence is what the
    /// stored patch's shared corners are named against.
    pub(crate) fn lookup(&self, inputs: &FaceInputs) -> FaceLookup<'_> {
        let key = inputs.key();
        let digest = PatchDigest::of(&key);
        let boundary = inputs.boundary_ids();
        let stored = self.stored(digest, &key);
        FaceLookup {
            digest,
            key,
            boundary,
            stored,
        }
    }

    /// The memo's MUTATING half of one face, applied in face-arena
    /// order: the digest and the entry identity into `keys`, the hit
    /// or miss counted, the entry's picture stamped, and a missed
    /// face's patch stored under a freshly minted id.
    ///
    /// Arena order is the contract, not a convenience —
    /// [`PatchMemo::hits`] and [`PatchMemo::misses`] are counts over an
    /// ordered walk and `PatchKeys` is a per-face sequence, so both are
    /// the numbers the serial loop produced only because this runs
    /// where that loop's body did.
    pub(crate) fn record(&mut self, face: FaceMemo, keys: &mut PatchKeys) {
        self.open();
        let picture = self.picture;
        let stored = match face.outcome {
            Outcome::Hit { key, id } => {
                self.hits += 1;
                // Stamped on the FULL key, as the serial `get` had it.
                // A same-picture insert can have replaced this digest's
                // entry with one whose bytes are another face's; that
                // entry is not this face's and keeping it alive on this
                // face's behalf would serve a collision.
                if let Some(entry) = self.entries.get_mut(&face.digest)
                    && entry.key == key
                {
                    entry.picture = picture;
                }
                // The id the MAP read, not whatever this digest holds
                // now: that entry is the one this face's corners were
                // placed from, which is what the id names.
                Some(id)
            }
            Outcome::Refused => {
                self.misses += 1;
                None
            }
            Outcome::Miss { key, stored } => {
                self.misses += 1;
                match stored {
                    Some(stored) => Some(self.insert(face.digest, key, stored)),
                    // A lane named a shared id outside its own
                    // boundary. The patch it produced is right — it was
                    // just computed — but the key cannot name that id,
                    // so nothing is stored and the face is meshed
                    // afresh every picture. Debug builds say so: it is
                    // a key-completeness defect, not a state.
                    None => {
                        debug_assert!(
                            false,
                            "a lane emitted a shared mesh id outside its face's boundary walk"
                        );
                        None
                    }
                }
            }
        };
        keys.push(face.digest, stored);
    }
}

/// One face's read of the memo, taken from `&PatchMemo` alone
/// ([`PatchMemo::lookup`]).
pub(crate) struct FaceLookup<'m> {
    digest: PatchDigest,
    key: Vec<u8>,
    boundary: Vec<u32>,
    stored: Option<(&'m StoredPatch, StoredPatchId)>,
}

impl<'m> FaceLookup<'m> {
    /// Closes a face the memo answered: what the fold places, and what
    /// it owes the memo. `Err` gives the lookup back — the memo did not
    /// hold this face, so its lane runs and [`FaceLookup::ran`] or
    /// [`FaceLookup::refused`] closes it.
    ///
    /// A `Result` rather than an `Option` plus a second accessor so the
    /// caller cannot close a hit as a miss: the value that answers "was
    /// it there" is the value that carries the answer.
    #[allow(clippy::result_large_err)]
    pub(crate) fn answered(self) -> Result<(Placement<'m>, FaceMemo), Self> {
        let Some((stored, id)) = self.stored else {
            return Err(self);
        };
        Ok((
            Placement::Memo {
                stored,
                boundary: self.boundary,
            },
            FaceMemo {
                digest: self.digest,
                outcome: Outcome::Hit { key: self.key, id },
            },
        ))
    }

    /// Closes a face whose lane refused. There is no patch to store,
    /// and the miss is still a miss: the serial loop counted it before
    /// it ran the lane, so the counters over a picture that failed are
    /// what they were.
    pub(crate) fn refused(self) -> FaceMemo {
        FaceMemo {
            digest: self.digest,
            outcome: Outcome::Refused,
        }
    }

    /// Closes a face whose lane ran, naming `patch`'s shared corners
    /// against the boundary walk so the entry is placeable in a mesh
    /// with different ids.
    ///
    /// The renaming happens HERE, in the map, rather than in the fold:
    /// it is per-face work over the face's own patch, and the fold's
    /// only business is the order.
    pub(crate) fn ran(self, patch: Patch) -> (Placement<'m>, FaceMemo) {
        let stored = StoredPatch::store(&patch, &self.boundary);
        (
            Placement::Lane(patch),
            FaceMemo {
                digest: self.digest,
                outcome: Outcome::Miss {
                    stored,
                    key: self.key,
                },
            },
        )
    }
}

/// What the arena-order fold puts into the mesh arena for one face.
///
/// The two arms are the two places a face's triangles can come from,
/// and neither builds a patch the fold then throws away: a lane's patch
/// moves into the arena, and a memo hit is renamed straight out of the
/// entry the map read.
pub(crate) enum Placement<'m> {
    /// The lane ran: its own patch, placed as it stands.
    Lane(Patch),
    /// The memo answered: this entry, renamed against `boundary`.
    ///
    /// It BORROWS the memo, which is why the fold places every face
    /// before it records any of them — an insert during the fold could
    /// otherwise replace the entry a later hit is still pointing at.
    Memo {
        stored: &'m StoredPatch,
        boundary: Vec<u32>,
    },
}

impl Placement<'_> {
    /// **Each triangle's corners as shared mesh ids**, `None` for a point
    /// of the patch's own (`crate::join::census`).
    pub(crate) fn corners(&self) -> Vec<[Option<u32>; 3]> {
        match self {
            Self::Lane(patch) => patch
                .triangles
                .iter()
                .map(|t| t.map(PatchVertex::shared))
                .collect(),
            Self::Memo { stored, boundary } => stored
                .triangles
                .iter()
                .map(|t| {
                    t.map(|v| match v {
                        StoredVertex::Boundary(i) => Some(boundary[i as usize]),
                        StoredVertex::Local(_) => None,
                    })
                })
                .collect(),
        }
    }

    /// The placement with each shared corner `id` named `renamed[id]`
    /// (`crate::tessellate`'s second chord pass, which mints the shared
    /// ids again).
    ///
    /// # Panics
    ///
    /// Where a corner names an id `renamed` holds no new name for: the
    /// face holds a chord point the second pass moved, so it is meshed
    /// again and never renamed.
    pub(crate) fn renamed(self, renamed: &[u32]) -> Self {
        let name = |id: u32| {
            let new = renamed[id as usize];
            assert!(
                new != u32::MAX,
                "shared id {id} was moved by the second chord pass"
            );
            new
        };
        match self {
            Self::Lane(patch) => Self::Lane(Patch {
                interior: patch.interior,
                triangles: patch
                    .triangles
                    .into_iter()
                    .map(|t| {
                        t.map(|v| match v {
                            PatchVertex::Shared(id) => PatchVertex::Shared(name(id)),
                            local @ PatchVertex::Local(_) => local,
                        })
                    })
                    .collect(),
                splits: patch.splits,
            }),
            Self::Memo { stored, boundary } => Self::Memo {
                stored,
                boundary: boundary.into_iter().map(name).collect(),
            },
        }
    }

    /// This face's triangles, as mesh ids, with its interior points
    /// appended to `positions` — the one allocation either arm makes —
    /// and, where `split`, its notes for the join's split: moved out of a
    /// lane's patch, copied out of a memo entry, which keeps its own.
    pub(crate) fn place(
        self,
        positions: &mut Vec<Point3<f64>>,
        split: bool,
    ) -> (Vec<[u32; 3]>, Option<crate::join::Splits>) {
        match self {
            Self::Lane(mut patch) => {
                let splits = split.then(|| core::mem::take(&mut patch.splits));
                (patch.place(positions), splits)
            }
            Self::Memo { stored, boundary } => (
                stored.place(&boundary, positions),
                split.then(|| stored.splits.clone()),
            ),
        }
    }
}

/// What the arena-order fold still owes the memo for one face
/// ([`PatchMemo::record`]).
pub(crate) struct FaceMemo {
    digest: PatchDigest,
    outcome: Outcome,
}

/// Where the face landed in the memo, decided in the map.
enum Outcome {
    /// The memo held it; the fold counts a hit, re-stamps the entry
    /// whose key these bytes are, and reports `id` — the entry the map
    /// read, whose key bytes these are.
    Hit { key: Vec<u8>, id: StoredPatchId },
    /// It missed; the fold counts a miss and inserts `stored`, which is
    /// `None` for the key-completeness defect [`PatchMemo::record`]
    /// names.
    Miss {
        key: Vec<u8>,
        stored: Option<StoredPatch>,
    },
    /// It missed and its lane then refused: the miss is counted and
    /// nothing is stored.
    Refused,
}

/// One corner of a stored patch: a boundary point by its index in the
/// face's boundary id sequence, or an interior point by its index in
/// the patch's own interior — neither a mesh id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StoredVertex {
    Boundary(u32),
    Local(u32),
}

/// A patch with its shared corners renamed to boundary positions, so
/// it can be placed in a mesh whose ids differ from the one it was
/// computed in.
pub(crate) struct StoredPatch {
    interior: Vec<Point3<f64>>,
    triangles: Vec<[StoredVertex; 3]>,
    /// The patch's splits (`crate::join`): a function of the face, as the
    /// rest of the patch is.
    splits: crate::join::Splits,
}

impl StoredPatch {
    /// `None` if the patch names a shared id that is not in `boundary`.
    fn store(patch: &Patch, boundary: &[u32]) -> Option<Self> {
        let mut index: HashMap<u32, u32> = HashMap::with_capacity(boundary.len());
        for (i, &id) in boundary.iter().enumerate() {
            #[allow(clippy::cast_possible_truncation)]
            index.entry(id).or_insert(i as u32);
        }
        let mut triangles = Vec::with_capacity(patch.triangles.len());
        for t in &patch.triangles {
            let mut out = [StoredVertex::Local(0); 3];
            for (k, v) in t.iter().enumerate() {
                out[k] = match *v {
                    PatchVertex::Shared(id) => StoredVertex::Boundary(*index.get(&id)?),
                    PatchVertex::Local(i) => StoredVertex::Local(i),
                };
            }
            triangles.push(out);
        }
        Some(Self {
            interior: patch.interior.clone(),
            triangles,
            splits: patch.splits.clone(),
        })
    }

    /// Places the stored patch in the mesh: its interior appended to
    /// `positions`, its triangles returned as mesh ids, with `boundary`
    /// naming the shared corners in this tessellation's ids.
    ///
    /// **`&self`, and one allocation.** This is [`Patch::place`]'s
    /// counterpart for a memo hit, and the reason there is no
    /// `restore`: rebuilding a `Patch` first cost an interior clone and
    /// a triangle vector that the very next step renumbered and
    /// dropped — and under the per-face parallel map those two `Vec`s
    /// were allocated on a worker and freed on the caller. Renaming
    /// straight into mesh ids does the same work once
    /// (`work/perf/parallel-map-costs-a-fixed-price-on-a-cheap-body.md`).
    fn place(&self, boundary: &[u32], positions: &mut Vec<Point3<f64>>) -> Vec<[u32; 3]> {
        #[allow(clippy::cast_possible_truncation)]
        let base = positions.len() as u32;
        positions.extend_from_slice(&self.interior);
        self.triangles
            .iter()
            .map(|t| {
                t.map(|v| match v {
                    StoredVertex::Boundary(i) => boundary[i as usize],
                    StoredVertex::Local(i) => base + i,
                })
            })
            .collect()
    }
}

/// One edge of a face's boundary walk, as the lanes read it.
#[derive(Clone, Debug)]
pub(crate) struct EdgeInputs {
    /// Whether the walk traverses the edge `he_plus`-forward.
    pub(crate) forward: bool,
    /// The certified carrier and its parameter interval.
    pub(crate) carrier: Curve3<f64>,
    pub(crate) params: (f64, f64),
    /// The edge's chord-point mesh ids, `he_plus`-forward — folded only
    /// as an identity relabeling, never as ids.
    pub(crate) ids: Vec<u32>,
    /// The chord points, in the same order.
    pub(crate) positions: Vec<Point3<f64>>,
    /// The chord parameters, in the same order (the chart lane's
    /// pcurve schedule).
    pub(crate) chord_params: Vec<f64>,
    /// The half-edge's stored pcurve, if any (the chart lane's).
    pub(crate) pcurve: Option<geom_brep::LiftedImage<f64>>,
}

/// Everything a face's lane reads — the memo key, as a value. The
/// module docs list which lane reads which field.
#[derive(Clone, Debug)]
pub(crate) struct FaceInputs {
    pub(crate) lane: Lane,
    pub(crate) chordal: f64,
    /// The run's ε band's bits ([`Eps::digest`]): folded, never compared.
    pub(crate) eps: u64,
    pub(crate) k: f64,
    pub(crate) surface: Surface<f64>,
    pub(crate) sense: geom_brep::FaceSense,
    /// Outer loop first, then rings in face order; each in walk order. A
    /// lone-vertex ring is a loop with no edges.
    pub(crate) loops: Vec<Vec<EdgeInputs>>,
    /// The chart lane's reading of the face's run's division
    /// (`crate::division`), `None` for a face in no run: every line of the
    /// run, a superset of the columns its window lays.
    pub(crate) division: Option<DivisionInputs>,
}

/// What a face of a run reads of its division, without an arena key:
/// whether it reads the clearance's means, the step, the merge distance,
/// its chart's map, the run's lines, and the lines each rim of its walk
/// takes a chord point at, in walk order.
#[derive(Clone, Debug)]
pub(crate) struct DivisionInputs {
    pub(crate) means: bool,
    pub(crate) step: f64,
    pub(crate) merge: f64,
    pub(crate) map: (f64, f64),
    pub(crate) lines: Vec<crate::division::LineInputs>,
    pub(crate) carried: Vec<Vec<usize>>,
}

impl FaceInputs {
    /// Read the face's inputs off the body, the chord pass and, on the
    /// chart lane, the face's `domain` (`trimmed::face_domain`, `None` on
    /// the other lanes). Refuses exactly where the lanes refuse on the same
    /// reads (a missing entity, a null-scaffold edge); a lone-vertex ring,
    /// which one lane reads past and another refuses, is folded instead.
    ///
    /// This clones every carrier, pcurve and chord position list of
    /// the face, hit or miss, once per picture: the memo's whole cost
    /// on a face it cannot answer, measured at about 2 % of a ring
    /// document's tessellation (the PR's table). A borrowing form
    /// would save the copies at the price of a lifetime on the key.
    #[allow(clippy::too_many_arguments)] // one parameter per named input the lanes take
    pub(crate) fn gather(
        body: &Body<f64>,
        fk: FaceKey,
        lane: Lane,
        surface: &Surface<f64>,
        chords: &ChordPass,
        positions: &[Point3<f64>],
        chordal: f64,
        tol: Tol,
        domain: Option<&topo::pcurves::FaceLift<f64>>,
        division: Option<(&crate::division::FaceDivision, crate::trimmed::Means)>,
    ) -> Result<Self, TessellateError> {
        let face = body
            .face(fk)
            .ok_or(TessellateError::MissingEntity { what: "face" })?;
        let mut carried = Vec::new();
        let mut loops = Vec::new();
        // Each half-edge's image where the chart lane reads it: the
        // face's domain (`trimmed::face_domain`), the one value the lane
        // reads, every loop. A moved ring's image is read afresh from its
        // stored row in the new gauge, so it is not a function of the
        // ring's own lift bit for bit, and the key folds the image the lane
        // reads. The other lanes read no image, so there is none.
        let mut lifted: HashMap<topo::HalfEdgeKey, geom_brep::LiftedImage<f64>> = domain
            .map(|lift| {
                crate::trimmed::every_loop(lift)
                    .flat_map(|l| l.rows().iter())
                    .map(|row| (row.half_edge, row.image.clone()))
                    .collect()
            })
            .unwrap_or_default();
        for (lk, _, _) in face.loops() {
            let walk = loop_half_edges(body, lk, fk)?;
            let mut edges = Vec::with_capacity(walk.len());
            for (hek, ek, forward) in walk {
                if let Some((d, _)) = division {
                    carried.push(d.carried.get(&ek).cloned().unwrap_or_default());
                }
                let curve = crate::boundary::edge_curve(body, ek)?;
                let ids = chords
                    .ids
                    .get(&ek)
                    .ok_or(TessellateError::MissingEntity {
                        what: "edge chords",
                    })?
                    .clone();
                let chord_params = chords
                    .params
                    .get(&ek)
                    .ok_or(TessellateError::MissingEntity {
                        what: "edge chord parameters",
                    })?
                    .clone();
                edges.push(EdgeInputs {
                    forward,
                    carrier: curve.carrier().clone(),
                    params: curve.params(),
                    positions: ids.iter().map(|&id| positions[id as usize]).collect(),
                    ids,
                    chord_params,
                    pcurve: lifted.remove(&hek),
                });
            }
            loops.push(edges);
        }
        let ambient = tol.get();
        Ok(Self {
            lane,
            chordal,
            // eps-read: digest — the band's bits in the memo key, so a
            // tolerance change misses every memoised face
            eps: Eps::at(tol).digest(),
            k: ambient.k,
            surface: surface.clone(),
            sense: face.sense(),
            loops,
            division: division.map(|(d, means)| DivisionInputs {
                means: means == crate::trimmed::Means::Read,
                step: d.step,
                merge: d.merge,
                map: d.map(),
                lines: d.line_inputs(fk),
                carried,
            }),
        })
    }

    /// **THE face's boundary walk**, and the single definition of "in
    /// walk order": the outer loop then the rings, each announced with
    /// its edge count and followed by its edges, each edge carrying its
    /// chord slots `he_plus`-forward.
    ///
    /// [`FaceInputs::key`] folds it and [`FaceInputs::boundary_ids`]
    /// collects it, and that is the point: the n-th chord slot of the
    /// id sequence is the n-th chord slot the key folds a position for,
    /// by construction rather than by two walks agreeing. The proof
    /// [`StoredPatchId`] carries — byte-equal keys mean bit-identical
    /// placed corners — rests on exactly that, so it is one iterator
    /// and not two.
    pub(crate) fn walk(&self) -> impl Iterator<Item = Step<'_>> {
        self.loops
            .iter()
            .flat_map(|lp| core::iter::once(Step::Loop(lp.len())).chain(lp.iter().map(Step::Edge)))
    }

    /// The face's boundary id sequence, off [`FaceInputs::walk`]. The
    /// stored patch's shared corners are indices into this.
    pub(crate) fn boundary_ids(&self) -> Vec<u32> {
        let mut ids = Vec::new();
        for step in self.walk() {
            if let Step::Edge(e) = step {
                ids.extend(e.ids.iter().copied());
            }
        }
        ids
    }

    /// The key bytes: the module docs' list, per lane.
    pub(crate) fn key(&self) -> Vec<u8> {
        let mut w = KeyWriter::default();
        w.tag(b"pncad-patch-key-1");
        w.u8(match self.lane {
            Lane::Planar => 0,
            Lane::Trimmed => 2,
        });
        w.f64(self.chordal);
        w.u64(self.eps);
        w.f64(self.k);
        let trimmed = self.lane == Lane::Trimmed;
        // The dispatch reads the surface's kind on every lane; the chart
        // lane reads its fields.
        w.surface_kind(&self.surface);
        if trimmed {
            w.surface(&self.surface);
        }
        // The chart lane reads the sense for its polygon's orientation
        // check (`trimmed::trim_orientation`) and its outward normal.
        if trimmed {
            w.bool(self.sense.same_sense());
        }
        // The identity relabeling over the whole face's sequence.
        let mut label: HashMap<u32, u32> = HashMap::new();
        w.len(self.loops.len());
        // The SAME walk `boundary_ids` collects, so the positions
        // folded here sit at the slots those ids sit at.
        for step in self.walk() {
            match step {
                Step::Loop(edges) => w.len(edges),
                Step::Edge(e) => {
                    w.bool(e.forward);
                    w.curve3(&e.carrier);
                    w.f64(e.params.0);
                    w.f64(e.params.1);
                    w.len(e.ids.len());
                    for &id in &e.ids {
                        #[allow(clippy::cast_possible_truncation)]
                        let next = label.len() as u32;
                        w.u32(*label.entry(id).or_insert(next));
                    }
                    w.len(e.positions.len());
                    for p in &e.positions {
                        w.p3(*p);
                    }
                    if trimmed {
                        w.len(e.chord_params.len());
                        for &t in &e.chord_params {
                            w.f64(t);
                        }
                        match &e.pcurve {
                            None => w.u8(0),
                            Some(geom_brep::LiftedImage::Placed(p)) => {
                                w.u8(1);
                                w.pcurve(p);
                            }
                            Some(geom_brep::LiftedImage::Beside { stored, by }) => {
                                w.u8(2);
                                w.pcurve(stored);
                                w.f64(by.x);
                                w.f64(by.y);
                            }
                        }
                    }
                }
            }
        }
        // The chart lane's columns and the clearance's means read the
        // run's division.
        match &self.division {
            None => w.u8(0),
            Some(d) => {
                w.u8(1);
                w.bool(d.means);
                w.f64(d.step);
                w.f64(d.merge);
                w.f64(d.map.0);
                w.f64(d.map.1);
                w.len(d.lines.len());
                for l in &d.lines {
                    w.f64(l.theta);
                    match l.here {
                        None => w.u8(0),
                        Some(u) => {
                            w.u8(1);
                            w.f64(u);
                        }
                    }
                    w.bool(l.point);
                    w.bool(l.declinable);
                }
                w.len(d.carried.len());
                for lines in &d.carried {
                    w.len(lines.len());
                    for &l in lines {
                        w.len(l);
                    }
                }
            }
        }
        w.0
    }
}

/// One step of a face's boundary walk ([`FaceInputs::walk`]).
pub(crate) enum Step<'a> {
    /// A loop begins, with this many edges.
    Loop(usize),
    /// The next edge of the loop in progress.
    Edge(&'a EdgeInputs),
}

/// Bytes of a key: every scalar by bit pattern, every sequence
/// length-prefixed, every variant tagged.
#[derive(Default)]
struct KeyWriter(Vec<u8>);

impl KeyWriter {
    fn tag(&mut self, s: &[u8]) {
        self.len(s.len());
        self.0.extend_from_slice(s);
    }

    fn u8(&mut self, x: u8) {
        self.0.push(x);
    }

    fn bool(&mut self, x: bool) {
        self.u8(u8::from(x));
    }

    fn u32(&mut self, x: u32) {
        self.0.extend_from_slice(&x.to_le_bytes());
    }

    fn u64(&mut self, x: u64) {
        self.0.extend_from_slice(&x.to_le_bytes());
    }

    fn len(&mut self, n: usize) {
        self.u64(n as u64);
    }

    fn f64(&mut self, x: f64) {
        self.u64(x.to_bits());
    }

    fn p3(&mut self, p: Point3<f64>) {
        self.f64(p.x);
        self.f64(p.y);
        self.f64(p.z);
    }

    fn v3(&mut self, v: Vec3<f64>) {
        self.f64(v.x);
        self.f64(v.y);
        self.f64(v.z);
    }

    fn p2(&mut self, p: Point2<f64>) {
        self.f64(p.x);
        self.f64(p.y);
    }

    fn v2(&mut self, v: Vec2<f64>) {
        self.f64(v.x);
        self.f64(v.y);
    }

    fn knots(&mut self, k: &KnotVector) {
        self.len(k.degree());
        self.len(k.knots().len());
        for &t in k.knots() {
            self.f64(t);
        }
    }

    fn weights(&mut self, w: &[f64]) {
        self.len(w.len());
        for &x in w {
            self.f64(x);
        }
    }

    fn nurbs3(&mut self, c: &NurbsCurve3<f64>) {
        self.knots(c.knots_f64_interim());
        self.len(c.control().len());
        for &p in c.control() {
            self.p3(p);
        }
        self.weights(c.weights());
    }

    fn nurbs2(&mut self, c: &NurbsCurve2<f64>) {
        self.knots(c.knots_f64_interim());
        self.len(c.control().len());
        for &p in c.control() {
            self.p2(p);
        }
        self.weights(c.weights());
    }

    fn nurbs_surface(&mut self, s: &NurbsSurface<f64>) {
        self.knots(s.knots_u_f64_interim());
        self.knots(s.knots_v_f64_interim());
        self.len(s.control().len());
        for &p in s.control() {
            self.p3(p);
        }
        self.weights(s.weights());
    }

    fn surface_kind(&mut self, s: &Surface<f64>) {
        self.u8(match s {
            Surface::Plane { .. } => 0,
            Surface::Cylinder { .. } => 1,
            Surface::Cone(_) => 2,
            Surface::Sphere { .. } => 3,
            Surface::Torus { .. } => 4,
            Surface::Nurbs(_) => 5,
            Surface::Approx(_) => 6,
            Surface::Spindle { .. } => 7,
            Surface::Spheroid { .. } => 8,
            Surface::EllipticCylinder { .. } => 9,
        });
    }

    /// The surface's fields, through [`Surface::data`], whose
    /// exhaustive walk makes a new field a datum of the key rather than
    /// a silent gap in it.
    fn surface(&mut self, s: &Surface<f64>) {
        self.surface_kind(s);
        match s.data() {
            SurfaceData::Nurbs(n) => self.nurbs_surface(n),
            // The lane meshes the fit, and reads a screw's description for
            // the cells and the chart that it is laid by
            // (`crate::nurbs_cert`). No other description is read, nor the
            // window, nor the certificate, which the two of them determine.
            SurfaceData::Approx(a) => {
                self.nurbs_surface(a.fit());
                match a.screw() {
                    None => self.u8(0),
                    Some(s) => {
                        self.u8(1);
                        self.screw(s);
                    }
                }
            }
            SurfaceData::Analytic(data) => {
                for (_, value) in data {
                    self.datum(value);
                }
            }
        }
    }

    /// A wall's screw: every number of it, by a pattern that names each
    /// field, so a new one is no silent gap in the key.
    fn screw(&mut self, s: &SweptByScrew<f64>) {
        let SweptByScrew {
            screw: Screw { frame, climb },
            curve,
            span,
            rise,
        } = s;
        self.p3(frame.origin());
        self.v3(frame.axis());
        self.v3(frame.u_ref());
        self.f64(*climb);
        self.curve3(curve);
        self.f64(span.0);
        self.f64(span.1);
        self.f64(*rise);
    }

    fn curve3_kind(&mut self, c: &Curve3<f64>) {
        self.u8(match c {
            Curve3::Line(_) => 0,
            Curve3::Circle(..) => 1,
            Curve3::Ellipse(..) => 2,
            Curve3::Nurbs(_) => 3,
            Curve3::Spiric { .. } => 4,
            Curve3::Periodic(_) => 5,
        });
    }

    /// The carrier's fields, through [`Curve3::data`], as
    /// [`Self::surface`] reads a surface's.
    fn curve3(&mut self, c: &Curve3<f64>) {
        self.curve3_kind(c);
        match c.data() {
            CurveData::Nurbs(n) => self.nurbs3(n),
            // The base opening and the sense state the loop.
            CurveData::Periodic(p) => {
                self.nurbs3(p.whole_loop());
                self.datum(geom::DatumValue::Scalar(p.base_span().0));
            }
            // An ellipse stores one point, its centre or its anchor, and
            // the two read as one value: the datum's name parts them.
            CurveData::Analytic(data) => {
                for (datum, value) in data {
                    if datum == geom::CurveDatum::Anchor {
                        self.tag(datum.name().as_bytes());
                    }
                    self.datum(value);
                }
            }
        }
    }

    fn datum(&mut self, value: DatumValue<f64>) {
        match value {
            DatumValue::Point(p) => self.p3(p),
            DatumValue::Direction(v) => self.v3(v),
            DatumValue::Scalar(x) | DatumValue::Held(x) => self.f64(x),
        }
    }

    /// A chart image's channel, kind first: an angle's phase and
    /// windings, a free channel's four coefficients, a conic's height
    /// by its jet at the parameter zero (the first-degree function it
    /// names). An angle winding once and a free channel of slope 1 are
    /// different rows, so they key apart.
    fn channel(&mut self, channel: Channel<f64>) {
        match channel {
            Channel::Angle { phase, winding } => {
                self.u8(0);
                self.f64(phase);
                for byte in winding.to_le_bytes() {
                    self.u8(byte);
                }
            }
            Channel::Free { c, a, b, l } => {
                self.u8(1);
                for x in [c, a, b, l] {
                    self.f64(x);
                }
            }
            Channel::Along(f) => {
                self.u8(2);
                for d in &f.jet_at(0.0)[..3] {
                    self.f64(d.value);
                }
            }
        }
    }

    fn pcurve(&mut self, p: &Pcurve<f64>) {
        match p {
            Pcurve::Harmonic { u, v } => {
                // Channel by channel (`channel`).
                self.u8(0);
                for channel in [*u, *v] {
                    self.channel(channel);
                }
            }
            Pcurve::Fitted(_) => {
                self.u8(1);
                if let Some(c) = p.net() {
                    self.nurbs2(c);
                }
            }
            Pcurve::General(c) => {
                self.u8(2);
                self.nurbs2(c);
            }
            // An iso image is keyed as the straight chart segment it is:
            // its chart point at the origin of its map and its velocity
            // (an arc rim's whole displacement).
            Pcurve::IsoLine { line, at0, rate } => {
                self.u8(3);
                self.p2(line.point(*at0));
                self.v2(line.vector(*rate));
            }
            Pcurve::IsoArc {
                line,
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
            } => {
                self.u8(4);
                self.p2(line.point(*g0));
                self.v2(line.vector(*gd));
                self.f64(*t0);
                self.f64(*angle);
                self.knots(breaks);
                self.len(ends.len());
                for &e in ends {
                    self.f64(e);
                }
            }
            Pcurve::Spiric {
                major,
                minor,
                offset,
                image,
            } => {
                self.u8(5);
                self.f64(*major);
                self.f64(*minor);
                self.f64(*offset);
                // The image kind is a second tag byte, so the two
                // chart images of one carrier never key alike.
                match image {
                    SpiricImage::Cap { p0, pm, pa } => {
                        self.u8(0);
                        self.p2(*p0);
                        self.v2(*pm);
                        self.v2(*pa);
                    }
                    SpiricImage::Wall {
                        u0,
                        v0,
                        sense,
                        torus,
                    } => {
                        self.u8(1);
                        self.f64(*u0);
                        self.f64(*v0);
                        self.f64(*sense);
                        self.u8(match torus {
                            WallTorus::Own => 0,
                            WallTorus::Mirror => 1,
                        });
                    }
                }
            }
            Pcurve::FocalSection(FocalImage {
                u0,
                t0,
                second,
                beta,
                sense,
            }) => {
                self.u8(6);
                for x in [u0, t0, beta, sense] {
                    self.f64(*x);
                }
                // The second channel as the harmonic image keys one.
                self.channel(*second);
            }
            Pcurve::Projected(image) => {
                self.u8(7);
                // The chart tag and its scalars, a second tag byte so two
                // charts' images of one carrier never key alike.
                match *image.chart() {
                    ProjectedChart::Plane => self.u8(0),
                    ProjectedChart::Cylinder => self.u8(1),
                    ProjectedChart::Cone {
                        sin,
                        cos,
                        radius,
                        nappe,
                    } => {
                        self.u8(2);
                        self.f64(sin);
                        self.f64(cos);
                        self.f64(radius);
                        self.u8(match nappe {
                            geom_brep::Nappe::Opening => 0,
                            geom_brep::Nappe::Mirror => 1,
                        });
                    }
                    ProjectedChart::Sphere => self.u8(3),
                    ProjectedChart::Torus { major } => {
                        self.u8(4);
                        self.f64(major);
                    }
                    ProjectedChart::Spheroid { unstretch } => {
                        self.u8(5);
                        self.f64(unstretch);
                    }
                }
                match image.carrier() {
                    FramedCarrier::Net(net) => {
                        self.u8(0);
                        self.nurbs3(net);
                    }
                    FramedCarrier::Conic {
                        centre,
                        a,
                        b,
                        origin,
                        span,
                    } => {
                        self.u8(1);
                        for v in [centre, a, b] {
                            self.f64(v.x);
                            self.f64(v.y);
                            self.f64(v.z);
                        }
                        self.f64(*origin);
                        self.f64(*span);
                    }
                    FramedCarrier::Line {
                        point,
                        dir,
                        origin,
                        span,
                    } => {
                        self.u8(2);
                        for v in [point, dir] {
                            self.f64(v.x);
                            self.f64(v.y);
                            self.f64(v.z);
                        }
                        self.f64(*origin);
                        self.f64(*span);
                    }
                }
                self.knots(image.breaks());
                for quarters in [image.azimuth(), image.tube()] {
                    self.len(quarters.len());
                    for &q in quarters {
                        self.f64(f64::from(q.0));
                    }
                }
                let (u_off, v_off, v_sign) = image.deck();
                for x in [u_off, v_off, v_sign] {
                    self.f64(x);
                }
                match image.pole() {
                    None => self.u8(0),
                    Some(pole) => {
                        self.u8(if pole.leaves() { 1 } else { 2 });
                        self.f64(pole.at());
                    }
                }
                // The ends a net reads on a cone's apex or a sphere's pole:
                // its azimuth there is the end span's reduced radial's.
                let ends = image.net_singular_ends();
                self.u8(u8::from(ends.start) | (u8::from(ends.end) << 1));
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    //! The key's read list, per lane, as a table: for each input, does
    //! changing it — and nothing else — change the key? The body-level
    //! differential (`tests/patch_memo.rs`) drives the same question
    //! through the body's doors for the inputs a door can change; this
    //! is the whole list, including the inputs no door can isolate.

    use super::*;

    fn p(x: f64) -> Point3<f64> {
        Point3::new(x, 2.0 * x, -x)
    }

    fn edge(seed: f64, ids: [u32; 3]) -> EdgeInputs {
        EdgeInputs {
            forward: true,
            carrier: Curve3::line(
                p(seed),
                geom_core::UnitVec3::along(Vec3::new(1.0, 0.0, seed)),
            ),
            params: (0.0, 1.0),
            ids: ids.to_vec(),
            positions: ids.iter().map(|&i| p(f64::from(i))).collect(),
            chord_params: vec![0.0, 0.5, 1.0],
            pcurve: Some(geom_brep::LiftedImage::Placed(Pcurve::IsoLine {
                line: geom_brep::ChartLine::column(seed),
                at0: 0.0,
                rate: 1.0,
            })),
        }
    }

    fn sample(lane: Lane) -> FaceInputs {
        FaceInputs {
            lane,
            chordal: 0.05,
            eps: Eps::exactly(1e-9).digest(),
            k: 10.0,
            surface: Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            sense: geom_brep::FaceSense::ALONG,
            loops: vec![vec![edge(1.0, [10, 11, 12]), edge(2.0, [12, 13, 10])]],
            division: None,
        }
    }

    /// **The key holds the face's reading of its run's division, each
    /// field of it** (`crate::division`): the columns the chart lane lays
    /// and the clearance's means read it, and a neighbour's rim moves it
    /// without moving any chord of this face. Each field changed singly,
    /// a line a neighbour's rim brings among them, moves the key; the face
    /// in no run keys apart from each.
    #[test]
    fn the_key_holds_each_field_of_the_faces_division() {
        let line = |theta: f64, here: Option<f64>, point: bool| crate::division::LineInputs {
            theta,
            here,
            point,
            declinable: point,
        };
        let divided = DivisionInputs {
            means: true,
            step: std::f64::consts::FRAC_PI_4,
            merge: 7.5e-7,
            map: (1.0, 0.25),
            lines: vec![
                line(0.0, None, true),
                line(0.4, Some(0.65), false),
                line(0.785, None, true),
            ],
            carried: vec![vec![0, 2], vec![]],
        };
        let mut base = sample(Lane::Trimmed);
        base.division = Some(divided.clone());
        let key = base.key();
        let mut none = sample(Lane::Trimmed);
        none.division = None;
        let mut keys = vec![("no run", none.key())];
        type Change<'a> = Box<dyn Fn(&mut DivisionInputs) + 'a>;
        let mutations: Vec<(&str, Change<'_>)> = vec![
            ("the means", Box::new(|d| d.means = false)),
            ("the step", Box::new(|d| d.step *= 0.5)),
            ("the merge", Box::new(|d| d.merge *= 2.0)),
            ("the map's sign", Box::new(|d| d.map.0 = -1.0)),
            ("the map's offset", Box::new(|d| d.map.1 += 1e-12)),
            (
                "a neighbour rim's end",
                Box::new(|d| d.lines[1].theta += 1e-12),
            ),
            ("a line read here", Box::new(|d| d.lines[1].here = None)),
            ("a line's kind", Box::new(|d| d.lines[1].point = true)),
            (
                "a point's decline",
                Box::new(|d| d.lines[0].declinable = false),
            ),
            (
                "a line more",
                Box::new(|d| d.lines.push(line(1.5, None, true))),
            ),
            (
                "a rim's lines",
                Box::new(|d| d.carried[0].pop().map(|_| ()).unwrap_or(())),
            ),
        ];
        for (what, change) in &mutations {
            let mut moved = sample(Lane::Trimmed);
            let mut d = divided.clone();
            change(&mut d);
            moved.division = Some(d);
            keys.push((what, moved.key()));
        }
        for (what, k) in &keys {
            assert_ne!(*k, key, "{what} moves the key");
        }
    }

    /// **Every carrier kind writes its own tag byte.** Two kinds sharing
    /// a tag would let a spiric-bounded face and a spline-bounded one
    /// of the same field bytes fold to one key; the tag is the first
    /// byte `curve3` writes, so the five kinds' tags are read off the
    /// writer directly and asserted pairwise distinct.
    #[test]
    fn every_carrier_kind_writes_a_distinct_tag() {
        let frame = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let kinds: [(&str, Curve3<f64>); 5] = [
            (
                "line",
                Curve3::line(frame.0, geom_core::UnitVec3::along(frame.1)),
            ),
            (
                "circle",
                Curve3::circle(frame.0, frame.1, geom_core::Size::fixture(1.0), frame.2),
            ),
            (
                "ellipse",
                Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(frame.0, frame.1, frame.2),
                    geom_core::Size::fixture(2.0),
                    geom_core::Size::fixture(1.0),
                )),
            ),
            (
                "spiric",
                Curve3::Spiric {
                    frame: geom::Frame::new(frame.0, frame.1, frame.2),
                    ring: geom::RingTorus::fixture(1.2, 0.225, geom_core::Tol::witness()),
                    offset: 0.05,
                },
            ),
            ("nurbs", geom::test_support::poisoned_nurbs_segment()),
        ];
        let tags: Vec<(&str, u8)> = kinds
            .iter()
            .map(|(name, c)| {
                let mut w = KeyWriter::default();
                w.curve3(c);
                (*name, w.0[0])
            })
            .collect();
        for (i, a) in tags.iter().enumerate() {
            for b in &tags[i + 1..] {
                assert_ne!(a.1, b.1, "{} and {} share the tag byte {}", a.0, b.0, a.1);
            }
        }
    }

    /// `(what moved, the move, misses on [planar, chart])`.
    type Row = (&'static str, fn(&mut FaceInputs), [bool; 2]);

    const ROWS: &[Row] = &[
        ("δ", |f| f.chordal *= 2.0, [true, true]),
        ("ε", |f| f.eps = Eps::exactly(2e-9).digest(), [true, true]),
        ("k", |f| f.k += 1.0, [true, true]),
        (
            "the surface's kind",
            |f| {
                f.surface = Surface::Sphere {
                    frame: geom::Frame::new(
                        Point3::origin(),
                        Vec3::new(0.0, 0.0, 1.0),
                        Vec3::new(1.0, 0.0, 0.0),
                    ),
                    radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                }
            },
            [true, true],
        ),
        (
            "a surface parameter",
            |f| {
                if let Surface::Cylinder { radius, .. } = &mut f.surface {
                    *radius = geom::Radius::fixture(radius.get() * 2.0, geom_core::Tol::witness());
                }
            },
            [false, true],
        ),
        ("the face's sense", |f| f.sense = !f.sense, [false, true]),
        (
            "an edge's direction",
            |f| f.loops[0][1].forward = false,
            [true, true],
        ),
        (
            "an edge's carrier",
            |f| {
                f.loops[0][1].carrier =
                    Curve3::line(p(9.0), geom_core::UnitVec3::along(Vec3::new(1.0, 0.0, 2.0)))
            },
            [true, true],
        ),
        (
            "an edge's parameter interval",
            |f| f.loops[0][1].params = (0.0, 2.0),
            [true, true],
        ),
        (
            "the chord ids, renumbered one-to-one",
            |f| {
                for e in &mut f.loops[0] {
                    for id in &mut e.ids {
                        *id += 100;
                    }
                }
            },
            [false, false],
        ),
        (
            "the chord ids' identity structure",
            |f| f.loops[0][1].ids = vec![12, 13, 14],
            [true, true],
        ),
        (
            "a chord position",
            |f| f.loops[0][1].positions[1] = p(-7.0),
            [true, true],
        ),
        (
            "a chord parameter",
            |f| f.loops[0][1].chord_params[1] = 0.25,
            [false, true],
        ),
        (
            "a pcurve",
            |f| {
                f.loops[0][1].pcurve = Some(geom_brep::LiftedImage::Placed(Pcurve::IsoLine {
                    line: geom_brep::ChartLine::column(3.0),
                    at0: 0.0,
                    rate: 1.0,
                }))
            },
            [false, true],
        ),
        (
            "a pcurve's presence",
            |f| f.loops[0][1].pcurve = None,
            [false, true],
        ),
    ];

    /// **A patch names the entry its placed corners are, and a patch the
    /// join split names none** (`PatchKeys::unstore`): what a consumer
    /// caching against the entry (the pick index's tables) reads. The rod
    /// sliver (`trimmed::tests::a_rod_sliver`), whose cylinder face and the
    /// plane face across each make sides of one arc, through one memo in
    /// two pictures (a miss, then hits): every patch reported under an entry
    /// has that entry's triangles, and every split one, which has two more
    /// per split, reports none.
    #[test]
    fn a_patch_split_where_the_patches_join_names_no_entry() {
        let body = crate::trimmed::tests::a_rod_sliver();
        let mut memo = PatchMemo::new();
        for picture in ["a miss", "hits"] {
            let t = crate::tessellate_with(&body, 2e-2, Tol::witness(), &mut memo)
                .unwrap_or_else(|e| panic!("{picture}: meshes, got {e:?}"));
            let mut split = 0;
            for (i, p) in t.mesh.patches.iter().enumerate() {
                let entry = &memo.entries[&t.keys.get(i).expect("a row per face")];
                let placed = p.triangles.len();
                if placed == entry.patch.triangles.len() {
                    assert_eq!(
                        t.keys.stored(i),
                        Some(entry.id),
                        "{picture}: patch {i} as stored"
                    );
                } else {
                    split += 1;
                    assert_eq!(
                        t.keys.stored(i),
                        None,
                        "{picture}: patch {i}, split, names no entry"
                    );
                }
            }
            assert!(
                split >= 2,
                "{picture}: the join split both faces of the arc, {split}"
            );
            memo.end_picture();
        }
    }

    #[test]
    fn each_input_moves_the_key_of_exactly_the_lanes_that_read_it() {
        for (what, moved, expect) in ROWS {
            for (i, lane) in [Lane::Planar, Lane::Trimmed].into_iter().enumerate() {
                let base = sample(lane);
                let mut after = sample(lane);
                moved(&mut after);
                let missed = base.key() != after.key();
                assert_eq!(
                    missed,
                    expect[i],
                    "{what} moved: the {lane:?} lane {} miss",
                    if expect[i] { "should" } else { "should not" }
                );
            }
        }
    }

    #[test]
    fn the_key_folds_the_lane_and_a_renumbered_boundary_is_the_same_face() {
        assert_ne!(sample(Lane::Planar).key(), sample(Lane::Trimmed).key());
        let a = sample(Lane::Trimmed);
        let mut b = sample(Lane::Trimmed);
        for e in &mut b.loops[0] {
            for id in &mut e.ids {
                *id = 1000 - *id;
            }
        }
        assert_eq!(a.key(), b.key());
        assert_ne!(a.boundary_ids(), b.boundary_ids());
    }

    #[test]
    fn a_stored_patch_is_placed_against_the_new_boundary_ids() {
        let patch = Patch {
            interior: vec![p(0.5)],
            splits: crate::join::Splits::default(),
            triangles: vec![
                [
                    PatchVertex::Shared(10),
                    PatchVertex::Shared(11),
                    PatchVertex::Local(0),
                ],
                [
                    PatchVertex::Shared(12),
                    PatchVertex::Shared(10),
                    PatchVertex::Local(0),
                ],
            ],
        };
        let stored = StoredPatch::store(&patch, &[10, 11, 12, 12, 13, 10])
            .expect("every id is on the boundary");
        // Placed into an arena that already holds 30 points, so the
        // interior's base is a number the renaming has to add and not
        // one the row could pass by accident.
        let mut positions: Vec<Point3<f64>> = (0..30).map(|i| p(f64::from(i))).collect();
        let placed = stored.place(&[20, 21, 22, 22, 23, 20], &mut positions);
        assert_eq!(positions.len(), 31, "the interior point was appended");
        assert_eq!(
            positions[30].x.to_bits(),
            patch.interior[0].x.to_bits(),
            "and it is the patch's own point"
        );
        assert_eq!(
            placed,
            vec![[20, 21, 30], [22, 20, 30]],
            "boundary corners renamed through the new ids, the interior one \
             rebased on the arena it was appended to"
        );
        assert!(
            StoredPatch::store(&patch, &[10, 11]).is_none(),
            "an id off the boundary cannot be stored"
        );
    }

    #[test]
    fn a_hit_compares_the_whole_key_not_only_the_digest() {
        let mut memo = PatchMemo::new();
        let digest = PatchDigest::of(b"a");
        memo.insert(
            digest,
            b"a".to_vec(),
            StoredPatch {
                interior: Vec::new(),
                splits: crate::join::Splits::default(),
                triangles: Vec::new(),
            },
        );
        let mut keys = PatchKeys::default();
        let (_, first) = memo.stored(digest, b"a").expect("the entry just stored");
        memo.record(
            FaceMemo {
                digest,
                outcome: Outcome::Hit {
                    key: b"a".to_vec(),
                    id: first,
                },
            },
            &mut keys,
        );
        assert!(
            memo.stored(digest, b"b").is_none(),
            "same digest, other bytes: a miss"
        );
        memo.record(
            FaceMemo {
                digest,
                outcome: Outcome::Miss {
                    key: b"b".to_vec(),
                    stored: Some(StoredPatch {
                        interior: Vec::new(),
                        splits: crate::join::Splits::default(),
                        triangles: Vec::new(),
                    }),
                },
            },
            &mut keys,
        );
        assert_eq!((memo.hits(), memo.misses()), (1, 1));
        assert_eq!(keys.len(), 2, "one row per face, in the fold's order");
        // The identity is the ENTRY's, not the digest's: the face that
        // hit is reported under the entry it was placed from, and the
        // face that replaced that entry under this digest is reported
        // under a new one. A consumer keyed by the id therefore cannot
        // be handed the first face's geometry for the second.
        assert_eq!(keys.stored(0), Some(first));
        let second = keys.stored(1).expect("the replacement was stored");
        assert_ne!(
            second, first,
            "a replacement under the same digest mints a new identity"
        );
        assert_eq!(
            keys.stored_ids().collect::<Vec<_>>(),
            vec![first, second],
            "every face the memo holds an entry for, in the fold's order"
        );
        memo.end_picture();
        assert_eq!(memo.len(), 1);
        memo.end_picture();
        assert_eq!(memo.len(), 0, "unused across a picture: evicted");
    }

    /// A face whose lane refused, and one whose lane named a shared id
    /// off its own boundary, leave no entry — so they are reported
    /// with no identity, and a consumer keyed by one builds its own.
    #[test]
    fn a_face_the_memo_holds_nothing_for_is_reported_without_an_identity() {
        let mut memo = PatchMemo::new();
        let mut keys = PatchKeys::default();
        memo.record(
            FaceMemo {
                digest: PatchDigest::of(b"refused"),
                outcome: Outcome::Refused,
            },
            &mut keys,
        );
        assert_eq!(keys.len(), 1);
        assert_eq!(keys.stored(0), None);
        assert_eq!(keys.stored_ids().count(), 0);
        assert_eq!(memo.len(), 0, "a refusal stores nothing");
    }

    /// **The key reads a projected image's pole end.** The closed circle
    /// through a sphere's pole, its image read off the pole end leaving at
    /// `π` and off the one arriving at `3π`: the two reduced radials are one
    /// harmonic, so the images agree at every parameter and in every other
    /// stored field, and differ only in the end they store. The key tells
    /// them apart (red if the key drops the pole end).
    #[test]
    fn the_key_reads_a_projected_images_pole_end() {
        let pi = core::f64::consts::PI;
        let (s, c) = 0.6_f64.sin_cos();
        let circle = Curve3::circle(
            Point3::new(s * c, 0.0, c * c),
            Vec3::new(s, 0.0, c),
            geom_core::Size::fixture(s),
            Vec3::new(c, 0.0, -s),
        );
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let image = |start, end| {
            let ends = geom_brep::SingularEnds { start, end };
            geom_brep::chart_pcurve_over_ends(&circle, pi, 3.0 * pi, ends, &sphere, band).unwrap()
        };
        let (leaving, arriving) = (image(true, false), image(false, true));
        let stored = |p: &Pcurve<f64>| p.projected().and_then(|i| i.pole()).map(|e| e.leaves());
        assert_eq!(stored(&leaving), Some(true));
        assert_eq!(stored(&arriving), Some(false));
        for k in 0..=16 {
            let t = pi + 2.0 * pi * f64::from(k) / 16.0;
            let (a, b) = (leaving.eval(t), arriving.eval(t));
            assert!(
                (a - b).norm() < 1e-12,
                "t {t}: one image either way, got {a:?} and {b:?}"
            );
        }
        let key = |p: &Pcurve<f64>| {
            let mut w = KeyWriter::default();
            w.pcurve(p);
            w.0
        };
        assert_ne!(key(&leaving), key(&arriving), "the key reads the pole end");
    }

    /// **The key reads a projected image's apex ends.** A net of two spans
    /// on a cone leaving its apex, imaged with its start stated on the apex and
    /// with both ends stated: one carrier, one partition and one deck, the
    /// images differing only in the ends they read on the apex (the second
    /// reads its last span's azimuth off that span's reduced radial). The
    /// key tells them apart (red if the key drops the apex ends). The row
    /// pins the key only: the second image's end is not on the apex (the
    /// carrier ends at `(2k·sin α, 2k·sin α, 2cos α)`), a statement no mint
    /// makes, since the image derives only where every end on the apex is
    /// stated, so no pair of one carrier differing only in its apex ends
    /// has both ends real.
    #[test]
    fn the_key_reads_a_projected_images_apex_ends() {
        let (s, c) = 0.5_f64.atan().sin_cos();
        let k = core::f64::consts::FRAC_1_SQRT_2;
        let net = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap(),
            // `t·((1 − t²)·sin α, 2t·sin α, (1 + t²)·cos α)`, its radial
            // part turned by `−π/4` so every piece reads one branch.
            vec![
                Point3::origin(),
                Point3::new(k * s / 3.0, -k * s / 3.0, c / 3.0),
                Point3::new(4.0 * k * s / 3.0, 0.0, 2.0 * c / 3.0),
                Point3::new(2.0 * k * s, 2.0 * k * s, 2.0 * c),
            ],
            vec![1.0; 4],
        )
        .unwrap()
        .refine_knots(&[0.5])
        .unwrap();
        let carrier = Curve3::Nurbs(std::sync::Arc::new(net));
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture(0.5_f64),
        ));
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let image = |end| {
            let ends = geom_brep::SingularEnds { start: true, end };
            geom_brep::chart_pcurve_over_ends(&carrier, 0.0, 1.0, ends, &cone, band).unwrap()
        };
        let (leaving, both) = (image(false), image(true));
        let stated = |p: &Pcurve<f64>| p.projected().map(|i| i.net_singular_ends());
        assert_eq!(
            stated(&leaving),
            Some(geom_brep::SingularEnds {
                start: true,
                end: false
            })
        );
        assert_eq!(
            stated(&both),
            Some(geom_brep::SingularEnds {
                start: true,
                end: true
            })
        );
        let (a, b) = (
            leaving.projected().expect("projected"),
            both.projected().expect("projected"),
        );
        assert_eq!(a.breaks(), b.breaks(), "one partition");
        assert_eq!(a.azimuth(), b.azimuth(), "one set of branch centres");
        assert_eq!(a.deck(), b.deck(), "one deck");
        let key = |p: &Pcurve<f64>| {
            let mut w = KeyWriter::default();
            w.pcurve(p);
            w.0
        };
        assert_ne!(key(&leaving), key(&both), "the key reads the apex ends");
    }

    /// **Two walls of one fit that describe different screws have two keys**,
    /// since the lane lays a wall by its screw as well as by its fit: each
    /// number of the description, a little off, is another wall. *Red where*
    /// the key reads the fit alone, or leaves one of them out.
    #[test]
    fn the_surface_key_reads_the_screw_that_a_fit_describes() {
        use geom::SurfaceDescription;
        let key = |s: &Surface<f64>| {
            let mut w = KeyWriter::default();
            w.surface(s);
            w.0
        };
        let (swept, surface) = crate::nurbs_cert::tests::straight_wall(1.0e-3);
        let approx = surface.approx().unwrap();
        let of = |swept: &SweptByScrew<f64>| {
            Surface::Approx(std::sync::Arc::new(geom::ApproxSurface::new(
                geom::SurfaceSpec {
                    description: SurfaceDescription::Screw(swept.clone()),
                    fit: approx.fit().clone(),
                    window: approx.window(),
                },
            )))
        };
        let at_rest = key(&surface);
        assert_eq!(key(&of(&swept)), at_rest, "one wall, one key");
        let by = geom_core::Vec3::new(1.0e-9, 0.0, 0.0);
        let frame = swept.screw.frame;
        let other = |change: &dyn Fn(&mut SweptByScrew<f64>)| {
            let mut swept = swept.clone();
            change(&mut swept);
            key(&of(&swept))
        };
        let moved = |s: &mut SweptByScrew<f64>| {
            s.screw.frame = geom::Frame::new(frame.origin() + by, frame.axis(), frame.u_ref());
        };
        let turned = |s: &mut SweptByScrew<f64>| {
            s.screw.frame = geom::Frame::new(frame.origin(), frame.axis(), -frame.u_ref());
        };
        for (what, key) in [
            ("origin", other(&moved)),
            ("turn", other(&turned)),
            ("climb", other(&|s| s.screw.climb += 1.0e-9)),
            ("start", other(&|s| s.span.0 += 1.0e-9)),
            ("end", other(&|s| s.span.1 += 1.0e-9)),
            ("rise", other(&|s| s.rise += 1.0e-9)),
        ] {
            assert_ne!(key, at_rest, "the key missed the {what}");
        }
    }

    /// **The key reads every scalar the surface walk yields.** Each
    /// analytic kind ([`geom::test_support::analytic_surfaces`]) is built
    /// from a flat scalar list; the walk's own scalars, flattened, must
    /// be exactly the builder's (so a walk that drops a field, last
    /// included, is a short list), and every one of them, changed
    /// alone, must change the key.
    #[test]
    fn the_surface_key_reads_every_scalar_the_walk_yields() {
        let key = |s: &Surface<f64>| {
            let mut w = KeyWriter::default();
            w.surface(s);
            w.0
        };
        for (which, kind) in geom::test_support::analytic_surfaces() {
            let base = geom::test_support::scalar_base_of(which);
            let at_rest = (kind.build)(&base, geom_core::Tol::witness());
            let SurfaceData::Analytic(data) = at_rest.data() else {
                panic!("{at_rest:?}: an analytic kind reads as analytic data")
            };
            let walked: Vec<(geom::SurfaceDatum, f64)> = data
                .into_iter()
                .flat_map(|(datum, value)| value.scalars().map(move |x| (datum, x)))
                .collect();
            // A frame and a line's direction are squared where they are
            // stated, so their datums read the squared axes; every other
            // datum reads its scalars as given.
            assert_eq!(
                walked.len(),
                kind.scalars,
                "{at_rest:?}: the walk reads every scalar"
            );
            for (i, &(datum, x)) in walked.iter().enumerate() {
                assert!(
                    matches!(
                        datum,
                        geom::SurfaceDatum::Normal
                            | geom::SurfaceDatum::Axis
                            | geom::SurfaceDatum::URef
                    ) || x == base[i],
                    "{at_rest:?}: the walk yields the builder's scalar {i}, in its order"
                );
            }
            for (i, &(datum, _)) in walked.iter().enumerate() {
                let mut moved = base.clone();
                moved[i] += 0.5;
                assert_ne!(
                    key(&(kind.build)(&moved, geom_core::Tol::witness())),
                    key(&at_rest),
                    "{at_rest:?}: the key missed a change to {} (scalar {i})",
                    datum.name()
                );
            }
        }
    }

    /// **The key parts an ellipse held at a point as its centre from one
    /// held there on its arc.** With one axis, reference direction and
    /// pair of semi-axes they are different ellipses (the second's centre
    /// is a semi-axis back from the point). The key is a stream with no
    /// length of its own, and the second's walk is the first's with the
    /// anchor's phase after it; so the key marks an anchor by its datum's
    /// name, and the second's key is not the first's followed by that
    /// phase. Red where the mark is dropped. That the walk yields the
    /// phase is `geom`'s
    /// `the_walk_names_an_arc_held_ellipses_anchor_and_phase`.
    #[test]
    fn the_curve_key_parts_a_centre_from_an_anchor() {
        use geom_core::{Point3, Vec3};
        let key = |c: &Curve3<f64>| {
            let mut w = KeyWriter::default();
            w.curve3(c);
            w.0
        };
        let (at, axis, u) = (Point3::new(0.3, -1.2, 2.5), Vec3::unit_z(), Vec3::unit_x());
        let centred = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(at, axis, u),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(0.75),
        ));
        let anchored = Curve3::Ellipse(geom::Ellipse::anchored(
            at,
            axis,
            u,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(0.75),
        ));
        assert!(
            centred.eval(1.0).distance(anchored.eval(1.0)) > 0.5,
            "two ellipses"
        );
        assert_ne!(key(&centred), key(&anchored), "an ellipse");
        let mut followed = KeyWriter::default();
        followed.curve3(&centred);
        followed.datum(geom::DatumValue::Direction(Vec3::new(1.0, 0.0, 0.0)));
        assert_ne!(
            followed.0,
            key(&anchored),
            "the mark parts them, not the stream's length"
        );
    }

    /// **The key reads every scalar the curve walk yields** — the
    /// carrier twin of the surface row above, over [`Curve3::data`].
    #[test]
    fn the_curve_key_reads_every_scalar_the_walk_yields() {
        let key = |c: &Curve3<f64>| {
            let mut w = KeyWriter::default();
            w.curve3(c);
            w.0
        };
        let base = geom::test_support::scalar_base();
        for kind in geom::test_support::analytic_curves() {
            let at_rest = (kind.build)(&base, geom_core::Tol::witness());
            let CurveData::Analytic(data) = at_rest.data() else {
                panic!("{at_rest:?}: an analytic kind reads as analytic data")
            };
            let walked: Vec<(geom::CurveDatum, f64)> = data
                .into_iter()
                .flat_map(|(datum, value)| value.scalars().map(move |x| (datum, x)))
                .collect();
            // A frame and a line's direction are squared where they are
            // stated, so their datums read the squared axes; every other
            // datum reads its scalars as given.
            assert_eq!(
                walked.len(),
                kind.scalars,
                "{at_rest:?}: the walk reads every scalar"
            );
            for (i, &(datum, x)) in walked.iter().enumerate() {
                assert!(
                    matches!(
                        datum,
                        geom::CurveDatum::Axis | geom::CurveDatum::URef | geom::CurveDatum::Dir
                    ) || x == base[i],
                    "{at_rest:?}: the walk yields the builder's scalar {i}, in its order"
                );
            }
            for (i, &(datum, _)) in walked.iter().enumerate() {
                let mut moved = base.clone();
                moved[i] += 0.5;
                assert_ne!(
                    key(&(kind.build)(&moved, geom_core::Tol::witness())),
                    key(&at_rest),
                    "{at_rest:?}: the key missed a change to {} (scalar {i})",
                    datum.name()
                );
            }
        }
    }
}
