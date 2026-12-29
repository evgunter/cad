//! Euler operators — the sanctioned construction path for topology (D1).
//!
//! This module implements the make-direction operators [`Body::mvfs`](crate::construction::Construct::mvfs),
//! [`Body::mev`](crate::construction::Construct::mev), and [`Body::mef`](crate::construction::Construct::mef) (Mäntylä ch. 9 semantics, ch. 11
//! surgeries re-derived under our orientation convention), plus the
//! addressing helper [`Body::find_half_edge`] and `Body::ring_vertex`,
//! which is not an operator but `mev` then `kemr`. The ring/genus operators
//! ([`Body::kemr`](crate::construction::Construct::kemr), [`Body::mekr`](crate::construction::Construct::mekr), [`Body::kfmrh`](crate::construction::Construct::kfmrh)) and the `ring_move`
//! helper live in the sibling module [`crate::euler_ring`] (M1 PR 3),
//! the kill-direction duals ([`Body::kvfs`](crate::construction::Construct::kvfs), [`Body::kev`](crate::construction::Construct::kev),
//! [`Body::kef`](crate::construction::Construct::kef), [`Body::mfkrh`](crate::construction::Construct::mfkrh)) in [`crate::euler_kill`] (M1 PR 4);
//! all share this module's contracts and [`EulerOpError`]. Since M1
//! PR 5 the raw-insertion builder is `pub(crate)`: these operators are
//! the **only** public construction path (D1).
//!
//! # Operator contracts (uniform across all ops)
//!
//! - **Atomic.** Every precondition is validated *before the first
//!   mutation*; on `Err` the body is untouched. Refusals are typed
//!   ([`EulerOpError`], closed enum). Checks run in the documented
//!   order per op, and the first failure is returned.
//! - **Tier-1-valid input, and a torn body is a kernel bug** (D2 row 4).
//!   Every public door keeps the body tier-1-valid (what
//!   [`fn@crate::validate`] accepts), so the operators read the body's
//!   records as sound. Every lookup says where its key came from
//!   (`live::KeySource`): a key the caller passed that does not
//!   resolve is the caller's typed refusal ([`EulerOpError::Argument`]);
//!   a failed read through a record the body holds — a `next`, a
//!   `parent_loop`, a mate slot, a walk that does not close, a record
//!   named outside its owner — panics, its message naming the record
//!   and why it cannot dangle. The proofs that read for such a tear stay
//!   in the plan phase, so a tear panics before the first mutation.
//!   Traversals stay bounded (D9): a walk that does not close within
//!   its arena's length panics rather than spinning.
//!
//!   **A mutation phase announces a failed lookup rather than
//!   discarding it, at every write in these modules** — and at every
//!   write in `split_edge`, the attach setters, `movefac`, `revert`,
//!   `merge_coplanar_faces`, the boolean graft and the splitting carve.
//!   That enumeration is the claim; it is not "the whole crate". A key a
//!   mutation writes through is minted in that phase or proven live by
//!   the plan phase of the same call, so those writes state the
//!   impossibility of a miss as `unreachable!`, and the one write helper
//!   these modules share ([`Body::link_half_edges`]) states it as a
//!   precondition its callers discharge.
//! - **Deterministic minting order** (D9 + lineage replay): each op's
//!   doc comment states the exact arena-insertion order of everything it
//!   mints. Two bodies built by identical operator sequences mint
//!   identical key sequences.
//! - **D5 provenance:** every topology entity minted by a call records
//!   that call — the operator and its argument keys — as a typed
//!   [`Provenance`] variant ([`Provenance::Mvfs`] / [`Provenance::Mev`] /
//!   [`Provenance::Mef`]).
//! - **Debug postconditions** (D1's ratified clause): under
//!   `cfg(debug_assertions)`, each successful op asserts that the arena
//!   count deltas match the `ArenaDelta` it declares, and the whole
//!   body is re-derived against tier-1
//!   [`crate::validate::validate`] **once per public door** — at the
//!   end of the door, over the state the caller will see (Ev's ruling
//!   on `work/perf/d1-per-op-tier1-sweep-price`, PR 2305). The delta
//!   check is O(1) and is the op's own declared contract, so it runs
//!   at every call; the sweep is O(body), and a door running n
//!   operators pays it once rather than n times. Which of the two an
//!   op is depends on where it is called: **an operator a consumer
//!   calls directly is itself a door and sweeps at its end**, and one
//!   called inside a composing door's surgery scope
//!   ([`crate::surgery`]) does not, because that door has undertaken
//!   to. On tier-1-valid input
//!   a firing postcondition is a kernel bug by definition (the per-call
//!   instance of the ch. 9 soundness theorem failing against our
//!   transcription). Raw insertion is crate-internal since PR 5's
//!   builder demotion, so a body is reachable only through the public
//!   mutation paths, and the property those paths owe is that each
//!   **preserves tier 1, checked at every observable boundary**: the
//!   Euler operators with their chord/line sugar, and the non-operator
//!   structural mutators
//!   ([`Body::ring_move`](crate::construction::Construct::ring_move), [`Body::split_edge`](crate::construction::Construct::split_edge), [`Body::movefac`](crate::construction::Construct::movefac),
//!   [`Body::merge_coplanar_faces`]) declare the same debug
//!   postcondition, or open a surgery scope and close it with the
//!   sweep, or are composed of doors that do (`Body::ring_vertex`,
//!   `mev` then `kemr`, each asserting its own); the
//!   attach/metadata setters re-certify under the same tier-1
//!   assertion ([`Body::set_face_surface`](crate::construction::Construct::set_face_surface), [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve))
//!   or write fields tier 1 does not constrain. **The closure property
//!   is the claim; a count of the doors is not** — an enumeration
//!   frozen into this sentence is what rots as doors are added, and
//!   `scripts/gates/mutation-doors.sh` checks the property against the
//!   real surface rather than against this list, both spellings
//!   included (a door that does neither says why tier 1 survives it,
//!   `// tier1: survives — WHY`), and a scope opened and never closed
//!   fails there by name. `ring_move`'s case is the least
//!   obvious of the asserting doors: it re-glues the per-shell
//!   component partition, and the separating-curve argument lives in
//!   its docs.
//!
//!   **Localizing a door-level failure.** A door-level panic names the
//!   door, not the operator inside it that broke tier 1. Rebuild with
//!   `--features topo/per-op-postcondition` and the sweep runs after
//!   every operator again — surgery scopes ignored — so the message
//!   names the operator. Opt-in, never default-on.
//!
//!   **One class is the scalpel's alone.** A corruption an operator
//!   introduces and a later operator in the SAME door repairs never
//!   reaches the door's close, because the state the door hands back
//!   is sound. The door-level check is a claim about that state and
//!   not about every state the door passed through; the per-operator
//!   sweep is a claim about both, and it is the only thing that sees
//!   this one.
//!
//!   **The graft is a transplant, not an operator run.**
//!   [`crate::instance`]'s grafts copy a whole source body into the
//!   destination's arenas. The transplant runs into a fresh staging
//!   body and is committed into the destination only once it has
//!   succeeded in full, so a refusal leaves the destination as it
//!   was; the committed body is swept like any operator's.
//!
//!   The D9 taxonomy consequence therefore holds at every door: these
//!   debug panics are **unreachable by input** through the public API
//!   as it stands — no public path builds a `Body` from bytes, so
//!   reaching one requires in-crate raw corruption (which is what the
//!   validator's own tests do deliberately). Release
//!   builds carry no postcondition either way: on corruption the plan
//!   phase cannot detect they return `Ok` with a garbage body. That is
//!   wrong data written by lookups that all succeeded — the silent
//!   discards the D2 addendum superseded are gone from these three
//!   modules, the shared write helper
//!   ([`Body::link_half_edges`]) included.
//!
//!   **The plan phases' panics on a torn arena do not rest on that
//!   reachability claim.** A record a plan reads that does not resolve,
//!   or a walk that does not close, is a kernel bug whatever tore the
//!   body, and the plan announces it with `unreachable!` before the
//!   first write (D2 row 4).
//!
//! # Geometry policy at M2 (PR 3 — the M0 placeholders retired)
//!
//! Edge-minting operators take the new edge's geometry as an
//! **uncertified spec** ([`geom_brep::EdgeCurveSpec`]: D2 intensional
//! description + carrier cache + parameter interval) and run the D4 ¶2
//! certification gate *before mutating*: the spec is certified against
//! the edge's endpoint points and the body's surfaces through the
//! edge door ([`geom_brep::EdgeCurve::attach`]: certified in full where
//! the scalar certifies, minted where it never does), and
//! a failure is a typed [`EulerOpError::DescriptionUncertified`] with the body
//! untouched (atomicity extends over the geometry gate). Face-minting operators take the new
//! face's surface as a [`FaceSurface`] spec (inherit the split face's
//! key / mint a new [`Surface`] / share an existing key); the new
//! face's `sense` is derived on the parent's chart and stated by the
//! spec on any other ([`Body::resolve_face_surface`]).
//!
//! - `mvfs`/`mev` insert the given [`Point3`] as a new point (only
//!   vertex-creating operators carry coordinates — Mäntylä ch. 11).
//!   `mvfs`'s seed face gets a pending surface slot
//!   ([`crate::SurfaceSlot::pending`]) — "no description yet" (a sweep's
//!   seed face becomes a cap whose plane exists only later; attach it via
//!   [`Body::set_face_surface`](crate::construction::Construct::set_face_surface)). Legal mid-construction; the tier-3
//!   validator rejects it at rest.
//! - `mev`/`mef`/`mekr` certify their curve spec with `he_plus`'s
//!   endpoints in the `he_plus` forward order (increasing carrier
//!   parameter runs `start(he_plus) → end(he_plus)` — the ratified
//!   contract).
//! - Intrinsic (`Intersection`) descriptions typically attach **after**
//!   the adjacent faces' surfaces exist (a swept edge is minted before
//!   its side faces): mint with a conventional spec, then upgrade via
//!   [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve), which also enforces
//!   description-adjacency coherence. The operators themselves accept
//!   any spec that certifies, save `mef` minting a face on another
//!   key: the chord's two faces then wear the old face's key and the
//!   one it mints, both known in its plan phase, so it asks the same
//!   adjacency question of the chord.
//! - Chord-line sugar for polyhedral construction and the migrated M1
//!   suites: [`Body::mev_line`](crate::construction::Construct::mev_line), [`Body::mef_chord`](crate::construction::Construct::mef_chord),
//!   [`Body::mekr_chord`](crate::construction::Construct::mekr_chord) derive the spec from the site's endpoint
//!   points ([`geom_brep::EdgeCurveSpec::line_between`]); at a self-loop
//!   site the new edge has no carrier until it is described
//!   ([`crate::null`]).
//! - The new face joins the old face's shell (membership plus
//!   back-pointer).
//!
//! # Orientation: how the book's surgeries were adapted
//!
//! Mäntylä's GWB orients face loops **clockwise** viewed from outside;
//! we ratified counterclockwise (interior-left — see [`crate::entity`]).
//! Every orbit-order-sensitive detail below was re-derived from our
//! convention rather than transcribed:
//!
//! - The fan run of [`MevSite::Fan`] is defined along **our** orbit step
//!   `next(mate(·))`, which walks **clockwise** viewed from outside
//!   (derived and pinned in PR 1). The pointer surgery is combinatorially
//!   the same as `lmev`'s; the *geometric reading* of "from `he1` to
//!   `he2`" is mirrored relative to the book's figures.
//! - **Edge direction for `mev` deviates from Mäntylä**: our `he_plus`
//!   (the intrinsic direction, [`crate::Edge`]) runs **old vertex → new
//!   vertex**; `lmev` orients the new edge new → old. Chosen for
//!   readability ("the edge grows away from where you applied it");
//!   everything downstream reads direction off `he_plus`, so only this
//!   one site had to pick.
//! - Edge direction for `mef` keeps Mäntylä's association:
//!   `start(he1) → start(he2)` is `he_plus`, and **`he1`'s side becomes
//!   the new face's outer loop** — both orientation-neutral, so there
//!   was nothing to mirror.
//!
//! # Example: skeletal body → segment → digon pillow
//!
//! One `mvfs`, one `mev`, one `mef` build the minimal closed solid (two
//! vertices, two edges, two faces — the digon pillow):
//!
//! ```
//! use geom_core::Point3;
//! use topo::Body;
//! use topo::construction::{Construct, MefSite, MevSite};
//! use geom_core::Tol;
//!
//! # fn run() -> Result<(), topo::EulerOpError> {
//! let tol = Tol::witness();
//! let mut body = Body::<f64>::new();
//! // The skeletal body: one face whose outer loop is a lone vertex.
//! let seed = body.mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)?;
//! // Grow the lone vertex into a segment edge v → w (chord-line sugar;
//! // a sweep would pass its own EdgeCurveSpec).
//! let seg = body.mev_line(
//!     MevSite::Lone { r#loop: seed.r#loop },
//!     Point3::new(1.0, 0.0, 0.0),
//!     tol,
//! )?;
//! // Split the loop with a second v–w edge: the segment closes into a
//! // two-edge, two-face pillow — the smallest closed manifold body.
//! let split = body.mef_chord(MefSite::Chords {
//!     he1: seg.he_plus,
//!     he2: seg.he_minus,
//! }, tol)?;
//! assert_eq!(topo::validate(&body), Ok(()));
//! assert_eq!(body.vertices().count(), 2);
//! assert_eq!(body.edges().count(), 2);
//! assert_eq!(body.faces().count(), 2);
//! // The new face's outer loop is he1's side, per the documented
//! // association.
//! assert_eq!(
//!     body.get_half_edge(seg.he_plus).unwrap().parent_loop,
//!     split.r#loop,
//! );
//! # Ok(()) }
//! # run().unwrap();
//! ```

use core::fmt;

use geom::Surface;
use geom_brep::recourse::ReadAt;
use geom_brep::{CertifyError, EdgeCurve, EdgeCurveSpec};

#[cfg(test)]
use crate::attach::AttachRead;
#[cfg(test)]
use crate::pcurves::{PcurveJointRead, PcurveSiteRead};
use crate::policy_lane::{KernelSite, Origin};
use geom_core::{Band, BandError, Decide, Point3, Real, Tol};
use slotmap::SecondaryMap;

use crate::attach::{Slot, require_description_adjacent};
use crate::body::{Body, CYCLES_ARE_CLAIMANTS};
use crate::entity::{
    Edge, EdgeKey, EntityId, Face, FaceKey, GeomRef, HalfEdge, HalfEdgeKey, Loop, LoopBoundary,
    LoopKey, Shell, ShellKey, Solid, SolidKey, Vertex, VertexKey,
};
use crate::geometry::{CurveKey, PointKey, SurfaceKey, SurfaceSlot};
use crate::joint::JointElement;
use crate::live::{Arg, KeySource, Live, link, linked, lookup, proven, require_key};
use crate::pcurves::{SiteFace, SiteHalf, SiteLoop, SiteRows};
use crate::provenance::Provenance;
#[cfg(debug_assertions)]
use crate::test_support_impl::ArenaCounts;

geom_core::decisions! {
    /// Whether two vertices join.
    pub enum VertexJoinRead {
        /// The two stored points are one within the band.
        Join,
    }
}

/// How a face-minting operator obtains the new face's surface, and
/// the material side ([`crate::entity::Face::sense`]) the face carries
/// on it: the caller states the bit beside the chart, and `Inherit`
/// states none. Which bit a door writes is
/// [`Body::resolve_face_surface`]'s rule.
#[derive(Clone, Debug)]
pub enum FaceSurface<T: Real> {
    /// Share the *affected* face's surface key: `mef`'s split face (a
    /// face split is two regions of one surface — the M1 semantics,
    /// still right for coplanar/cosurface splits) or `mfkrh`'s
    /// demoting face.
    Inherit,
    /// Mint a new surface for the new face (the sweep's usual case —
    /// e.g. a sweep's cap, its station's frame).
    New {
        /// The surface to mint: not an approximating one
        /// ([`EulerOpError::ApproxUncertified`]; [`FaceSurface::Slot`]).
        surface: Surface<T>,
        /// The material side against `surface`'s chart normal.
        sense: geom_brep::FaceSense,
    },
    /// Mint the new face's surface slot as `slot`, which its own door
    /// made ([`crate::SurfaceSlot`]): the one way an approximating
    /// surface, with its certificate, reaches a new face.
    Slot {
        /// The slot to mint.
        slot: SurfaceSlot<T>,
        /// The material side against the slot's chart normal.
        sense: geom_brep::FaceSense,
    },
    /// Mint a pending surface slot for the new face
    /// ([`crate::SurfaceSlot::pending`]): the face
    /// waits for a describing door to give it a surface (a sweep's
    /// transient disc, killed before the body finishes).
    Pending {
        /// The provisional material side; a pending slot has no chart
        /// normal to state it against.
        sense: geom_brep::FaceSense,
    },
    /// Share an existing surface key (identical-by-construction
    /// surfaces keep one key — the ratified no-face-merging story's
    /// sharing half). Must resolve, checked as a precondition.
    Shared {
        /// The existing surface key.
        key: SurfaceKey,
        /// The material side against `key`'s chart normal.
        sense: geom_brep::FaceSense,
    },
}

/// The re-chart door a [`EulerOpError::RechartStrandsDescriptions`] or
/// [`EulerOpError::RechartUnvouched`] refusal is raised by. Each puts
/// existing half-edges, or a chord it mints, on a face wearing another
/// key than the one they lay on, and the lever its refusal names is
/// its own: a minting door picks the chart it mints the face on, a
/// moving door the face it moves the loop onto, a kill its describing
/// twin, a describing door the re-descriptions it is handed. Every door
/// but the describing ones is keys-only, and only the keys-only doors
/// strand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RechartDoor {
    /// [`Body::set_face_surface`](crate::construction::Construct::set_face_surface): re-charts a face in place.
    SetFaceSurface,
    /// [`Body::mef`](crate::construction::Construct::mef) and [`Body::mef_chord`](crate::construction::Construct::mef_chord): mints a face from part of
    /// a loop (the run `[he1 .. he2)` and the chord's `he_minus`).
    Mef,
    /// [`Body::mfkrh`](crate::construction::Construct::mfkrh) and [`Body::mfkrh_minting`](crate::construction::Construct::mfkrh_minting): mints a face from a
    /// ring.
    Mfkrh,
    /// [`Body::mfkrh_plug`](crate::construction::Construct::mfkrh_plug): mints a face from a ring on a fresh
    /// pending slot, which asks only the strand. Its caller picks
    /// no chart, so its lever is the door: [`Body::mfkrh`](crate::construction::Construct::mfkrh), which takes
    /// one.
    MfkrhPlug,
    /// [`Body::ring_move`](crate::construction::Construct::ring_move) and [`Body::ring_move_minting`](crate::construction::Construct::ring_move_minting): moves a
    /// ring onto another face.
    RingMove,
    /// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing): re-charts faces with the
    /// re-descriptions it is handed. It refuses a stranded edge as
    /// [`EulerOpError::RechartUndescribed`], so it raises only
    /// [`EulerOpError::RechartUnvouched`]: onto a curved chart, where
    /// no residual is read.
    SetFaceSurfacesDescribing,
    /// [`Body::kef`](crate::construction::Construct::kef): moves the dying face's remnant onto the surviving
    /// face.
    Kef,
    /// [`Body::kef_describing`](crate::construction::Construct::kef_describing): [`RechartDoor::Kef`]'s move with the
    /// re-descriptions it is handed, under a band. Like
    /// [`RechartDoor::SetFaceSurfacesDescribing`], it raises only
    /// [`EulerOpError::RechartUnvouched`] of the two keys-only refusals.
    KefDescribing,
    /// [`Body::kfmrh`](crate::construction::Construct::kfmrh): moves the killed face's outer loop onto the
    /// surviving face as a ring.
    Kfmrh,
    /// [`Body::kfmrh_describing`](crate::construction::Construct::kfmrh_describing): [`RechartDoor::Kfmrh`]'s move with
    /// the re-descriptions it is handed, under a band; as
    /// [`RechartDoor::KefDescribing`].
    KfmrhDescribing,
}

impl RechartDoor {
    /// The door's name, as its refusals lead with it.
    pub fn name(self) -> &'static str {
        match self {
            Self::SetFaceSurface => "set_face_surface",
            Self::Mef => "mef",
            Self::Mfkrh => "mfkrh",
            Self::MfkrhPlug => "mfkrh_plug",
            Self::RingMove => "ring_move",
            Self::SetFaceSurfacesDescribing => "set_face_surfaces_describing",
            Self::Kef => "kef",
            Self::KefDescribing => "kef_describing",
            Self::Kfmrh => "kfmrh",
            Self::KfmrhDescribing => "kfmrh_describing",
        }
    }

    /// The restater that states a describing door's stored descriptions
    /// on the moved charts, as its refusals name it.
    fn carried(self) -> &'static str {
        match self {
            Self::Kef | Self::KefDescribing => "kef_carried_redescriptions",
            Self::Kfmrh | Self::KfmrhDescribing => "kfmrh_carried_redescriptions",
            _ => "carried_redescriptions",
        }
    }

    /// [`EulerOpError::RechartStrandsDescriptions`]' text at this door,
    /// ending in the door's own lever (D4 ¶1 (i)).
    fn strands(self, edges: &[EdgeKey]) -> String {
        let name = self.name();
        let (what, lever) = match self {
            Self::SetFaceSurface => (
                "the swap",
                "leave the face on the chart those edges name, or re-describe them on the \
                 chart it moves onto (set_face_surfaces_describing takes their \
                 re-descriptions under a band, and carried_redescriptions states the stored \
                 ones there)",
            ),
            Self::Mef | Self::Mfkrh => (
                "the face it mints",
                "mint the face on the chart those edges name, then move it onto its own \
                 (set_face_surfaces_describing takes their re-descriptions under a band, and \
                 carried_redescriptions states the stored ones there)",
            ),
            Self::MfkrhPlug => (
                "the face it mints",
                "promote the ring with mfkrh onto the chart those edges name",
            ),
            Self::RingMove => (
                "the move",
                "move the loop onto a face on the chart its edges name",
            ),
            Self::Kef => (
                "the kill",
                "kill the edge with kef_describing, which takes their re-descriptions on the \
                 surviving face's chart under a band (kef_carried_redescriptions states the \
                 stored ones there)",
            ),
            Self::Kfmrh => (
                "the kill",
                "kill the face with kfmrh_describing, which takes their re-descriptions on \
                 the surviving face's chart under a band (kfmrh_carried_redescriptions states \
                 the stored ones there)",
            ),
            Self::SetFaceSurfacesDescribing | Self::KefDescribing | Self::KfmrhDescribing => {
                return format!(
                    "{name}: the move would leave edges {edges:?} described against a surface \
                     their faces no longer wear. Recourse: list a re-description of each on the \
                     chart it moves onto ({} states the stored ones there), which the door \
                     certifies under its band",
                    self.carried()
                );
            }
        };
        format!(
            "{name}: {what} would leave edges {edges:?} described against a surface their \
             faces no longer wear, and the keys-only door takes no band to re-describe them. \
             Recourse: {lever}"
        )
    }

    /// [`EulerOpError::RechartUnvouched`]' text at this door, ending in
    /// the door's own lever (D4 ¶1 (i)).
    fn unvouched(self, face: FaceKey, edges: &[EdgeKey], chord: bool) -> String {
        let name = self.name();
        let named = match (edges.is_empty(), chord) {
            (_, false) => format!("its certified edges {edges:?} do"),
            (true, true) => "the certified chord it mints does".to_string(),
            (false, true) => format!("its certified edges {edges:?} and the chord it mints do"),
        };
        match self {
            Self::SetFaceSurface => format!(
                "{name}: face {face:?} would move onto a chart that {named} not name, so \
                 nothing vouches that its boundary lies on that chart. Recourse: move the face \
                 onto a chart its certified edges name, or re-describe them on the new chart \
                 (set_face_surfaces_describing certifies each re-description it is handed \
                 against that chart)"
            ),
            Self::Mef | Self::Mfkrh => format!(
                "{name}: the face it would mint from face {face:?} lies on a chart that \
                 {named} not name, so nothing vouches that its boundary lies on that \
                 chart. Recourse: mint the face on a chart its certified edges name, or mint \
                 it on its parent's chart and move it with set_face_surfaces_describing, which \
                 certifies each re-description it is handed against the new chart"
            ),
            Self::MfkrhPlug => format!(
                "{name}: the face it would mint from face {face:?} lies on a fresh pending \
                 slot that {named} not name. Recourse: promote the ring with mfkrh onto a \
                 chart its certified edges name"
            ),
            Self::RingMove => format!(
                "{name}: the loop would move onto face {face:?}, on a chart that {named} not \
                 name, so nothing vouches that they lie on that chart. Recourse: move the \
                 loop onto a face on a chart its edges name"
            ),
            Self::SetFaceSurfacesDescribing => format!(
                "{name}: face {face:?} would move onto a curved chart that {named} not name, \
                 and a curved chart's residuals are not read, so nothing vouches that its \
                 boundary lies on that chart. Recourse: list a re-description of each on the \
                 new chart, which the door certifies against it, or move the face onto a \
                 chart they name"
            ),
            Self::KefDescribing | Self::KfmrhDescribing => format!(
                "{name}: the kill would move a boundary onto face {face:?}, on a curved chart \
                 that {named} not name, and a curved chart's residuals are not read, so \
                 nothing vouches that it lies on that chart. Recourse: list a re-description \
                 of each on that chart, which the door certifies against it"
            ),
            Self::Kef | Self::Kfmrh => format!(
                "{name}: the kill would move a boundary onto face {face:?}, on a chart that \
                 {named} not name, so nothing vouches that they lie on that chart. Recourse: \
                 kill with {name}_describing, which certifies each re-description it is \
                 handed against that chart and reads a plane's residuals"
            ),
        }
    }
}

/// Which way a face on its parent's chart faces relative to the
/// parent, as the operator's own topology decides it
/// ([`Body::resolve_face_surface`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ParentSide {
    /// The parent's material side: a `mef` fragment, or a face
    /// re-charted in place.
    With,
    /// The other side: the ring `mfkrh` promotes.
    Against,
}

/// A [`FaceSurface`] resolved in a door's plan phase
/// ([`Body::resolve_face_surface`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ResolvedFace {
    /// Whether the spec lands on the parent's chart
    /// ([`Body::same_chart`]) — the answer the pcurve rows take too.
    pub(crate) on_parent_chart: bool,
    /// The bit the face carries.
    pub(crate) sense: geom_brep::FaceSense,
}

/// Where [`Body::mev`](crate::construction::Construct::mev) acts: the site addressing for "make edge,
/// vertex".
///
/// The ratified typed-`Empty` loop state ([`LoopBoundary::Empty`]) means
/// the degenerate configurations are addressed **explicitly**, not
/// through placeholder half-edges: GWB's uniform "two half-edge
/// pointers" API silently accepts an empty loop's placeholder half-edge;
/// here the lone-vertex case is its own variant and a half-edge argument
/// always names a real edge segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MevSite {
    /// Split the edge fan of the vertex both half-edges start at.
    ///
    /// `he1` and `he2` must start at the same vertex `v`. The
    /// **contiguous run of `v`'s orbit from `he1` (inclusive) to `he2`
    /// (exclusive)** is reassigned to start at the new vertex; the new
    /// edge then joins `v` to the new vertex.
    ///
    /// **Run direction (ratified here, once):** the run is walked with
    /// the orbit step `next(mate(·))` — **clockwise around `v` viewed
    /// from outside** under our counterclockwise-loops convention
    /// (see [`crate::entity`]; the step itself is
    /// [`Body::vertex_orbit`]'s). Choosing the other direction would
    /// move the complementary set whenever `v` has valence ≥ 3 with
    /// `he1`/`he2` non-adjacent in the orbit; the valence-4 fan-split
    /// test pins this choice.
    ///
    /// `he1 == he2` means an **empty run**: nothing is reassigned and
    /// the new edge becomes a *strut* — a dangling edge from `v` to the
    /// new vertex, traversed twice by `he1`'s loop, spliced in
    /// immediately before `he1`.
    Fan {
        /// First half-edge of the run (inclusive); must start at the
        /// same vertex as `he2`.
        he1: HalfEdgeKey,
        /// End of the run (exclusive); must start at the same vertex as
        /// `he1`. The new edge's far end attaches here: the cycle
        /// position immediately before `he2` receives the new minus
        /// half.
        he2: HalfEdgeKey,
    },
    /// Grow a lone vertex: the loop must be [`LoopBoundary::Empty`],
    /// holding vertex `v`. The result is a *segment*: a single edge from
    /// `v` to the new vertex, and the loop becomes a two-half-edge
    /// cycle (`v`'s `emanating` goes from `None` to the new plus half).
    ///
    /// This is the state `mvfs` seeds; `mvfs` followed by `mev(Lone)`
    /// is the canonical opening of every construction.
    Lone {
        /// The empty loop to grow.
        r#loop: LoopKey,
    },
}

/// Where [`Body::mef`](crate::construction::Construct::mef) acts: the site addressing for "make edge, face".
///
/// Same design as [`MevSite`]: the degenerate lone-vertex case is a
/// typed variant, not a placeholder half-edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MefSite {
    /// Split a loop by joining `start(he1)` to `start(he2)` with a new
    /// edge. Both half-edges must belong to the **same loop**.
    ///
    /// The cycle is divided so that **`he1`'s side — the half-edges from
    /// `he1` (inclusive) to `he2` (exclusive) in `next` order — becomes
    /// the NEW face's outer loop** (Mäntylä's association; it is
    /// orientation-neutral, so it survives our mirrored convention
    /// unchanged). `he2`'s side stays in the old loop, which keeps its
    /// outer/ring designation on the old face.
    ///
    /// `he1 == he2` means an empty run: the new face is a one-edge
    /// **circular (self-loop) face** at `start(he1)` — its outer loop is
    /// the single new minus half, and the new plus half is spliced into
    /// the old loop immediately before `he1`.
    Chords {
        /// First half-edge of the side that becomes the new face's
        /// outer loop (inclusive). The new edge starts at `start(he1)`.
        he1: HalfEdgeKey,
        /// End of the moved side (exclusive); stays in the old loop.
        /// The new edge ends at `start(he2)`.
        he2: HalfEdgeKey,
    },
    /// Split an empty loop: the loop must be [`LoopBoundary::Empty`],
    /// holding lone vertex `v`. The result is ch. 9's "circular edge
    /// from a lone vertex" (Fig. 9.8b): one self-loop edge at `v` whose
    /// two halves are two one-half-edge loops — the old loop keeps the
    /// plus half, the new face's outer loop gets the minus half — and a
    /// new face.
    Lone {
        /// The empty loop to split.
        r#loop: LoopKey,
    },
}

/// Every key minted by one [`Body::mvfs`](crate::construction::Construct::mvfs) call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MvfsCreated {
    /// The new solid.
    pub solid: SolidKey,
    /// The new (only) shell of the solid.
    pub shell: ShellKey,
    /// The new (only) face of the shell.
    pub face: FaceKey,
    /// The face's outer loop: [`LoopBoundary::Empty`], holding `vertex`.
    pub r#loop: LoopKey,
    /// The new lone vertex (`emanating: None`).
    pub vertex: VertexKey,
    /// The new point carrying the given coordinates.
    pub point: PointKey,
    /// The face's surface slot, pending (module docs, geometry policy) —
    /// attach the real surface via [`Body::set_face_surface`](crate::construction::Construct::set_face_surface) before rest.
    pub surface: SurfaceKey,
}

/// Every key minted by one [`Body::mev`](crate::construction::Construct::mev) call.
///
/// Direction convention (deviation from Mäntylä's `lmev`, documented in
/// the [module docs](self)): `he_plus` runs **old vertex → new vertex**.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MevCreated {
    /// The new vertex (`emanating` = `he_minus`).
    pub vertex: VertexKey,
    /// The new edge joining the old vertex to `vertex`.
    pub edge: EdgeKey,
    /// The plus half: starts at the **old** vertex, ends at `vertex`
    /// (the edge's intrinsic direction — old → new). Lands in `he1`'s
    /// loop ([`MevSite::Fan`]) or the grown loop ([`MevSite::Lone`]),
    /// spliced immediately before `he1` (before `he_minus` for a strut;
    /// the sole predecessor position for `Lone`).
    pub he_plus: HalfEdgeKey,
    /// The minus half: starts at `vertex`, ends at the old vertex.
    /// Lands in `he2`'s loop, spliced immediately before `he2`
    /// (`Fan`) or as the plus half's cycle partner (`Lone`).
    pub he_minus: HalfEdgeKey,
    /// The new vertex's point: minted with the given coordinates by
    /// [`Body::mev`](crate::construction::Construct::mev); the old vertex's own under [`Body::mev_null`](crate::construction::Construct::mev_null).
    pub point: PointKey,
    /// The edge's certified curve (the attachment-gated `EdgeCurve`
    /// built from the given spec — M2 geometry policy, module docs).
    pub curve: CurveKey,
}

/// Every key minted by one [`Body::mef`](crate::construction::Construct::mef) call.
///
/// Direction convention (Mäntylä's, kept): `he_plus` runs
/// `start(he1) → start(he2)` and lands in the **old** loop; `he_minus`
/// lands in the new face's outer loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MefCreated {
    /// The new face (outer loop = `r#loop`; surface per the given
    /// [`FaceSurface`]; joins the old face's shell).
    pub face: FaceKey,
    /// The new face's outer loop: `he1`'s side of the split plus
    /// `he_minus` (its `Cycle::first`).
    pub r#loop: LoopKey,
    /// The new edge joining `start(he1)` to `start(he2)`.
    pub edge: EdgeKey,
    /// The plus half: `start(he1) → start(he2)`, in the **old** loop
    /// (which it re-anchors as `Cycle::first`).
    pub he_plus: HalfEdgeKey,
    /// The minus half: `start(he2) → start(he1)`, in the new loop.
    pub he_minus: HalfEdgeKey,
    /// The edge's certified curve (the attachment-gated `EdgeCurve`
    /// built from the given spec — M2 geometry policy, module docs).
    pub curve: CurveKey,
}

/// The validated site data of a [`MevSite::Fan`] application — the
/// output of the shared precondition block
/// ([`Body::mev_fan_plan`]), consumed by the shared surgery
/// ([`Body::mev_fan_execute`]). Crate-internal plumbing between
/// [`Body::mev`](crate::construction::Construct::mev) and [`Body::mev_null`](crate::construction::Construct::mev_null).
pub(crate) struct MevFanPlan {
    /// The shared start vertex of `he1`/`he2`.
    pub(crate) v: VertexKey,
    /// `v`'s point (the key the null lane's copy shares).
    pub(crate) point: PointKey,
    /// The clockwise orbit run `[he1 .. he2)` to reassign.
    pub(crate) run: Vec<HalfEdgeKey>,
    /// The two fan half-edges, proven live.
    pub(crate) he1: Live,
    /// See [`MevFanPlan::he1`].
    pub(crate) he2: Live,
    /// `prev(he1)`, proven live.
    pub(crate) he1_prev: Live,
    /// `prev(he2)`, proven live.
    pub(crate) he2_prev: Live,
    /// `he1`'s parent loop.
    pub(crate) he1_loop: LoopKey,
    /// `he2`'s parent loop.
    pub(crate) he2_loop: LoopKey,
}

/// What the shared mev surgery mints into the curve arena — a
/// certified carrier ([`Body::mev`](crate::construction::Construct::mev)) or the F9 null-scaffold entry
/// ([`Body::mev_null`](crate::construction::Construct::mev_null)). Selects the documented minting order (see
/// [`Body::mev_fan_execute`]).
pub(crate) enum MevCurveMint<T: Real> {
    /// A certified carrier (the gate already ran).
    Certified(EdgeCurve<T>),
    /// A null-edge scaffolding entry; the payload declares which side
    /// the new vertex faces.
    Null(crate::null::NewVertexSide),
}

/// The curve a make operator certifies for its new edge: the caller's
/// spec, or the scaffolding its chord sugar derives from the endpoints
/// the operator's own plan resolved, so the sugar
/// ([`Body::mev_line`](crate::construction::Construct::mev_line), [`Body::mef_chord`](crate::construction::Construct::mef_chord), `Body::mekr_chord`) keeps
/// the operator's precondition order.
pub(crate) enum NewCurve<T: Real> {
    /// The caller's spec.
    Given(EdgeCurveSpec<T>),
    /// The caller's spec, with what the caller holds of the curve it is a
    /// piece of ([`geom_brep::Kept`]), whose locus the edge door reads
    /// where it covers the spec ([`Body::certify_edge_spec`]); at a dual
    /// a certificate is `Uncertified`, kept and never opened
    /// ([`geom_brep::EdgeCurve::attach`]).
    Kept(EdgeCurveSpec<T>, Vec<geom_brep::Kept<T>>),
    /// The carrier and interval of the edge of this half, so described: the
    /// new edge runs along that one, and where the half is the run that a
    /// `mef` parts off, alone, on a spline chart, the new half in its place
    /// takes its row ([`Body::rows_along`]).
    Along(geom_brep::EdgeDescriptionSpec<T>, HalfEdgeKey),
    /// The chord line between the endpoints' points; where both
    /// endpoints are one vertex, a self-loop with no carrier until it
    /// is described ([`crate::null::NoCarrier::SelfLoop`]).
    Chord,
    /// A null joint ([`crate::null::NoCarrier::Joint`]): no carrier,
    /// between two vertices on one stored point.
    Joint,
}

impl<T: Real> From<EdgeCurveSpec<T>> for NewCurve<T> {
    fn from(spec: EdgeCurveSpec<T>) -> Self {
        Self::Given(spec)
    }
}

impl<T: Real> NewCurve<T> {
    /// The spec to certify from `p_from` to `p_to`, or `None` where the
    /// new edge has no carrier; `one_vertex` is structural key equality
    /// of the endpoints, never a scalar comparison.
    ///
    /// # Panics
    ///
    /// On [`Self::Along`] an edge of `body` with no certified curve: its
    /// caller read the description off that curve.
    pub(crate) fn spec(
        self,
        body: &Body<T>,
        one_vertex: bool,
        p_from: Point3<T>,
        p_to: Point3<T>,
    ) -> Result<EdgeCurveSpec<T>, crate::null::NoCarrier> {
        match self {
            Self::Given(spec) | Self::Kept(spec, _) => Ok(spec),
            Self::Along(description, half) => {
                let edge = proven(&body.half_edges, half, EntityId::HalfEdge).edge;
                let along = body.proven_edge(edge).certified().unwrap_or_else(|| {
                    unreachable!("{edge:?}, which a new edge runs along, has a certified curve")
                });
                Ok(EdgeCurveSpec {
                    description,
                    ..along.restated_spec()
                })
            }
            Self::Chord if one_vertex => Err(crate::null::NoCarrier::SelfLoop),
            Self::Chord => Ok(EdgeCurveSpec::line_between(p_from, p_to)),
            Self::Joint => Err(crate::null::NoCarrier::Joint),
        }
    }

    /// [`NewCurve::spec`] of an edge to a vertex `mev` mints on a point
    /// of its own: every such edge has a carrier.
    ///
    /// # Panics
    ///
    /// On [`NewCurve::Joint`]: a joint runs between two vertices on one
    /// stored point, which `mef` and `mekr` join and `mev` never makes.
    #[track_caller]
    pub(crate) fn two_vertex_spec(
        self,
        body: &Body<T>,
        p_from: Point3<T>,
        p_to: Point3<T>,
    ) -> EdgeCurveSpec<T> {
        self.spec(body, false, p_from, p_to).unwrap_or_else(|kind| {
            unreachable!(
                "mev was handed a curve with no carrier ({kind:?}); its new vertex has a point of \
                 its own, so a joint never reaches it"
            )
        })
    }

    /// The half whose edge the new one runs along ([`Self::Along`]).
    pub(crate) fn along(&self) -> Option<HalfEdgeKey> {
        match self {
            Self::Along(_, half) => Some(*half),
            Self::Given(_) | Self::Kept(..) | Self::Chord | Self::Joint => None,
        }
    }

    /// The certificates the caller holds of the spec's curve.
    pub(crate) fn kept(&self) -> Vec<geom_brep::Kept<T>> {
        match self {
            Self::Kept(_, kept) => kept.clone(),
            Self::Given(_) | Self::Along(..) | Self::Chord | Self::Joint => Vec::new(),
        }
    }
}

/// Where `mev`'s new vertex sits: at a point of its own, or on the old
/// vertex's stored point, a copy of it.
#[derive(Clone, Copy)]
pub(crate) enum NewVertexAt<T: Real> {
    /// A new stored point at these coordinates.
    Point(Point3<T>),
    /// The old vertex's own stored point.
    Copy,
}

/// What a make operator's gate made of its [`NewCurve`]: a certified
/// carrier, or no carrier ([`crate::null`]).
pub(crate) enum NewEdge<T: Real> {
    /// The certified carrier.
    Certified(EdgeCurve<T>),
    /// No carrier, of this kind.
    NoCarrier(crate::null::NoCarrier),
}

impl<T: Real> NewEdge<T> {
    /// The certified carrier, where the edge has one.
    pub(crate) fn certified(&self) -> Option<&EdgeCurve<T>> {
        match self {
            Self::Certified(curve) => Some(curve),
            Self::NoCarrier(_) => None,
        }
    }
}

/// [`require_description_adjacent`] for the chord [`Body::mef`](crate::construction::Construct::mef) mints,
/// whose faces wear `old`, the parent's key, and `after`, the new
/// face's: asked where `after` is not `old`. Where it is, nothing is
/// asked — the boolean pipeline's chord joins mint a chord with the
/// description of the face that will be glued along it
/// (`work/topo/minting-doors-take-a-callers-description-unasked-where-the-new-face-keeps-the-key`).
fn require_chord_adjacent<T: Real>(
    spec: &EdgeCurveSpec<T>,
    (old, after): (SurfaceKey, Slot),
) -> Result<(), EulerOpError> {
    if after == Slot::Kept(old) {
        return Ok(());
    }
    require_description_adjacent(
        EdgeSubject::Minted,
        &spec.description,
        [Slot::Kept(old), after],
    )
}

/// The lever of an edge at rest whose faces' join reads in band or mixed
/// along it ([`EulerOpError::RestJoinUndecided`],
/// [`EulerOpError::RestJoinMixed`]).
pub(crate) const REST_JOIN_LEVER: &str = geom_core::move_lever!(
    "so the faces meet clearly smoothly or clearly at a corner along the edge"
);

/// The edge a description refusal is about
/// ([`EulerOpError::DescriptionUncertified`],
/// [`EulerOpError::DescriptionNotAdjacent`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeSubject {
    /// An edge the body holds.
    Keyed(EdgeKey),
    /// The edge the door would mint, which has no key before the
    /// mutation phase.
    Minted,
}

impl EdgeSubject {
    /// The key, where the edge has one.
    #[must_use]
    pub const fn key(self) -> Option<EdgeKey> {
        match self {
            Self::Keyed(edge) => Some(edge),
            Self::Minted => None,
        }
    }
}

impl fmt::Display for EdgeSubject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Keyed(edge) => write!(f, "edge {edge}"),
            Self::Minted => f.write_str("the minted edge"),
        }
    }
}

/// A failed Euler-operator precondition. Closed enum (D3 style); the
/// body is untouched whenever one of these is returned (the operators
/// are atomic).
///
/// Every variant is reachable from a tier-1-valid body: a refusal names
/// an argument the caller passed ([`EulerOpError::Argument`]) or a fact
/// about the operation asked for. A failed read through a record the
/// body holds — a `next`, a `parent_loop`, a mate slot, a walk that
/// does not close — is a kernel bug, since every public door keeps the
/// body tier-1-valid, and panics naming the record (D2 row 4, "a torn
/// body is a kernel bug").
///
/// (`Eq` was dropped at M2 PR 3: [`EulerOpError::DescriptionUncertified`]
/// carries margin diagnostics with `f64` payloads.)
#[derive(Clone, Debug, PartialEq)]
// The companion fieldless enum is the compiler's own statement of this
// enum's variants and their order: the Display-coverage row indexes by
// it and sizes its array from its `COUNT`, so neither the count nor the
// order is written down twice. Test builds only — nothing in the
// production surface names it.
#[cfg_attr(test, derive(strum::EnumDiscriminants))]
#[cfg_attr(
    test,
    strum_discriminants(
        name(EulerOpErrorKind),
        vis(pub(crate)),
        derive(strum::EnumCount, strum::EnumIter)
    )
)]
pub enum EulerOpError {
    /// A description a door was asked to write does not certify (D4 ¶2;
    /// the typed operation-time failure of D4 ¶3): the spec a caller
    /// handed it ([`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve), a minting door's curve, a
    /// describing door's listed re-description, certified on the charts
    /// the move gives its edge) or the pieces a door cuts from the
    /// description the body holds ([`Body::split_edge`](crate::construction::Construct::split_edge)'s children: the
    /// first keeps the parent's key, the second is minted). Raised
    /// before the mutation phase, so the body is untouched.
    DescriptionUncertified {
        /// The edge the description is for.
        edge: EdgeSubject,
        /// The certification failure.
        error: CertifyError,
    },
    /// A re-based edge would keep a carrier that does not describe it
    /// at the endpoints the move gives it: [`Body::mev`](crate::construction::Construct::mev)'s fan site
    /// re-certifying the moved run's stored description, or
    /// [`Body::kev_describing`](crate::construction::Construct::kev_describing) re-certifying a merged member it was
    /// not handed a spec for. Raised in the plan phase, so the body is
    /// untouched.
    ///
    /// The description is authoritative and the carrier is its
    /// certified cache (D2/D4 ¶2), so an operator that cannot certify
    /// the moved edge has nothing honest to write: re-describing it is
    /// the caller's decision, made with a spec of its own
    /// ([`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve), or the list [`Body::kev_describing`](crate::construction::Construct::kev_describing)
    /// takes).
    RebasedCarrier {
        /// The re-based edge whose carrier no longer describes it.
        edge: EdgeKey,
        /// The typed re-certification failure.
        error: CertifyError,
    },
    /// [`Body::mev`](crate::construction::Construct::mev)'s fan site, or either kill door's fan merge
    /// ([`Body::kev`](crate::construction::Construct::kev), [`Body::kev_describing`](crate::construction::Construct::kev_describing)), would move one end of
    /// an **edge with no carrier**
    /// ([`crate::CurveGeom::NoCarrier`]) onto another vertex and not
    /// the other: the moved run holds exactly one of its half-edges.
    /// The re-basing gate refuses it because it cannot ask whether the
    /// moved end lands on the other end's point (the reason, and the
    /// door that would ask, are stated once, in the crate-internal
    /// `Body::certify_rebased_run`'s docs). Raised in the plan phase,
    /// so the body is untouched. A run holding both halves moves both
    /// ends onto the one vertex and is not refused; a fan split that
    /// moves nothing is [`Body::mev_null`](crate::construction::Construct::mev_null), and a merge that moves
    /// nothing is a kill of a null edge.
    ///
    /// Not [`EulerOpError::NoCarrierCurve`], which is an operation
    /// that needs a carrier meeting an edge that has none: this arm is
    /// about the run's shape, one half of a carrier-less edge in it and
    /// the other not, and no operation here asks that edge for a
    /// carrier.
    RebasedNoCarrier {
        /// The carrier-less edge the run would re-base.
        edge: EdgeKey,
    },
    /// [`Body::kev`](crate::construction::Construct::kev)'s fan merge would re-base these certified edges —
    /// the members of the dying vertex's surviving fan — onto the
    /// surviving vertex, and the keys-only kill cannot certify a
    /// carrier there: it takes no band, so it asks no question a band
    /// would answer, and it refuses every merge with a certified
    /// member, one whose two vertices hold one point included. Raised
    /// in the plan phase, so the body is untouched.
    ///
    /// The kill that can is [`Body::kev_describing`](crate::construction::Construct::kev_describing), which takes a
    /// band, and a re-description for any member whose stored carrier
    /// does not describe it at the merged endpoints. Every certified
    /// member is named, in the dying vertex's clockwise orbit order
    /// from the killed edge, because that door's caller needs the
    /// whole list and not its first entry.
    MergeRebasesCarriers {
        /// The certified merged members, in orbit order.
        edges: Vec<EdgeKey>,
    },
    /// [`Body::kev_describing`](crate::construction::Construct::kev_describing) was handed a re-description for an edge
    /// that is not a member of the merged fan: no half of it starts at
    /// the dying vertex once the killed edge is gone, so the merge does
    /// not re-base it (the killed edge itself included).
    NotMergedMember {
        /// The listed edge.
        edge: EdgeKey,
    },
    /// [`Body::kev_describing`](crate::construction::Construct::kev_describing) or [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing)
    /// was handed two re-descriptions for one edge. Named at the second
    /// entry.
    DuplicateRedescription {
        /// The edge listed twice.
        edge: EdgeKey,
    },
    /// A door writing a description ([`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve), the
    /// describing doors' listed specs, and the chord [`Body::mef`](crate::construction::Construct::mef)
    /// mints): an intrinsic (`Intersection`) or `Seam` description's
    /// surface keys do not match the edge's two adjacent faces'
    /// surfaces, or a chart image names neither — the description does
    /// not describe *this* edge's locus (D2: an intersection edge's
    /// surfaces are its adjacent faces'; a seam's surface is on both
    /// sides).
    DescriptionNotAdjacent {
        /// The edge whose description is incoherent with its faces.
        edge: EdgeSubject,
    },
    /// A keys-only re-chart door ([`RechartDoor`]) would leave these
    /// edges described against a surface their faces no longer wear:
    /// each description is adjacency-coherent now and would not be once
    /// the face, loop or run moves, which tier 3 reports at rest as
    /// `DescriptionNotAdjacent`. Every one is named — in edge-arena
    /// order at [`Body::set_face_surface`](crate::construction::Construct::set_face_surface), in the order the door moves
    /// them at the Euler doors — because the caller re-describes the
    /// whole list. The lever is the door's own ([`RechartDoor`]): the
    /// chart a face is re-charted or minted onto, or the face a loop
    /// moves onto; [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) takes a band
    /// and the re-descriptions. Raised in the plan phase, so the body is
    /// untouched.
    RechartStrandsDescriptions {
        /// The door that refuses.
        door: RechartDoor,
        /// The stranded edges.
        edges: Vec<EdgeKey>,
    },
    /// A re-chart door ([`RechartDoor`]) would put these certified
    /// edges — or the certified chord a minting door mints — on a face
    /// whose key their descriptions do not name, and no residual of
    /// theirs is read there, so nothing vouches that they, and the
    /// vertices they end at, lie on its chart: on a plane, tier 3's
    /// `PlanarBoundaryResidual` / `PlanarFaceResidual` at rest. A
    /// keys-only door reads no residual; the describing door,
    /// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing), reads them on a plane
    /// ([`EulerOpError::RechartOffBoundary`]) and not on a curved chart
    /// (`work/restfront/validate-tier3-curved-boundary-containment`,
    /// #638). Every one is named, in the order
    /// [`EulerOpError::RechartStrandsDescriptions`] names them at a
    /// keys-only door, and in the face's cycle order at the describing
    /// one. The lever is the door's own ([`RechartDoor`]). Raised in the
    /// plan phase, so the body is untouched.
    RechartUnvouched {
        /// The door that refuses.
        door: RechartDoor,
        /// The face the move is asked about: the re-charted face, the
        /// face a minting door mints from, or the face a ring moves
        /// onto.
        face: FaceKey,
        /// The certified edges that name no key their face wears after
        /// the move.
        edges: Vec<EdgeKey>,
        /// Whether the chord a minting door mints is among them: it has
        /// no key before the mutation phase.
        chord: bool,
    },
    /// The merge left two faces on one spline record, and an edge between
    /// them is still there after its surgery: described in that record's
    /// chart, it does not certify. Raised on the merge's staged body, so
    /// the caller's is untouched.
    OutlivesMerge {
        /// The edge still there.
        edge: EdgeKey,
        /// The faces it lies between, its plus half's first.
        faces: [FaceKey; 2],
        /// The write gate's refusal.
        error: Box<CertifyError>,
    },
    /// A describing door ([`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing),
    /// [`Body::kef_describing`](crate::construction::Construct::kef_describing), [`Body::kfmrh_describing`](crate::construction::Construct::kfmrh_describing)) was handed
    /// no re-description for these edges, and the move would strand
    /// them as [`EulerOpError::RechartStrandsDescriptions`] names: the
    /// door re-describes nothing by default. Every one is named, in
    /// edge-arena order at the re-chart door and in the order the kill
    /// moves them at a kill. Raised in the plan phase, so the body is
    /// untouched.
    RechartUndescribed {
        /// The door that refuses.
        door: RechartDoor,
        /// The stranded edges no re-description was listed for.
        edges: Vec<EdgeKey>,
    },
    /// A describing door: a boundary moved onto a plane has a certified
    /// edge no key vouches for there with an end, or an interior
    /// certification sample, definitely off that plane — tier 3's
    /// `PlanarFaceResidual` / `PlanarBoundaryResidual`, asked before the
    /// move. Raised in the plan phase, so the body is untouched.
    RechartOffBoundary {
        /// The door that refuses.
        door: RechartDoor,
        /// The face the boundary moves onto.
        face: FaceKey,
        /// The vertex, or the edge whose sample, lies off the plane.
        on: EntityId,
    },
    /// A describing door: a moved boundary's residual against its new
    /// plane escalated (in the sliver band, or poisoned) — the
    /// escalation counterpart of [`EulerOpError::RechartOffBoundary`].
    RechartBoundaryEscalated {
        /// The door that refuses.
        door: RechartDoor,
        /// The face the boundary moves onto.
        face: FaceKey,
        /// The vertex, or the edge whose sample, escalated.
        on: EntityId,
        /// The in-band/poisoned margin diagnostics.
        diag: geom_core::Indeterminate,
    },
    /// A smooth join's two faces would be left on one record, but no
    /// record they wear holds every cell the act moves within ε
    /// ([`crate::Body::one_record_across`]): the input's geometry.
    ClassUnheld {
        /// The class reading's refusal.
        refusal: crate::one_record::ClassUnheld,
    },
    /// A describing kill ([`Body::kef_describing`](crate::construction::Construct::kef_describing),
    /// [`Body::kfmrh_describing`](crate::construction::Construct::kfmrh_describing)) was handed a re-description for an
    /// edge the kill does not move: none of its halves is in the moved
    /// remnant or ring. Raised in the plan phase, so the body is
    /// untouched.
    NotMovedEdge {
        /// The door that refuses.
        door: RechartDoor,
        /// The listed edge.
        edge: EdgeKey,
    },
    /// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) was handed one face
    /// twice. Named at the second entry.
    FaceMovedTwice {
        /// The face listed twice.
        face: FaceKey,
    },
    /// A key or pairing the caller passed does not meet the operator's
    /// precondition on this body: a key that does not resolve, or two
    /// half-edges that are not mates. Raised in the plan phase, so the
    /// body is untouched.
    Argument(BadArgument),
    /// The run's tolerance gives no linear band ([`Band::linear`]'s
    /// refusal, where its arms are derived): a door that certifies or
    /// places reads its margins in that band. Raised before the mutation
    /// phase, so the body is untouched.
    Band(BandError),
    /// [`MevSite::Fan`]'s half-edges start at different vertices — there
    /// is no shared fan to split.
    FanStartMismatch {
        /// The first half-edge.
        he1: HalfEdgeKey,
        /// The second half-edge, starting elsewhere.
        he2: HalfEdgeKey,
    },
    /// The two half-edge arguments belong to different loops where one
    /// loop is required: [`MefSite::Chords`] splits one loop, and
    /// [`Body::kemr`](crate::construction::Construct::kemr) kills an edge occurring twice in one loop (joining
    /// two loops of a face is [`Body::mekr`](crate::construction::Construct::mekr); joining two faces' loops
    /// is not an Euler op at all).
    NotSameLoop {
        /// The first half-edge.
        he1: HalfEdgeKey,
        /// The second half-edge, in a different loop.
        he2: HalfEdgeKey,
    },
    /// A site named a loop that must be [`LoopBoundary::Empty`] but is
    /// not: the `Lone` sites of `mev`/`mef` and the `Empty*` sites of
    /// [`Body::mekr`](crate::construction::Construct::mekr) apply to empty loops only, and [`Body::kvfs`](crate::construction::Construct::kvfs)'s
    /// skeletal face must have an empty outer loop.
    LoopNotEmpty {
        /// The non-empty loop.
        r#loop: LoopKey,
    },
    /// [`Body::kev`](crate::construction::Construct::kev)'s edge is a self-loop — both endpoints are one
    /// vertex, so there is no far vertex to kill and no fan to merge.
    /// `kev` requires distinct end vertices (Mäntylä §9.2.3); a
    /// self-loop edge is killed by [`Body::kef`](crate::construction::Construct::kef) (its two sides border
    /// distinct faces) or [`Body::kemr`](crate::construction::Construct::kemr) (it occurs twice in one loop).
    SelfLoopEdge {
        /// The self-loop edge.
        edge: EdgeKey,
        /// The single vertex both its endpoints name.
        vertex: VertexKey,
    },
    /// A null joint ([`crate::null`]) between two vertices on two stored
    /// points: a joint decides nothing, so its ends sit on one
    /// `PointKey`. Two stored points are joined by a move
    /// ([`Body::fuse`](crate::construction::Construct::fuse)) first.
    JointAcrossPoints {
        /// The joint's start vertex.
        from: VertexKey,
        /// Its end vertex, on another stored point.
        to: VertexKey,
    },
    /// A move of a vertex onto another stored point
    /// ([`Body::fuse`](crate::construction::Construct::fuse)) whose two points are decided apart
    /// in the band: they are two points, not one.
    PointsApart {
        /// The vertex the move would rebind.
        vertex: VertexKey,
        /// The vertex whose stored point it would take.
        onto: VertexKey,
        /// The decided distance's margin.
        margin: geom_core::MarginDiag,
    },
    /// A move of a vertex onto another stored point
    /// ([`Body::fuse`](crate::construction::Construct::fuse)) whose distance between the two
    /// points escalates: inside the band, neither one point nor two.
    PointsUndecided {
        /// The vertex the move would rebind.
        vertex: VertexKey,
        /// The vertex whose stored point it would take.
        onto: VertexKey,
        /// The escalated margin's diagnostics.
        diag: geom_core::Indeterminate,
    },
    /// Two distinct loops are required but one loop was found:
    /// [`Body::mekr`](crate::construction::Construct::mekr)'s target and ring anchors name the same loop
    /// (`mekr` joins two *distinct* loops of a face), or
    /// [`Body::kef`](crate::construction::Construct::kef)'s edge occurs twice in one loop — killing such an
    /// edge splits the loop instead of merging two faces, which is
    /// [`Body::kemr`](crate::construction::Construct::kemr)'s job.
    SameLoop {
        /// The loop named twice.
        r#loop: LoopKey,
    },
    /// [`Body::mekr`](crate::construction::Construct::mekr)'s two loops belong to different faces — `mekr`
    /// merges loops of a single face.
    NotSameFace {
        /// The target-side loop.
        target: LoopKey,
        /// The ring-side loop, in a different face.
        ring: LoopKey,
    },
    /// [`Body::set_null_face_pair`](crate::construction::Construct::set_null_face_pair)'s record names a loop that is not
    /// the marked face's own — neither its outer loop nor one of its
    /// rings. A null face is one face's two coincident loops
    /// ([`crate::null`]), so such a record describes none.
    NullPairForeignLoop {
        /// The face the record would mark.
        face: FaceKey,
        /// The first role loop, in declaration order, that `face` does
        /// not hold.
        r#loop: LoopKey,
    },
    /// A loop named as a ring is its face's outer loop:
    /// [`Body::mekr`](crate::construction::Construct::mekr)'s ring argument, [`Body::ring_move`](crate::construction::Construct::ring_move)'s ring, and
    /// [`Body::mfkrh`](crate::construction::Construct::mfkrh)'s ring must be interior loops (members of
    /// [`crate::Face::rings`]).
    RingIsOuter {
        /// The loop that is an outer loop, not a ring.
        r#loop: LoopKey,
    },
    /// Two distinct faces are required but one face was found:
    /// [`Body::kfmrh`](crate::construction::Construct::kfmrh)'s two face arguments are the same face (the
    /// connected sum needs two distinct faces), or [`Body::kef`](crate::construction::Construct::kef)'s
    /// edge's two halves lie in different loops of ONE face — there is
    /// no second face to kill. (That configuration is what
    /// [`Body::kfmrh`](crate::construction::Construct::kfmrh) on two ADJACENT faces leaves behind: the shared
    /// edge's other half ends up in the demoted ring. Kill such an edge
    /// with [`Body::kev`](crate::construction::Construct::kev) when its endpoints are distinct — or
    /// [`Body::kev_describing`](crate::construction::Construct::kev_describing), where the far vertex's merged fan
    /// carries certified edges; the
    /// self-loop variant has no direct one-op killer — promote the ring
    /// back out with [`Body::mfkrh`](crate::construction::Construct::mfkrh), then [`Body::kef`](crate::construction::Construct::kef).)
    SameFace {
        /// The face named twice.
        face: FaceKey,
    },
    /// The two faces lie in different shells where one shell is
    /// required. Since M3 PR 1 [`Body::kfmrh`](crate::construction::Construct::kfmrh) **accepts** cross-shell
    /// faces (same solid) as its shell-fusion form and no longer fires
    /// this; [`Body::ring_move`](crate::construction::Construct::ring_move) still only reparents within one shell
    /// (cross-shell ring re-homing has no ch. 14/15 consumer — a ring
    /// moves between faces of one shell after splits change
    /// containment).
    CrossShell {
        /// The first face (ring_move's source face).
        f1: FaceKey,
        /// The second face, in a different shell.
        f2: FaceKey,
    },
    /// A face that must be ring-free still has rings: [`Body::kfmrh`](crate::construction::Construct::kfmrh)'s
    /// `f2` and [`Body::kef`](crate::construction::Construct::kef)'s dying face are demoted/killed whole, and
    /// [`Body::kvfs`](crate::construction::Construct::kvfs)'s single face must be the bare skeletal face — in
    /// every case the caller must move rings off first (via
    /// [`Body::ring_move`](crate::construction::Construct::ring_move); for `kef`, killing the mate half kills the
    /// other side instead, which may already be ring-free).
    FaceHasRings {
        /// The face with rings.
        face: FaceKey,
    },
    /// [`Body::kvfs`](crate::construction::Construct::kvfs)'s solid does not have exactly one shell — the
    /// skeletal `mvfs` state it inverts has one.
    SolidNotSingleShell {
        /// The non-skeletal solid.
        solid: SolidKey,
        /// How many shells it has (≠ 1).
        shells: usize,
    },
    /// [`Body::kvfs`](crate::construction::Construct::kvfs)'s solid's shell does not have exactly one face —
    /// the skeletal `mvfs` state it inverts has one.
    ShellNotSingleFace {
        /// The non-skeletal shell.
        shell: ShellKey,
        /// How many faces it has (≠ 1).
        faces: usize,
    },
    /// An operation requiring a certified carrier met an edge with no
    /// carrier ([`crate::null`]): the referenced curve entry is
    /// [`crate::CurveGeom::NoCarrier`] (a null edge, a null joint or a
    /// self-loop with no circle stated), which has no carrier by
    /// type. Fired by [`Body::split_edge`](crate::construction::Construct::split_edge) (nothing to split), by
    /// the sweep upgrade paths (nothing to upgrade), and by
    /// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) on a listed carrier-less edge
    /// (its first description mints its rows, which is
    /// [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve)'s).
    NoCarrierCurve {
        /// The carrier-less curve entry.
        curve: CurveKey,
    },
    /// [`Body::split_edge`](crate::construction::Construct::split_edge)'s parameter is **definitely not interior**
    /// to the edge's certified interval: the span's reading of it
    /// (`geom_brep::curve_pair::Span::place_param_read`) puts it at an end,
    /// by its chord, or past one. Splitting at an endpoint (or
    /// outside the interval) is refused — the split point must be a
    /// genuinely interior locus point.
    SplitParamNotInterior {
        /// The edge whose interval excludes the parameter.
        edge: EdgeKey,
        /// The sub-span's verdict: within the zero band of an end, with
        /// the margin it classified, or definitely outside the edge.
        verdict: geom_brep::recourse::Refused,
    },
    /// [`Body::split_edge`](crate::construction::Construct::split_edge)'s interiority test escalated: a sub-span
    /// margin fell in the tolerance band (the split point is
    /// indistinguishable from an endpoint at this ε) or was poisoned.
    /// Q1 trilean discipline — in-band never silently rounds to either
    /// verdict.
    SplitParamEscalated {
        /// The edge being split.
        edge: EdgeKey,
        /// The in-band/poisoned margin diagnostics.
        diag: geom_core::Indeterminate,
    },
    /// [`Body::split_edge`](crate::construction::Construct::split_edge) of a smooth edge — a tangency, or a pair its
    /// faces under-determine (`OnPair`): whether a child stays smooth
    /// along its own span is in band, at a station of the must-carry
    /// rule over the child
    /// (a first-order [`geom_brep::WedgeRung`]).
    ///
    /// Unreached for a tangency: the dihedral escalates on its arm only
    /// over a child whose extent lies inside the band, and the
    /// interiority gate refuses such a child first; along a ruling, the
    /// tangent edge the kernel's doors mint, both normals are constant,
    /// so a child station reads the dihedral the parent's certificate
    /// read. A pair's certificate is incidence alone, so over a pair's
    /// child this is the rule's own answer.
    SplitSmoothEscalated {
        /// The edge being split.
        edge: EdgeKey,
        /// The deciding station's diagnostic.
        diag: geom_core::Indeterminate,
    },
    /// [`Body::split_edge`](crate::construction::Construct::split_edge) of a smooth edge (a tangency or a pair):
    /// whether the two faces curve apart along a child or share their
    /// curvature there is in band (`geom_brep::WedgeRead::SecondOrder`,
    /// [`geom_brep::WedgeRung::Bend`]). The rule meters
    /// the sagitta over the child's own extent, so a short child can be
    /// in band where its parent was jet-determinate: the child is
    /// certifiable as neither the tangency nor the pair (D4 ¶3).
    SplitSmoothBendEscalated {
        /// The edge being split.
        edge: EdgeKey,
        /// The sagitta's diagnostic.
        diag: geom_core::Indeterminate,
    },
    /// [`Body::split_edge`](crate::construction::Construct::split_edge) of a smooth edge (a tangency or a pair):
    /// every station of the must-carry rule over a child reads the join
    /// smooth, and the kernel holds no bound that carries that class
    /// across the child between them ([`geom_brep::MustCarryRung::Span`]):
    /// a limit of the kernel, which no move of the faces reaches.
    SplitSmoothUnspanned {
        /// The edge being split.
        edge: EdgeKey,
        /// The reading's diagnostic.
        diag: geom_core::Indeterminate,
        /// The cap of the kernel's that ran out, where one did.
        spent: Option<geom_core::work::RanOut>,
    },
    /// [`Body::split_edge`](crate::construction::Construct::split_edge) of a smooth edge (a tangency or a pair): a
    /// station of the must-carry rule over a child reads the two faces
    /// at a corner ([`geom_brep::MustCarryRefusal::Refuted`]), against
    /// the smooth join the parent's description states.
    ///
    /// Unreached for a tangency, for the reason
    /// [`Self::SplitSmoothEscalated`] is: a child's arm is no longer
    /// than its parent's, so a station the certified parent holds smooth
    /// cannot read definitely transverse. Over a pair's child, whose
    /// parent certified incidence alone, it is the rule's own answer.
    SplitSmoothRefuted {
        /// The edge being split.
        edge: EdgeKey,
        /// The readings that disagree, where a child reads smooth at one
        /// station or the contact reader disagrees with them ([`geom_brep::MustCarryRefusal::Mixed`]);
        /// `None` where every station reads a corner.
        mixed: Option<geom_brep::MixedStations>,
    },
    /// [`Body::describe_at_rest`](crate::construction::Construct::describe_at_rest) of an edge between two distinct
    /// surfaces: a station of the must-carry rule over it is in band
    /// ([`geom_brep::reask_pair`]), certifiable as neither the pair nor
    /// what its surfaces would determine.
    RestJoinUndecided {
        /// The edge being described.
        edge: EdgeKey,
        /// The deciding station's diagnostic.
        diag: geom_core::Indeterminate,
    },
    /// [`Body::describe_at_rest`](crate::construction::Construct::describe_at_rest) of an edge between two distinct
    /// surfaces: the must-carry rule over it reads a corner at one
    /// station and smooth at its neighbour (D2's mixed edge).
    RestJoinMixed {
        /// The edge being described.
        edge: EdgeKey,
        /// The readings that disagree ([`geom_brep::MixedStations`]).
        stations: geom_brep::MixedStations,
    },
    /// [`Body::split_edge`](crate::construction::Construct::split_edge) could not carry a parent half-edge's stored
    /// **pcurve row** across the split: the parent's chart image,
    /// restricted to a child's sub-interval, failed the certification
    /// the whole image passed. Raised before any mutation, so the body
    /// is untouched, never a licence to leave the face half-minted
    /// (`crate::pcurves::split_cache`). At the band the parent's row
    /// was certified at, a covered chart lane that refuses here is a
    /// defect. At a tighter band it need not be: a fitted-grade row's
    /// check 4 reads the whole carrier, so it can refuse a child
    /// typed.
    PcurveSplit {
        /// The edge being split.
        edge: EdgeKey,
        /// The parent half-edge whose row was being restricted.
        half_edge: HalfEdgeKey,
        /// The typed certification failure, nested whole.
        error: geom_brep::PcurveCertifyError,
    },
    /// [`Body::split_edge`](crate::construction::Construct::split_edge): the one joint decision
    /// (`crate::pcurves::decide_joint`) decided no element for the joint
    /// between the two children of a half-edge's row. The gap there is
    /// zero, and a zero gap meets the image's own orbit point at any
    /// lever (the near-pole read, `crate::pcurves::lever_periods`), so a
    /// short lever alone no longer refuses: what refuses is a reading
    /// the band cannot decide (`diag` is `Some`), or a decided miss
    /// (`None`) of a channel the near-pole read does not serve. The
    /// split writes no element nothing decided. Raised before any
    /// mutation, so the body is untouched.
    SplitJointUndecided {
        /// The edge being split.
        edge: EdgeKey,
        /// The parent half-edge whose joint was not decided.
        half_edge: HalfEdgeKey,
        /// The escalated mark's in-band/poisoned margin diagnostics,
        /// where one escalated.
        diag: Option<geom_core::Indeterminate>,
    },
    /// [`Body::kev_describing`](crate::construction::Construct::kev_describing): the turn a general unsplice crosses a
    /// killed half whole by is not decided at the door's band, so the
    /// joint the kill bridges across it has no element to write. Either
    /// whether the half's ends meet escalated, or they meet and the
    /// joint decision there missed: a mark or a near-pole offset at the
    /// vertex escalated, or the gap reads on a mark and is decided off
    /// every orbit point the near-pole read tries at the vertex's lever.
    /// Raised in the plan phase, so the body is untouched.
    KillTurnUndecided {
        /// The killed half-edge whose turn was not decided.
        half_edge: HalfEdgeKey,
        /// The escalated margin's in-band/poisoned diagnostics, where
        /// one escalated; `None` where the joint decision decided a
        /// miss.
        diag: Option<geom_core::Indeterminate>,
    },
    /// [`Body::mev`](crate::construction::Construct::mev), [`Body::mef`](crate::construction::Construct::mef) or [`Body::mekr`](crate::construction::Construct::mekr) would add a
    /// half-edge to a face the site mint re-mints — one whose **pcurve
    /// rows are complete**, or complete but for the loops a null edge
    /// holds open — and a row it needs cannot be minted under the
    /// operators' `Decide` bound ([`crate::pcurves::SiteRowRefusal`]: a
    /// complete face on a spline chart, the fitted frontier, or a
    /// half-edge of a loop the op re-mints does not resolve). Raised
    /// before any mutation, so the body is untouched — these three
    /// operators leave no complete face half-minted. Also raised by [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve) on a
    /// null edge's first description, which re-mints the faces the
    /// edge's halves are on through the same site mint, where a
    /// half-edge of such a face does not resolve.
    PcurveMint {
        /// The face whose rows were being re-minted: the face the new
        /// half-edge would join (for `mef`'s new face, the face it is
        /// carved from), or a face a described null edge's half is on.
        face: FaceKey,
        /// Why the row cannot be minted.
        refusal: crate::pcurves::SiteRowRefusal,
    },
    /// [`Body::kfmrh`](crate::construction::Construct::kfmrh)'s two faces lie in different **solids**. The
    /// cross-shell form (M3 PR 1) fuses two shells of one solid; fusing
    /// across solids is the boolean pipeline's combine step (M3 PRs
    /// 4–5), not an Euler surgery.
    CrossSolid {
        /// The first face.
        f1: FaceKey,
        /// The second face, in a different solid.
        f2: FaceKey,
    },
    /// [`Body::move_shells_to_new_solid`](crate::construction::Construct::move_shells_to_new_solid)'s list is empty: a solid
    /// with no shells is not a solid (tier 1's arity floor), so there
    /// is nothing to mint.
    NoShellsNamed,
    /// [`Body::move_shells_to_new_solid`](crate::construction::Construct::move_shells_to_new_solid)'s list names one shell
    /// twice — a caller desync, refused rather than resolved by list
    /// order.
    ShellRepeated {
        /// The shell named more than once.
        shell: ShellKey,
    },
    /// [`Body::move_shells_to_new_solid`](crate::construction::Construct::move_shells_to_new_solid)'s shells do not all belong
    /// to one solid: the op re-partitions ONE solid's shells, and a
    /// list spanning two has no single source solid to split from.
    ShellsAcrossSolids {
        /// The first shell, in the solid the op would split.
        shell: ShellKey,
        /// A later shell, in a different solid.
        other: ShellKey,
    },
    /// [`Body::move_shells_to_new_solid`](crate::construction::Construct::move_shells_to_new_solid) would move EVERY shell of
    /// its source solid, leaving it with none — tier 1's arity floor
    /// again, on the solid that stays behind.
    SolidWouldEmpty {
        /// The solid that would be left without shells.
        solid: SolidKey,
    },
    /// A [`FaceSurface`] spec on `face`'s own chart states a
    /// [`crate::entity::Face::sense`] other than the one
    /// [`Body::resolve_face_surface`] derives there. Raised in the plan
    /// phase of [`Body::mef`](crate::construction::Construct::mef), [`Body::mfkrh`](crate::construction::Construct::mfkrh) and
    /// [`Body::set_face_surface`](crate::construction::Construct::set_face_surface), so the body is untouched.
    SenseContradictsChart {
        /// The face whose chart the spec lands on: the parent of a
        /// minted face, or the face re-charted in place.
        face: FaceKey,
        /// The bit the spec stated.
        stated: bool,
        /// The bit the operator derives on that chart.
        derived: bool,
    },
    /// A [`FaceSurface::New`] spec names an approximating surface: one
    /// reaches a face only with its certificate, through
    /// [`FaceSurface::Slot`] ([`crate::SurfaceSlot`]'s doors). Raised in
    /// the plan phase, so the body is untouched.
    ApproxUncertified,
    /// A face that is a blend's support would go to another surface, and
    /// the blend's band, described by the surface that its support wears
    /// (C7), does not name that one. A glue ([`Body::one_record`]) restates
    /// the band and refuses where it does not certify; the other doors that
    /// change a face's surface restate none.
    /// Raised in the plan phase, so the body is untouched.
    BandUnrestated {
        /// The blend's face.
        band: FaceKey,
        /// The face that is its support, which the act would move.
        support: FaceKey,
        /// Why the band is not restated on the other surface.
        why: BandUnrestated,
    },
}

/// Why a blend's band is not restated on the surface its support goes to
/// ([`EulerOpError::BandUnrestated`]).
#[derive(Clone, Debug, PartialEq)]
pub enum BandUnrestated {
    /// The door moves the face and restates no band.
    NotAsked,
    /// Another face along the same foot stays on the old surface, and one
    /// description serves both.
    FootStays {
        /// The face that stays.
        face: FaceKey,
    },
    /// The scalar certifies no fit
    /// ([`crate::AtRestPolicy::offset_fit_lane`]).
    NoCertifier,
    /// The band does not certify against the other surface.
    Uncertified {
        /// The certificate's refusal.
        error: Box<geom_brep::OffsetFitError>,
    },
}

impl core::fmt::Display for BandUnrestated {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotAsked => f.write_str("is not moved with it"),
            Self::FootStays { face } => {
                write!(f, "runs along face {face} too, which stays where it is")
            }
            Self::NoCertifier => f.write_str("cannot be certified there in this arithmetic"),
            Self::Uncertified { .. } => f.write_str("does not hold there within the tolerance"),
        }
    }
}

/// **The ending of a sized reading the band left undecided, at `at`**: a
/// build's names the operation's inputs where the margin could not be read;
/// any other door's reads stored geometry, and says whose fault that may be.
fn undecided_ending(diag: &geom_core::Indeterminate, lever: &str, at: ReadAt) -> String {
    if at.is_build() {
        diag.ending(lever)
    } else {
        diag.ending_noted(lever, geom_brep::recourse::unreadable_margin_note(at))
    }
}

/// The ending of an edge whose stations disagree, after its joint: the
/// lever at first order, else the defect of the stored body it was read off.
fn stations_after(
    stations: geom_brep::dihedral::MixedStations,
    lever: &'static str,
    at: Option<ReadAt>,
) -> String {
    // reads-at: at_rest — a stored body is at rest at every run door
    geom_brep::recourse::at_rest(at)
        .map(|at| {
            let defect = geom_brep::recourse::defect_ending(at);
            format!(
                ". {}",
                stations.ending(format_args!("Recourse: {lever}"), defect)
            )
        })
        .unwrap_or_default()
}

impl EulerOpError {
    /// This refusal's text, a certification refusal's ending read at `at`
    /// ([`CertifyError::render`]): the door that reports the refusal
    /// decides where it is read, the STEP import door with the file's
    /// ε_in. So is every arm that ends in a defect, an unreadable margin's
    /// note or a decision's ending. Its `Display` is the payload alone.
    #[must_use]
    pub fn render(&self, at: impl Into<ReadAt>) -> String {
        self.text(Some(at.into()))
    }

    /// The text ended at `at`, or the payload alone where it is `None`.
    fn text(&self, at: Option<ReadAt>) -> String {
        use geom_brep::recourse::read_at;
        match self {
            Self::DescriptionUncertified { edge, error } => {
                format!(
                    "{edge}'s description does not certify: {}",
                    read_at(error, at)
                )
            }
            Self::RebasedCarrier { edge, error } => format!(
                "re-based edge {edge:?} would keep a carrier its endpoint left: {}",
                read_at(error, at)
            ),
            Self::RebasedNoCarrier { edge } => format!(
                "the moved run re-bases one end of carrier-less edge {edge:?} and not the other, \
                 and the re-basing gate cannot ask whether the moved end lands on the \
                 other's point (the split that moves nothing is mev_null; the merge that \
                 moves nothing is a kill of the null edge itself)"
            ),
            Self::MergeRebasesCarriers { edges } => format!(
                "kev: the fan merge re-bases certified edges {edges:?} onto the surviving \
                 vertex, and the keys-only kill takes no band to certify them there. \
                 Recourse: re-describe those edges at the surviving vertex, or kill the edge's \
                 other end where it meets no other edge (kev_describing takes their \
                 re-descriptions under a band, and kev on the other half kills the other end)"
            ),
            Self::NotMergedMember { edge } => format!(
                "kev_describing: edge {edge:?} is not a member of the merged fan, so the \
                 merge gives it nothing to re-describe"
            ),
            Self::DuplicateRedescription { edge } => {
                format!("edge {edge:?} is re-described twice")
            }
            Self::DescriptionNotAdjacent { edge } => {
                format!(
                    "{edge}: its description names surfaces that are not its two faces' \
                     surfaces (D2 adjacency coherence). Recourse: describe it against the \
                     surfaces its faces wear"
                )
            }
            Self::RechartStrandsDescriptions { door, edges } => door.strands(edges),
            Self::RechartUnvouched {
                door,
                face,
                edges,
                chord,
            } => door.unvouched(*face, edges, *chord),
            Self::RechartUndescribed { door, edges } => format!(
                "{}: the move would leave edges {edges:?} described against a surface their \
                 faces no longer wear, and no re-description is listed for them ({} states \
                 their stored descriptions on the moved charts)",
                door.name(),
                door.carried()
            ),
            Self::ClassUnheld { refusal } => refusal.to_string(),
            Self::OutlivesMerge {
                edge,
                faces: [plus, minus],
                error,
            } => format!(
                "edge {edge:?} between faces {plus:?} and {minus:?}, left on one spline \
                 surface, is still there after the merge and cannot be described in that \
                 surface's chart: {error}"
            ),
            Self::RechartOffBoundary { door, face, on } => format!(
                "{}: face {face:?}'s boundary does not lie on the plane it moves onto ({on} is \
                 off it)",
                door.name()
            ),
            Self::RechartBoundaryEscalated {
                door,
                face,
                on,
                diag,
            } => format!(
                "{}: whether face {face:?}'s boundary lies on the plane it moves onto is \
                 undecided at {on}: {}",
                door.name(),
                diag.payload()
            ),
            Self::NotMovedEdge { door, edge } => format!(
                "{}: edge {edge:?} is listed for re-description, and the kill moves none of \
                 its halves. Recourse: list only edges with a half in the moved boundary",
                door.name()
            ),
            Self::FaceMovedTwice { face } => {
                format!("set_face_surfaces_describing: face {face:?} is moved twice")
            }
            Self::Argument(bad) => bad.to_string(),
            Self::Band(e) => e.to_string(),
            Self::FanStartMismatch { he1, he2 } => format!(
                "mev fan: half-edges {he1:?} and {he2:?} start at different \
                 vertices"
            ),
            Self::NotSameLoop { he1, he2 } => format!(
                "half-edges {he1:?} and {he2:?} belong to different loops \
                 (one loop required)"
            ),
            Self::LoopNotEmpty { r#loop } => format!(
                "empty-loop site: loop {loop:?} is not an empty loop",
                loop = r#loop
            ),
            Self::SelfLoopEdge { edge, vertex } => format!(
                "kev: edge {edge:?} is a self-loop at vertex {vertex:?} — kev \
                 needs distinct end vertices (kill a self-loop edge with kef \
                 or kemr)"
            ),
            Self::JointAcrossPoints { from, to } => format!(
                "a null joint from {from:?} to {to:?} runs between two stored points; a joint's \
                 ends sit on one, and two are joined by a move first"
            ),
            Self::PointsApart {
                vertex,
                onto,
                margin,
            } => format!(
                "{vertex:?} and {onto:?} are two points, decided apart (margin {margin:e}): \
                 they are not joined. {}",
                geom_core::move_recourse!("so the two points meet")
            ),
            Self::PointsUndecided { vertex, onto, diag } => format!(
                "whether {vertex:?} and {onto:?} are one point is not decided: {}. {}",
                diag.payload(),
                geom_core::move_recourse!("so the two points meet or stand clearly apart")
            ),
            Self::SameLoop { r#loop } => format!(
                "two distinct loops required, but both sides name loop \
                 {loop:?} (mekr joins two loops of a face; kef on an edge \
                 occurring twice in one loop is kemr's job)",
                loop = r#loop
            ),
            Self::NotSameFace { target, ring } => format!(
                "mekr: loops {target:?} and {ring:?} belong to different \
                 faces"
            ),
            Self::NullPairForeignLoop { face, r#loop } => format!(
                "a null-face record on face {face:?} names loop {loop:?}, which is not \
                 that face's outer loop or one of its rings (a null face is one face's \
                 two coincident loops)",
                loop = r#loop
            ),
            Self::RingIsOuter { r#loop } => format!(
                "loop {loop:?} is its face's outer loop, not a ring",
                loop = r#loop
            ),
            Self::SameFace { face } => format!(
                "two distinct faces required, but both sides name face \
                 {face:?} (kfmrh sums two faces; kef on an edge interior to \
                 one face has no face to kill — see kev and kev_describing)"
            ),
            Self::CrossShell { f1, f2 } => format!(
                "faces {f1:?} and {f2:?} lie in different shells \
                 (ring_move reparents a ring within one shell only; \
                 cross-shell face merging is kfmrh's shell-fusion form)"
            ),
            Self::FaceHasRings { face } => format!(
                "face {face:?} still has rings and must be ring-free here \
                 (move them off with ring_move first)"
            ),
            Self::SolidNotSingleShell { solid, shells } => format!(
                "kvfs: solid {solid:?} has {shells} shells, not the skeletal \
                 single shell"
            ),
            Self::ShellNotSingleFace { shell, faces } => format!(
                "kvfs: shell {shell:?} has {faces} faces, not the skeletal \
                 single face"
            ),
            Self::NoCarrierCurve { curve } => format!(
                "curve {curve:?} has no carrier (by type); the operation \
                 requires a certified carrier"
            ),
            // The split's two interiority arms are one decision, so both
            // end in its one ending; every door that splits an edge at a
            // crossing (the split, the blend, the Boolean) forwards them
            // whole.
            Self::SplitParamNotInterior { verdict, .. } => format!(
                "{}{}",
                match verdict {
                    geom_brep::recourse::Refused::Zero(_) => format!(
                        "a crossing is not shown strictly inside its edge (margin {} m from an \
                         end)",
                        verdict.margin().readable()
                    ),
                    geom_brep::recourse::Refused::Negative { .. } => {
                        "a crossing lands outside its edge".to_owned()
                    }
                },
                at.map(|at| format!(". {}", crate::split::split_param_ending(verdict.arm(), at)))
                    .unwrap_or_default()
            ),
            Self::SplitParamEscalated { diag, .. } => geom_brep::recourse::undecided_at(
                diag,
                geom_brep::edge_crossing::CROSSING_INTERIOR,
                at.map(|at| {
                    crate::split::split_param_ending(
                        geom_brep::recourse::RefusedArm::Undecided(diag),
                        at,
                    )
                }),
            )
            .to_string(),
            Self::SplitSmoothEscalated { diag, .. } => geom_brep::recourse::undecided_at(
                diag,
                "whether a piece of a split smooth edge stays smooth along its span",
                at.map(|at| undecided_ending(diag, crate::split::SMOOTH_PIECE_LEVER, at)),
            )
            .to_string(),
            Self::SplitSmoothUnspanned { diag, spent, .. } => geom_brep::recourse::undecided_at(
                diag,
                "whether a piece of a split smooth edge stays smooth between the points it is \
                 read at",
                at.map(|at| geom_brep::recourse::span_ending(diag, *spent, at)),
            )
            .to_string(),
            Self::SplitSmoothBendEscalated { diag, .. } => geom_brep::recourse::undecided_at(
                diag,
                "whether the faces of a piece of a split smooth edge curve apart along it \
                     or share their curvature there",
                at.map(|at| undecided_ending(diag, crate::split::SMOOTH_PIECE_LEVER, at)),
            )
            .to_string(),
            Self::SplitSmoothRefuted {
                mixed: Some(stations),
                ..
            } => format!(
                "along a piece of a split smooth edge, {stations}{}",
                stations_after(*stations, crate::split::SMOOTH_PIECE_LEVER, at)
            ),
            Self::SplitSmoothRefuted { mixed: None, .. } => format!(
                "a piece of a split smooth edge reads a corner at every station along it, against \
                 the smooth join the edge states, so what that piece is cannot be said. \
                 Recourse: {}",
                crate::split::SMOOTH_PIECE_LEVER
            ),
            Self::RestJoinUndecided { diag, .. } => geom_brep::recourse::undecided_at(
                diag,
                "whether the faces along an edge at rest meet smoothly or at a corner",
                at.map(|at| undecided_ending(diag, REST_JOIN_LEVER, at)),
            )
            .to_string(),
            Self::RestJoinMixed { stations, .. } => format!(
                "along an edge at rest, {stations}{}",
                stations_after(*stations, REST_JOIN_LEVER, at)
            ),
            Self::PcurveSplit {
                edge,
                half_edge,
                error,
            } => format!(
                "split_edge: on edge {edge:?}, half-edge {half_edge:?}'s stored pcurve \
                 row does not re-certify over a child's sub-interval: {}",
                // A stored row re-certified over a child is the
                // split's own construction, ended at a build at every
                // run door that reports the split.
                // reads-at: build — a stored row re-certified over a child is the split's
                // construction, ended at a build
                read_at(error, geom_brep::recourse::at_build(at))
            ),
            Self::SplitJointUndecided {
                edge,
                half_edge,
                diag,
            } => format!(
                "split_edge: on edge {edge:?}, the joint between half-edge {half_edge:?}'s two \
                 children is not decided at the split point: {}. Recourse: split at a \
                 parameter farther from the chart's axis, or move the geometry",
                diag.as_ref().map_or_else(
                    || "the point's lever is too short to tell one azimuth period from the next"
                        .to_owned(),
                    |d| d.payload().to_string()
                )
            ),
            Self::KillTurnUndecided { half_edge, diag } => format!(
                "kev_describing: the turn of killed half-edge {half_edge:?} across its carrier \
                 is not decided: {}. Recourse: kill the edge at a tolerance that decides its \
                 ends, or move the geometry",
                diag.as_ref().map_or_else(
                    || "its ends meet, but at a lever too short to tell one azimuth period from \
                        the next"
                        .to_owned(),
                    |d| d.payload().to_string()
                )
            ),
            Self::PcurveMint { face, refusal } => format!(
                "the operator would add a half-edge to face {face:?}, whose pcurve rows are \
                 complete, and cannot mint its row: {refusal}"
            ),
            Self::CrossSolid { f1, f2 } => format!(
                "kfmrh: faces {f1:?} and {f2:?} lie in different solids \
                 (cross-solid fusion is the boolean combine step, not an \
                 Euler surgery)"
            ),
            Self::NoShellsNamed => "move_shells_to_new_solid: no shells named, and a solid with \
                                    no shells is not a solid"
                .to_owned(),
            Self::ShellRepeated { shell } => format!(
                "move_shells_to_new_solid: shell {shell:?} is named more than once \
                 (caller desync)"
            ),
            Self::ShellsAcrossSolids { shell, other } => format!(
                "move_shells_to_new_solid: shells {shell:?} and {other:?} lie in \
                 different solids (the op re-partitions one solid's shells)"
            ),
            Self::SolidWouldEmpty { solid } => format!(
                "move_shells_to_new_solid: moving every shell of solid {solid:?} \
                 would leave it with none"
            ),
            Self::SenseContradictsChart {
                face,
                stated,
                derived,
            } => format!(
                "the face-surface spec lands on face {face:?}'s chart and states sense \
                 {stated}, where the operator derives {derived} on that chart"
            ),
            Self::ApproxUncertified => crate::UncertifiedApprox.to_string(),
            Self::BandUnrestated { band, support, why } => format!(
                "face {support} would move to another surface, and the blend at face \
                 {band}, which was made against it, {why}. Recourse: do this first, then blend"
            ),
        }
    }
}

/// A key or pairing an Euler operator's caller passed that does not
/// meet the operator's precondition on this body
/// ([`EulerOpError::Argument`]). Each states the fact and nothing else:
/// the caller knows where its keys came from, and the operator does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BadArgument {
    /// A key the caller passed does not resolve in this body: a key kept
    /// past the kill that removed it, or another body's.
    Stale {
        /// The argument the key was passed as.
        role: &'static str,
        /// The key, wrapped with its kind.
        key: EntityId,
    },
    /// A geometry key the caller passed (a [`FaceSurface::Shared`]
    /// surface) does not resolve in this body.
    StaleGeometry {
        /// The argument the key was passed as.
        role: &'static str,
        /// The key, wrapped with its kind.
        key: GeomRef,
    },
    /// [`Body::kemr`](crate::construction::Construct::kemr)'s two half-edges are not the two halves of one
    /// edge: they are equal, or name two edges.
    NotMates {
        /// The first half-edge.
        he1: HalfEdgeKey,
        /// The second half-edge.
        he2: HalfEdgeKey,
    },
    /// [`Body::fuse`](crate::construction::Construct::fuse)'s `keep` is
    /// neither end of its joint.
    NotAJointEnd {
        /// The vertex the caller named to keep.
        keep: VertexKey,
        /// The joint's two ends.
        ends: [VertexKey; 2],
    },
}

impl fmt::Display for BadArgument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stale { role, key } => {
                write!(
                    f,
                    "the {role} argument, {key}, does not resolve in this body"
                )
            }
            Self::StaleGeometry { role, key } => {
                write!(
                    f,
                    "the {role} argument, {key}, does not resolve in this body"
                )
            }
            Self::NotMates { he1, he2 } => write!(
                f,
                "half-edges {he1} and {he2} are not the two halves of one edge"
            ),
            Self::NotAJointEnd {
                keep,
                ends: [from, to],
            } => write!(
                f,
                "vertex {keep} is neither end of the joint from {from} to {to}"
            ),
        }
    }
}

impl EulerOpError {
    /// This refusal as a kernel driver receives it from an operator it
    /// called with keys it read out of the body or minted itself: the
    /// refusal, passed through, where it is a fact about the operation.
    ///
    /// # Panics
    ///
    /// On [`EulerOpError::Argument`]: a driver that passes a key the body
    /// does not hold, or two half-edges that are not mates, has lost
    /// track of its own keys, which is a kernel bug and not the user's
    /// input.
    #[must_use]
    #[track_caller]
    pub fn from_driver(self) -> Self {
        if let Self::Argument(bad) = &self {
            unreachable!(
                "a kernel driver passed an Euler operator a bad argument ({bad}): a driver's \
                 keys are ones it read out of the body or minted, so they resolve"
            );
        }
        self
    }
}

/// The payload alone: the ending is read at the door that reports the
/// refusal ([`EulerOpError::render`]).
impl fmt::Display for EulerOpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text(None))
    }
}

impl geom_brep::recourse::Ended for EulerOpError {
    fn ended(&self, at: ReadAt) -> String {
        self.render(at)
    }
}

impl std::error::Error for EulerOpError {}

/// One sample of every [`EulerOpError`] variant, in declaration
/// order — the crate's single such array.
///
/// The index and the count are the compiler's: `EulerOpErrorKind` is
/// derived from the enum, so a variant added without a sample fails
/// by name here and nothing restates the enum. The two derives'
/// agreement on order — `from(err) as usize` is the declaration index
/// and `iter()` walks the same sequence — is asserted here rather
/// than by each caller, so a row that consumes this array inherits
/// the guarantee instead of quietly relying on another row for it.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) fn every_euler_op_error_once()
-> [EulerOpError; <EulerOpErrorKind as strum::EnumCount>::COUNT] {
    use strum::{EnumCount as _, IntoEnumIterator as _};
    let he = HalfEdgeKey::default();
    let lp = LoopKey::default();
    let fc = FaceKey::default();
    let ek = EdgeKey::default();
    let vk = VertexKey::default();
    let errors = [
        EulerOpError::DescriptionUncertified {
            edge: EdgeSubject::Keyed(ek),
            error: CertifyError::Unimplemented,
        },
        EulerOpError::RebasedCarrier {
            edge: ek,
            error: CertifyError::Unimplemented,
        },
        EulerOpError::RebasedNoCarrier { edge: ek },
        EulerOpError::MergeRebasesCarriers { edges: vec![ek] },
        EulerOpError::NotMergedMember { edge: ek },
        EulerOpError::DuplicateRedescription { edge: ek },
        EulerOpError::DescriptionNotAdjacent {
            edge: EdgeSubject::Keyed(ek),
        },
        EulerOpError::RechartStrandsDescriptions {
            door: RechartDoor::Mef,
            edges: vec![ek],
        },
        EulerOpError::RechartUnvouched {
            door: RechartDoor::RingMove,
            face: fc,
            edges: vec![ek],
            chord: false,
        },
        EulerOpError::OutlivesMerge {
            edge: ek,
            faces: [fc, fc],
            error: Box::new(CertifyError::Unimplemented),
        },
        EulerOpError::RechartUndescribed {
            door: RechartDoor::SetFaceSurfacesDescribing,
            edges: vec![ek],
        },
        EulerOpError::RechartOffBoundary {
            door: RechartDoor::SetFaceSurfacesDescribing,
            face: fc,
            on: EntityId::Edge(ek),
        },
        EulerOpError::RechartBoundaryEscalated {
            door: RechartDoor::KefDescribing,
            face: fc,
            on: EntityId::Edge(ek),
            diag: geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: AttachRead::RechartBoundary.erased(),
                terminal_sliver: false,
            },
        },
        EulerOpError::ClassUnheld {
            refusal: crate::one_record::ClassUnheld {
                kept: fc,
                cell: EntityId::Vertex(vk),
                reading: crate::one_record::ClassReading::Definite(geom_core::MarginDiag::value(
                    5e-8,
                )),
            },
        },
        EulerOpError::NotMovedEdge {
            door: RechartDoor::KfmrhDescribing,
            edge: ek,
        },
        EulerOpError::FaceMovedTwice { face: fc },
        EulerOpError::Argument(BadArgument::Stale {
            role: "he",
            key: EntityId::HalfEdge(he),
        }),
        EulerOpError::Band(BandError::InvalidValue {
            field: geom_core::BandField::Escalate,
            value: f64::INFINITY,
        }),
        EulerOpError::FanStartMismatch { he1: he, he2: he },
        EulerOpError::NotSameLoop { he1: he, he2: he },
        EulerOpError::LoopNotEmpty { r#loop: lp },
        EulerOpError::SelfLoopEdge {
            edge: ek,
            vertex: vk,
        },
        EulerOpError::JointAcrossPoints { from: vk, to: vk },
        EulerOpError::PointsApart {
            vertex: vk,
            onto: vk,
            margin: geom_core::MarginDiag::value(5e-8),
        },
        EulerOpError::PointsUndecided {
            vertex: vk,
            onto: vk,
            diag: geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: VertexJoinRead::Join.erased(),
                terminal_sliver: false,
            },
        },
        EulerOpError::SameLoop { r#loop: lp },
        EulerOpError::NotSameFace {
            target: lp,
            ring: lp,
        },
        EulerOpError::NullPairForeignLoop {
            face: fc,
            r#loop: lp,
        },
        EulerOpError::RingIsOuter { r#loop: lp },
        EulerOpError::SameFace { face: fc },
        EulerOpError::CrossShell { f1: fc, f2: fc },
        EulerOpError::FaceHasRings { face: fc },
        EulerOpError::SolidNotSingleShell {
            solid: SolidKey::default(),
            shells: 2,
        },
        EulerOpError::ShellNotSingleFace {
            shell: ShellKey::default(),
            faces: 2,
        },
        EulerOpError::NoCarrierCurve {
            curve: CurveKey::default(),
        },
        EulerOpError::SplitParamNotInterior {
            edge: ek,
            verdict: geom_brep::recourse::Refused::Negative {
                margin: geom_core::MarginDiag::value(-0.25),
            },
        },
        EulerOpError::SplitParamEscalated {
            edge: ek,
            diag: geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: geom_brep::SpanRead::EndChord.erased(),
                terminal_sliver: false,
            },
        },
        EulerOpError::SplitSmoothEscalated {
            edge: ek,
            diag: geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: geom_brep::WedgeRead::Arm.erased(),
                terminal_sliver: false,
            },
        },
        EulerOpError::SplitSmoothBendEscalated {
            edge: ek,
            diag: geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: geom_brep::WedgeRead::SecondOrder.erased(),
                terminal_sliver: false,
            },
        },
        EulerOpError::SplitSmoothUnspanned {
            edge: ek,
            diag: geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(-0.5),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: geom_brep::WedgeChartRead::Span.erased(),
                terminal_sliver: false,
            },
            spent: None,
        },
        EulerOpError::SplitSmoothRefuted {
            edge: ek,
            mixed: Some(geom_brep::MixedStations::Class {
                transverse: 3,
                smooth: 4,
            }),
        },
        EulerOpError::RestJoinUndecided {
            edge: ek,
            diag: geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: geom_brep::WedgeRead::SecondOrder.erased(),
                terminal_sliver: false,
            },
        },
        EulerOpError::RestJoinMixed {
            edge: ek,
            stations: geom_brep::MixedStations::Class {
                transverse: 3,
                smooth: 4,
            },
        },
        EulerOpError::SplitJointUndecided {
            edge: ek,
            half_edge: he,
            diag: Some(geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: PcurveJointRead::Branch.erased(),
                terminal_sliver: false,
            }),
        },
        EulerOpError::KillTurnUndecided {
            half_edge: HalfEdgeKey::default(),
            diag: Some(geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: PcurveSiteRead::TurnCloses.erased(),
                terminal_sliver: false,
            }),
        },
        EulerOpError::PcurveSplit {
            edge: ek,
            half_edge: he,
            // Read in band at a pose: the geometry's lever. A definite miss
            // names the kernel's defect, the one exception
            // `no_refusal_names_a_defect` pins.
            error: geom_brep::PcurveCertifyError::Incidence(
                geom_brep::IncidenceRefusal::off_chart(
                    geom::SurfaceKind::Cone,
                    geom::CurveKind::Circle,
                    "the circle sits at the apex's height",
                    Some(geom_brep::OffMargin::InBand(geom_core::MarginDiag::value(
                        5e-10,
                    ))),
                ),
            ),
        },
        EulerOpError::PcurveMint {
            face: fc,
            refusal: crate::pcurves::SiteRowRefusal::SplineChart,
        },
        EulerOpError::CrossSolid { f1: fc, f2: fc },
        EulerOpError::NoShellsNamed,
        EulerOpError::ShellRepeated {
            shell: ShellKey::default(),
        },
        EulerOpError::ShellsAcrossSolids {
            shell: ShellKey::default(),
            other: ShellKey::default(),
        },
        EulerOpError::SolidWouldEmpty {
            solid: SolidKey::default(),
        },
        EulerOpError::SenseContradictsChart {
            face: fc,
            stated: true,
            derived: false,
        },
        EulerOpError::ApproxUncertified,
        EulerOpError::BandUnrestated {
            band: fc,
            support: fc,
            why: BandUnrestated::NotAsked,
        },
    ];
    for (i, kind) in EulerOpErrorKind::iter().enumerate() {
        assert_eq!(kind as usize, i, "EnumIter order is the discriminant order");
    }
    let mut covered = [false; EulerOpErrorKind::COUNT];
    for error in &errors {
        covered[EulerOpErrorKind::from(error) as usize] = true;
    }
    let missing: Vec<EulerOpErrorKind> = EulerOpErrorKind::iter()
        .zip(covered)
        .filter_map(|(kind, seen)| (!seen).then_some(kind))
        .collect();
    assert!(
        missing.is_empty(),
        "every EulerOpError variant needs a sample; missing {missing:?}",
    );
    errors
}

/// One operator's signed shift of the seven topology-arena lengths.
///
/// A different quantity from the six-component Euler vector
/// `(v, e, f, h, r, s)`: Δh is a genus change, not an arena length,
/// and cannot be derived from these seven.
///
/// Call sites name only the nonzero components and take the rest from
/// [`ArenaDelta::ZERO`], so a site reads as the op's actual shift.
#[cfg(debug_assertions)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArenaDelta {
    pub(crate) solids: isize,
    pub(crate) shells: isize,
    pub(crate) faces: isize,
    pub(crate) loops: isize,
    pub(crate) half_edges: isize,
    pub(crate) edges: isize,
    pub(crate) vertices: isize,
}

#[cfg(debug_assertions)]
impl ArenaDelta {
    /// The shift of an operator that mints and kills nothing.
    pub(crate) const ZERO: Self = Self {
        solids: 0,
        shells: 0,
        faces: 0,
        loops: 0,
        half_edges: 0,
        edges: 0,
        vertices: 0,
    };

    /// [`Body::mev`](crate::construction::Construct::mev)'s shift, and its chord sugar's.
    pub(crate) const MEV: Self = Self {
        half_edges: 2,
        edges: 1,
        vertices: 1,
        ..Self::ZERO
    };

    /// [`Body::mef`](crate::construction::Construct::mef)'s shift, and its chord sugar's.
    pub(crate) const MEF: Self = Self {
        faces: 1,
        loops: 1,
        half_edges: 2,
        edges: 1,
        ..Self::ZERO
    };

    /// [`Body::mekr`](crate::construction::Construct::mekr)'s shift, and its chord sugar's.
    pub(crate) const MEKR: Self = Self {
        loops: -1,
        half_edges: 2,
        edges: 1,
        ..Self::ZERO
    };
}

#[cfg(debug_assertions)]
impl ArenaCounts {
    /// The counts shifted by an op's arena delta. Components are
    /// signed since PR 3's kill-direction ops; an (impossible)
    /// underflow saturates to `usize::MAX`, which the postcondition
    /// assert then reports loudly.
    fn plus(self, delta: ArenaDelta) -> Self {
        let shift = |count: usize, d: isize| count.checked_add_signed(d).unwrap_or(usize::MAX);
        Self {
            solids: shift(self.solids, delta.solids),
            shells: shift(self.shells, delta.shells),
            faces: shift(self.faces, delta.faces),
            loops: shift(self.loops, delta.loops),
            half_edges: shift(self.half_edges, delta.half_edges),
            edges: shift(self.edges, delta.edges),
            vertices: shift(self.vertices, delta.vertices),
        }
    }
}

/// Does this re-certification failure name an ENDPOINT residual — the
/// one failure class re-basing a half-edge run can introduce?
fn is_endpoint_residual(error: CertifyError) -> bool {
    matches!(
        error,
        CertifyError::ResidualExceeded {
            check: geom_brep::CertCheck::EndpointStart | geom_brep::CertCheck::EndpointEnd,
            ..
        }
    )
}

/// Does this re-certification failure say that **both endpoint pins
/// passed**? The certification asks its checks in order and answers with
/// the first that refuses, so a check read after the pins says so, and one
/// read before them hides what they would say. Exhaustive, so a refusal
/// added states which it is: a variant or check raised on both sides of
/// the pins is `false`.
fn past_the_endpoint_pins(error: CertifyError) -> bool {
    use CertifyError as E;
    use geom_brep::CertCheck as C;
    match error {
        E::ResidualExceeded { check, .. } | E::Escalated { check, .. } => match check {
            // The interval, the chart image and its lane.
            C::ParamSpan
            | C::ParamSpanMeter
            | C::ParamWinding
            | C::ImageSpan
            | C::ChartImage
            | C::ChartClass
            | C::ChartIncidence
            | C::GeneralLane
            // The pins themselves.
            | C::EndpointStart
            | C::EndpointEnd => false,
            C::SurfaceResidual { .. }
            | C::WitnessSurfaceResidual { .. }
            | C::WitnessMidpoint
            | C::Transversality
            | C::TransversalityTube
            | C::TransversalityArm
            | C::TangentPlanes
            | C::TangentParallel
            | C::TangentGap
            | C::TangentSecondOrder
            | C::TangentHull
            | C::TangentTube
            | C::MappedSource
            | C::ChartResidual
            | C::StatedImage
            | C::PlaneNurbsOnLocus
            | C::PlaneNurbsHull
            | C::PlaneNurbsHullValue
            | C::AnalyticBreakResidual
            | C::AnalyticHull
            | C::PlaneNurbsReportedTransversality
            | C::PlaneNurbsChartSpeed
            | C::PlaneNurbsChartSpeedBound => true,
        },
        E::StatedImageMissed { .. }
        | E::NotTransverse { .. }
        | E::ArmCollapsed { .. }
        | E::NotSecondOrderSeparated { .. }
        | E::TubeNotSeparated { .. }
        | E::TangentCertificateUnsupported
        | E::TangentDriftUnargued { .. }
        | E::TangentOrientationFlips { .. }
        | E::ContactTurns { .. }
        | E::ContactContrary { .. }
        | E::PlaneNurbs(_)
        | E::AnalyticRung3(_) => true,
        E::OutsideSessionBox { .. }
        | E::PastRoundingReach { .. }
        | E::SessionBoxUnshown { .. }
        | E::SessionBoxUncovered { .. }
        | E::ChartImageUnavailable { .. }
        | E::FitStated
        | E::NoGeneralLane { .. }
        | E::ImageSpent { .. }
        | E::Incidence(_)
        | E::UnresolvedSurface { .. }
        | E::PendingSurface { .. }
        | E::Unimplemented
        | E::IntersectionSameSurface { .. }
        | E::WrapOnNonPeriodic
        | E::IntervalNotForward { .. }
        | E::SpanMeterCollapsed { .. }
        | E::WindingExceeded
        | E::StatedInterval { .. }
        | E::Band(_)
        | E::PeriodicView(_)
        | E::Row { .. } => false,
    }
}

impl<T: Decide> Body<T> {
    /// The door [`Construct::mvfs`](crate::construction::Construct::mvfs) forwards to;
    /// documented there.
    // pcurve-posture: Neither — Euler operator
    pub(crate) fn mvfs(
        &mut self,
        point: Point3<T>,
        sense: geom_brep::FaceSense,
    ) -> Result<MvfsCreated, EulerOpError> {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();

        let point_key = self.add_point(point);
        let surface = self.add_pending_surface();
        let vertex = self.add_vertex(
            Vertex {
                point: point_key,
                emanating: None,
            },
            Provenance::Mvfs,
        );
        let solid = self.add_solid(Solid { shells: vec![] }, Provenance::Mvfs);
        let shell = self.add_shell(
            Shell {
                faces: vec![],
                solid,
            },
            Provenance::Mvfs,
        );
        let r#loop = self.add_loop(
            Loop {
                boundary: LoopBoundary::Empty { vertex },
                // Provisional: the face does not exist yet (the loop ↔
                // face references are mutually cyclic); patched below.
                face: FaceKey::default(),
            },
            Provenance::Mvfs,
        );
        let face = self.add_face(
            Face {
                sense,
                surface,
                outer: r#loop,
                rings: vec![],
                shell,
            },
            Provenance::Mvfs,
        );
        // Close the cyclic references. Every patched key was minted five
        // lines up; the lookups cannot fail.
        let Some(l) = self.get_loop_mut(r#loop) else {
            unreachable!("mvfs: `r#loop` is minted by this function, above")
        };
        l.face = face;
        let Some(s) = self.get_shell_mut(shell) else {
            unreachable!("mvfs: `shell` is minted by this function, above")
        };
        s.faces.push(face);
        let Some(s) = self.get_solid_mut(solid) else {
            unreachable!("mvfs: `solid` is minted by this function, above")
        };
        s.shells.push(shell);

        #[cfg(debug_assertions)]
        self.assert_euler_postcondition(
            before,
            ArenaDelta {
                solids: 1,
                shells: 1,
                faces: 1,
                loops: 1,
                vertices: 1,
                ..ArenaDelta::ZERO
            },
            "mvfs",
        );
        Ok(MvfsCreated {
            solid,
            shell,
            face,
            r#loop,
            vertex,
            point: point_key,
            surface,
        })
    }

    /// The door [`Construct::mev`](crate::construction::Construct::mev) forwards to;
    /// documented there.
    // pcurve-posture: Maintains — Euler operator: on every face that its two new halves join whose
    // rows were complete, or whose only gaps a null edge holds open, re-mints the loops it rewires
    // that run through no null edge before it mutates and keeps the rest (`pcurves::site_rows`), so
    // no row it could have staled survives; the face leaves as it was found — complete, or complete
    // but for the loops a null edge holds open — or rowless where the closed-form lane cannot mint
    // it; where the pass would refuse, this clears and returns `Ok`. An unminted face, or one
    // half-minted any other way, which the pass would mint, is left as found; a spline chart
    // refuses typed on a complete face and leaves a held-open one as found
    pub(crate) fn mev(
        &mut self,
        site: MevSite,
        point: Point3<T>,
        curve: EdgeCurveSpec<T>,
        tol: Tol,
    ) -> Result<MevCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();
        let created =
            self.mev_with(site, NewVertexAt::Point(point), NewCurve::Given(curve), tol)?;
        #[cfg(debug_assertions)]
        self.assert_euler_postcondition(before, ArenaDelta::MEV, "mev");
        Ok(created)
    }

    /// The door [`Construct::mev_copy`](crate::construction::Construct::mev_copy) forwards to;
    /// documented there.
    // pcurve-posture: Maintains — Euler operator (`mev` with its new vertex on the old one's point)
    pub(crate) fn mev_copy(
        &mut self,
        site: MevSite,
        curve: EdgeCurveSpec<T>,
        tol: Tol,
    ) -> Result<MevCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();
        let created = self.mev_with(site, NewVertexAt::Copy, NewCurve::Given(curve), tol)?;
        #[cfg(debug_assertions)]
        self.assert_euler_postcondition(before, ArenaDelta::MEV, "mev_copy");
        Ok(created)
    }

    /// The stored point `mev`'s new vertex sits on: a new one at
    /// [`NewVertexAt::Point`], or `old`, the old vertex's, at
    /// [`NewVertexAt::Copy`].
    fn new_vertex_point(&mut self, at: NewVertexAt<T>, old: PointKey) -> PointKey {
        match at {
            NewVertexAt::Point(point) => self.add_point(point),
            NewVertexAt::Copy => old,
        }
    }

    /// [`Body::mev`](crate::construction::Construct::mev)'s plan and surgery, with its curve as a
    /// [`NewCurve`], which the chord sugar derives inside the plan. The
    /// door that calls it declares the postcondition.
    fn mev_with(
        &mut self,
        site: MevSite,
        point: NewVertexAt<T>,
        curve: NewCurve<T>,
        tol: Tol,
    ) -> Result<MevCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        match site {
            MevSite::Fan { he1, he2 } => self.mev_fan(site, he1, he2, point, curve, tol),
            MevSite::Lone { r#loop } => self.mev_lone(site, r#loop, point, curve, tol),
        }
    }

    /// The door [`Construct::mev_line`](crate::construction::Construct::mev_line) forwards to;
    /// documented there.
    // pcurve-posture: Maintains — Euler operator (sugar over `mev`)
    pub(crate) fn mev_line(
        &mut self,
        site: MevSite,
        point: Point3<T>,
        tol: Tol,
    ) -> Result<MevCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();
        let created = self.mev_with(site, NewVertexAt::Point(point), NewCurve::Chord, tol)?;
        #[cfg(debug_assertions)]
        self.assert_euler_postcondition(before, ArenaDelta::MEV, "mev");
        Ok(created)
    }

    /// **A lone vertex at `point`, as a new empty ring of the face
    /// `anchor`'s loop is on.** Not an Euler operator: `mev` then `kemr`
    /// with the chord's rows never minted. It runs `mev` of a line strut
    /// from `start(anchor)` to `point` at [`MevSite::Fan`]
    /// `{ anchor, anchor }`, with that operator's own preconditions,
    /// surgery, minting order and arena delta, then [`Body::kemr`] of the
    /// strut, which detaches its tip as an `Empty` ring. It returns the
    /// vertex and the ring.
    ///
    /// The pcurve rows are planned once, for the net result (C4: a
    /// topology door may drop rows mid-surgery). The pair adds no
    /// half-edge to any loop and changes no carrier, so no row is owed
    /// on any chart. The face's rows stand as found, and the joint into
    /// `anchor` keeps its element, which the strut's link would drop and
    /// `kemr`'s sum would not restore. So a complete spline face takes a
    /// ring here where a bare `mev` refuses
    /// [`crate::pcurves::SiteRowRefusal::SplineChart`].
    ///
    /// Atomic: every refusal (the fan's, and the strut's certification)
    /// precedes the mutation, and `kemr` of a certified strut that is
    /// alone in its own loop has none of its own.
    ///
    /// # Errors
    ///
    /// [`Body::mev`](crate::construction::Construct::mev)'s structural and certification refusals.
    pub(crate) fn ring_vertex(
        &mut self,
        anchor: HalfEdgeKey,
        point: Point3<T>,
        tol: Tol,
    ) -> Result<(VertexKey, LoopKey), EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();
        let (plan, certified) = self.mev_fan_gate(anchor, anchor, point, NewCurve::Chord, tol)?;
        let element = self.joint(anchor);
        // ---- Mutation (infallible from here on). ----
        let point_key = self.add_point(point);
        let strut = self.mev_fan_execute(
            plan,
            point_key,
            MevCurveMint::Certified(certified),
            Vec::new(),
            Provenance::Mev {
                site: MevSite::Fan {
                    he1: anchor,
                    he2: anchor,
                },
            },
        );
        #[cfg(debug_assertions)]
        self.assert_euler_postcondition(before, ArenaDelta::MEV, "ring_vertex's mev");
        let killed = self
            .kemr(strut.he_plus, strut.he_minus)
            .unwrap_or_else(|e| {
                unreachable!(
                    "kemr of the strut `mev` just put alone at {anchor:?} refused: {e:?}; its \
                     halves are mates on one loop, and a certified edge's kill owes no row"
                )
            });
        self.write_joint(anchor, element);
        Ok((strut.vertex, killed.ring))
    }

    /// The door [`Construct::mef`](crate::construction::Construct::mef) forwards to;
    /// documented there.
    // pcurve-posture: Transfers — Euler operator, and a run re-parenting: the run `[he1 .. he2)` it
    // moves onto the new face keeps its rows where that face is on the old face's chart
    // (`Body::same_chart`) and the same side of it (`Body::sides_agree`) and loses them where it is
    // not (`Body::drop_rows`). The two halves it mints get their rows at the site, as `mev`'s do:
    // the old face is re-minted when the site mint selects it, and so is the new face, its run
    // walked in the new face's chart; a spline chart other than the old face's keeps the drop
    pub(crate) fn mef(
        &mut self,
        site: MefSite,
        curve: impl Into<NewCurve<T>>,
        surface: FaceSurface<T>,
        tol: Tol,
    ) -> Result<MefCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();
        let created = self.mef_with(site, curve.into(), surface, tol)?;
        #[cfg(debug_assertions)]
        self.assert_euler_postcondition(before, ArenaDelta::MEF, "mef");
        Ok(created)
    }

    /// [`Body::mef`](crate::construction::Construct::mef)'s plan and surgery, with its curve as a
    /// [`NewCurve`], which the chord sugar derives inside the plan. The
    /// door that calls it declares the postcondition.
    fn mef_with(
        &mut self,
        site: MefSite,
        curve: NewCurve<T>,
        surface: FaceSurface<T>,
        tol: Tol,
    ) -> Result<MefCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        match site {
            MefSite::Chords { he1, he2 } => self.mef_chords(site, he1, he2, curve, surface, tol),
            MefSite::Lone { r#loop } => self.mef_lone(site, r#loop, curve, surface, tol),
        }
    }

    /// The door [`Construct::mef_chord`](crate::construction::Construct::mef_chord) forwards to;
    /// documented there.
    // pcurve-posture: Transfers — Euler operator (sugar over `mef`)
    pub(crate) fn mef_chord(&mut self, site: MefSite, tol: Tol) -> Result<MefCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();
        let created = self.mef_with(site, NewCurve::Chord, FaceSurface::Inherit, tol)?;
        #[cfg(debug_assertions)]
        self.assert_euler_postcondition(before, ArenaDelta::MEF, "mef");
        Ok(created)
    }

    /// Finds the half-edge running `from → to` in `face`, or `None`.
    ///
    /// The searching counterpart of GWB's `fhe` (Program 11.9): tests
    /// and hand construction address half-edges by
    /// `(face, start vertex, end vertex)`; operators take half-edge keys
    /// directly (arenas make keys stable handles, so GWB's id-scan layer
    /// is dropped).
    ///
    /// **Deterministic scan order** (D9): the face's outer loop first,
    /// then its rings in list order; within each loop, cycle (`next`)
    /// order starting at the loop's `Cycle::first`. The first match
    /// wins. Empty loops hold no half-edges and are skipped; on a
    /// malformed body, loops whose keys or cycles do not resolve are
    /// skipped too (total, never panics), so `None` means "not found or
    /// not reachable".
    ///
    /// It reads the explicitly unchecked walk
    /// ([`Body::unchecked_face_boundary`]) on purpose: no Euler operator
    /// calls it, only tests and hand construction, whose bodies no door
    /// has certified yet, so an unwalkable loop is an honest "not here"
    /// rather than a kernel bug.
    pub fn find_half_edge(
        &self,
        face: FaceKey,
        from: VertexKey,
        to: VertexKey,
    ) -> Option<HalfEdgeKey> {
        self.unchecked_face_boundary(self.get_face(face)?)
            .filter_map(|read| match read {
                Ok(crate::live::UncheckedLoop::Cycle(cycle)) => Some(cycle),
                Ok(crate::live::UncheckedLoop::Lone(_)) | Err(_) => None,
            })
            .flatten()
            .find(|&he| {
                self.get_half_edge(he).is_some_and(|h| h.start == from)
                    && self.half_edge_end(he) == Some(to)
            })
    }

    // ------------------------------------------------------------------
    // mev implementation
    // ------------------------------------------------------------------

    /// [`Body::mev`](crate::construction::Construct::mev)'s fan
    /// preconditions and geometry gate, with no mutation: the site's plan
    /// ([`Body::mev_fan_plan`]), then the spec certified from the fan
    /// vertex's point to `point` (D4 ¶2 at attachment), then the moved
    /// run's own carriers against the endpoints the move gives them. Read
    /// by the fan `mev` and by [`Body::ring_vertex`].
    fn mev_fan_gate(
        &self,
        he1: HalfEdgeKey,
        he2: HalfEdgeKey,
        point: Point3<T>,
        curve: NewCurve<T>,
        tol: Tol,
    ) -> Result<(MevFanPlan, EdgeCurve<T>), EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let plan = self.mev_fan_plan(he1, he2)?;
        let p_old =
            self.resolve_vertex_point(plan.v, link(EntityId::HalfEdge(plan.he1.key()), "start"));
        let faces =
            [plan.he1_loop, plan.he2_loop].map(|l| proven(&self.loops, l, EntityId::Loop).face);
        let certified = Self::certify_edge_spec(
            &crate::wedge_reach::FacePoints::of(self),
            Origin::Callers,
            EdgeSubject::Minted,
            None,
            &curve.kept(),
            curve.two_vertex_spec(self, p_old, point),
            p_old,
            point,
            faces,
            tol,
        )?;
        self.certify_rebased_run(&plan.run, point, tol)?;
        Ok((plan, certified))
    }

    /// [`MevSite::Fan`] — precondition block, then the fan surgery.
    fn mev_fan(
        &mut self,
        site: MevSite,
        he1: HalfEdgeKey,
        he2: HalfEdgeKey,
        at: NewVertexAt<T>,
        curve: NewCurve<T>,
        tol: Tol,
    ) -> Result<MevCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        // ---- Preconditions and geometry gate: no mutation yet. ----
        let point = match at {
            NewVertexAt::Point(point) => point,
            NewVertexAt::Copy => {
                let (_, he1_data) = self.resolve_half_edge_live(he1, Arg("he1"))?;
                self.resolve_vertex_point(he1_data.start, link(EntityId::HalfEdge(he1), "start"))
            }
        };
        let (plan, certified) = self.mev_fan_gate(he1, he2, point, curve, tol)?;
        // ---- The pcurve rows the new halves need (still no mutation). ----
        let rows = self.plan_site_rows(
            &[plan.he1_loop, plan.he2_loop],
            |body| Ok(body.mev_fan_site(&plan)),
            &certified,
            tol,
        )?;
        // ---- Mutation (infallible from here on). ----
        let point_key = self.new_vertex_point(at, plan.point);
        Ok(self.mev_fan_execute(
            plan,
            point_key,
            MevCurveMint::Certified(certified),
            rows,
            Provenance::Mev { site },
        ))
    }

    /// The faces a fan `mev` splices into, as the surgery leaves them:
    /// `he_plus` lands before `he1`, `he_minus` before `he2` (both
    /// before `he1`, plus first, for a strut), and every loop keeps its
    /// `first`.
    fn mev_fan_site(&self, plan: &MevFanPlan) -> Vec<SiteFace<T>> {
        let (he1, he2) = (plan.he1.key(), plan.he2.key());
        let strut: [SiteHalf; 2] = [SiteHalf::NewPlus, SiteHalf::NewMinus];
        let mut rewired: Vec<(LoopKey, Vec<SiteHalf>)> = Vec::new();
        for lk in [plan.he1_loop, plan.he2_loop] {
            if rewired.iter().any(|(k, _)| *k == lk) {
                continue;
            }
            let cycle = self.site_cycle(lk);
            let mut inserts: Vec<(HalfEdgeKey, &[SiteHalf])> = Vec::new();
            if he1 == he2 {
                inserts.push((he1, &strut[..]));
            } else {
                if lk == plan.he1_loop {
                    inserts.push((he1, &strut[..1]));
                }
                if lk == plan.he2_loop {
                    inserts.push((he2, &strut[1..]));
                }
            }
            rewired.push((lk, spliced_before(&cycle, &inserts)));
        }
        let mut faces: Vec<SiteFace<T>> = Vec::new();
        for &(lk, _) in &rewired {
            let holder = if lk == plan.he1_loop { he1 } else { he2 };
            let face = linked(
                &self.loops,
                lk,
                EntityId::Loop,
                EntityId::HalfEdge(holder),
                "parent_loop",
            )
            .face;
            if faces.iter().all(|f| f.rows_from != face) {
                faces.push(self.site_face(face, &rewired, None));
            }
        }
        faces
    }

    /// [`MevSite::Fan`]'s precondition block, shared by [`Body::mev`](crate::construction::Construct::mev)
    /// and [`Body::mev_null`](crate::construction::Construct::mev_null) (which replaces the geometry gate with a
    /// null-scaffold mint). Pure — no mutation.
    ///
    /// Beyond resolving every key the split writes, it takes the orbit
    /// walk from `he1`, which proves that every half-edge it visits
    /// starts at the split vertex ([`Body::vertex_orbit`]), so the run
    /// `[he1 .. he2)` the surgery and the re-basing gate re-base is a
    /// slice of that vertex's orbit and the new halves splice into
    /// that orbit. A torn half-edge in the run would be re-based; one
    /// past `he2`, or anywhere on a strut's walk (whose run is empty),
    /// would have the split splice into a torn orbit.
    ///
    /// The walk inverts ([`Body::orbit_inverts`]), so while the `prev`
    /// links are untorn it is the vertex's whole orbit.
    pub(crate) fn mev_fan_plan(
        &self,
        he1: HalfEdgeKey,
        he2: HalfEdgeKey,
    ) -> Result<MevFanPlan, EulerOpError> {
        let (he1_live, he1_data) = self.resolve_half_edge_live(he1, Arg("he1"))?;
        let (v, he1_prev, he1_loop) = (he1_data.start, he1_data.prev, he1_data.parent_loop);
        let (he2_live, he2_data) = self.resolve_half_edge_live(he2, Arg("he2"))?;
        let (he2_start, he2_prev, he2_loop) = (he2_data.start, he2_data.prev, he2_data.parent_loop);
        if he2_start != v {
            return Err(EulerOpError::FanStartMismatch { he1, he2 });
        }
        // The point is the certification's start endpoint (he_plus runs
        // old → new).
        let point = self.resolve_vertex_point_key(v, link(EntityId::HalfEdge(he1), "start"));
        // The clockwise run [he1 .. he2): members of the next(mate(·))
        // orbit walk (bounded, D9; every member starts at v), empty for
        // a strut.
        let orbit = self.orbit_walk(he1).closed("orbit", he1);
        let Some(position) = orbit.iter().position(|&he| he == he2) else {
            unreachable!(
                "{he2:?} starts at {he1:?}'s vertex {v:?} and the orbit walk from {he1:?} \
                 never reaches it: on a tier-1-valid body a vertex's orbit holds every \
                 half-edge starting there"
            )
        };
        let run = orbit[..position].to_vec();
        // The splice writes through both prev links; prove them now so
        // the mutation below cannot fail midway (atomicity).
        let he1_prev = self.require_live(he1_prev, link(EntityId::HalfEdge(he1), "prev"));
        let he2_prev = self.require_live(he2_prev, link(EntityId::HalfEdge(he2), "prev"));
        assert!(
            self.orbit_inverts(&orbit),
            "the orbit walk from {he1:?} does not walk back by mate(prev(·)): on a \
             tier-1-valid body prev inverts next"
        );
        Ok(MevFanPlan {
            v,
            point,
            run,
            he1: he1_live,
            he2: he2_live,
            he1_prev,
            he2_prev,
            he1_loop,
            he2_loop,
        })
    }

    /// The fan surgery (infallible mutation phase), shared by
    /// [`Body::mev`](crate::construction::Construct::mev) and [`Body::mev_null`](crate::construction::Construct::mev_null). The new vertex sits on
    /// `point_key`: a point `mev` minted, or the old vertex's own for
    /// `mev_null`. Past the point, the minting order follows the
    /// payload: `Certified` mints curve, vertex (mev's documented
    /// order); `Null` mints vertex, curve — the scaffolding entry's F9
    /// attribute names the new vertex, so the vertex must exist first
    /// (mev_null's documented order).
    pub(crate) fn mev_fan_execute(
        &mut self,
        plan: MevFanPlan,
        point_key: PointKey,
        mint: MevCurveMint<T>,
        rows: Vec<SiteRows<T>>,
        provenance: Provenance,
    ) -> MevCreated {
        let MevFanPlan {
            v,
            point: _,
            run,
            he1,
            he2,
            he1_prev,
            he2_prev,
            he1_loop,
            he2_loop,
        } = plan;
        // The joints the splice makes (C4, `crate::joint`): a certified
        // edge's are new, and the site mint, written after the splice,
        // decides them. A NULL edge is a point with no image, so it
        // carries nothing: its halves take the identity, and each joint
        // out of it keeps the element its successor had, read across the
        // point to the same predecessor's exit.
        let null = matches!(mint, MevCurveMint::Null(_));
        let carried = |half: Live| null.then(|| self.joint(half.key())).flatten();
        let (into_he1, into_he2) = (carried(he1), carried(he2));
        let into_new = null.then_some(JointElement::IDENTITY);
        let (curve, w) = self.mint_mev_vertex_and_curve(point_key, v, mint, &provenance);
        let edge = self.mint_edge(curve, &provenance);
        let (he_plus, he_minus) = self.mint_halves(
            edge,
            // he_plus: old vertex → new vertex (our deviation from
            // lmev's new → old), spliced into he1's loop.
            (v, he1_loop),
            // he_minus: new vertex → old vertex, spliced into he2's loop.
            (w, he2_loop),
            &provenance,
        );
        let minted = Some((he_plus.key(), he_minus.key()));

        // Splice. Derived (module docs) rather than transcribed; the two
        // cases are the sequential "insert before he1, then before he2"
        // with the strut's second insertion landing between the first
        if he1 == he2 {
            // Strut: … → prev → he_plus → he_minus → he1 → …
            self.link_half_edges(he1_prev, he_plus, into_new);
            self.link_half_edges(he_plus, he_minus, into_new);
            self.link_half_edges(he_minus, he1, into_he1);
        } else {
            // … → prev(he1) → he_plus → he1 → …  (in he1's loop)
            // … → prev(he2) → he_minus → he2 → … (in he2's loop)
            self.link_half_edges(he1_prev, he_plus, into_new);
            self.link_half_edges(he_plus, he1, into_he1);
            self.link_half_edges(he2_prev, he_minus, into_new);
            self.link_half_edges(he_minus, he2, into_he2);
        }
        crate::pcurves::apply_site_rows(self, rows, minted);
        // The splice is done; past it the halves are ordinary keys.
        let (he_plus, he_minus) = (he_plus.key(), he_minus.key());
        // Reassign the clockwise run to the new vertex.
        for &moved in &run {
            let Some(he) = self.get_half_edge_mut(moved) else {
                unreachable!(
                    "mev fan: run members proven live by mev_fan_plan's bounded orbit walk"
                )
            };
            he.start = w;
        }
        // Emanating rule (documented on `mev`): unconditional.
        let Some(vertex) = self.get_vertex_mut(v) else {
            unreachable!("mev fan: `v` proven live by mev_fan_plan (resolve_vertex_point)")
        };
        vertex.emanating = Some(he_plus);
        let Some(vertex) = self.get_vertex_mut(w) else {
            unreachable!("mev fan: `w` was minted by mint_mev_vertex_and_curve")
        };
        vertex.emanating = Some(he_minus);

        MevCreated {
            vertex: w,
            edge,
            he_plus,
            he_minus,
            point: point_key,
            curve,
        }
    }

    /// [`MevSite::Lone`] — precondition block, then the segment surgery.
    fn mev_lone(
        &mut self,
        site: MevSite,
        loop_key: LoopKey,
        at: NewVertexAt<T>,
        curve: NewCurve<T>,
        tol: Tol,
    ) -> Result<MevCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        // ---- Preconditions. ----
        let (v, old_key) = self.mev_lone_plan(loop_key)?;
        let p_old = self.resolve_vertex_point(v, link(EntityId::Loop(loop_key), "boundary"));
        let point = match at {
            NewVertexAt::Point(point) => point,
            NewVertexAt::Copy => p_old,
        };
        let face = proven(&self.loops, loop_key, EntityId::Loop).face;
        // ---- Geometry gate (still no mutation). ----
        let certified = Self::certify_edge_spec(
            &crate::wedge_reach::FacePoints::of(self),
            Origin::Callers,
            EdgeSubject::Minted,
            None,
            &curve.kept(),
            curve.two_vertex_spec(self, p_old, point),
            p_old,
            point,
            [face; 2],
            tol,
        )?;
        // ---- The pcurve rows the new halves need (still no mutation):
        // the empty loop becomes `he_plus → he_minus`, first `he_plus`.
        let rows = self.plan_site_rows(
            &[loop_key],
            |body| {
                let face = proven(&body.loops, loop_key, EntityId::Loop).face;
                let halves = vec![SiteHalf::NewPlus, SiteHalf::NewMinus];
                Ok(vec![body.site_face(face, &[(loop_key, halves)], None)])
            },
            &certified,
            tol,
        )?;
        // ---- Mutation (infallible from here on). ----
        let point_key = self.new_vertex_point(at, old_key);
        Ok(self.mev_lone_execute(
            loop_key,
            v,
            point_key,
            MevCurveMint::Certified(certified),
            rows,
            Provenance::Mev { site },
        ))
    }

    /// [`MevSite::Lone`]'s precondition block, shared by [`Body::mev`](crate::construction::Construct::mev)
    /// and [`Body::mev_null`](crate::construction::Construct::mev_null): the loop resolves and is empty; its
    /// vertex and point resolve. Pure — no mutation. Returns the lone
    /// vertex and its point.
    pub(crate) fn mev_lone_plan(
        &self,
        loop_key: LoopKey,
    ) -> Result<(VertexKey, PointKey), EulerOpError> {
        let loop_data = lookup(&self.loops, loop_key, EntityId::Loop, Arg("loop"))?;
        // loop-discard: audited — a precondition refused by name, not a discard — the operator acts
        // on a lone-vertex loop only, and refuses a cycle as EulerOpError::LoopNotEmpty naming the
        // loop
        let LoopBoundary::Empty { vertex: v } = loop_data.boundary else {
            return Err(EulerOpError::LoopNotEmpty { r#loop: loop_key });
        };
        Ok((
            v,
            self.resolve_vertex_point_key(v, link(EntityId::Loop(loop_key), "boundary")),
        ))
    }

    /// The lone-site surgery (infallible mutation phase), shared by
    /// [`Body::mev`](crate::construction::Construct::mev) and [`Body::mev_null`](crate::construction::Construct::mev_null). The new vertex's point and
    /// the minting order as on [`Body::mev_fan_execute`].
    pub(crate) fn mev_lone_execute(
        &mut self,
        loop_key: LoopKey,
        v: VertexKey,
        point_key: PointKey,
        mint: MevCurveMint<T>,
        rows: Vec<SiteRows<T>>,
        provenance: Provenance,
    ) -> MevCreated {
        // A null edge's halves carry nothing (`mev_fan_execute`); a
        // certified edge's joints are the site mint's.
        let into_new = matches!(mint, MevCurveMint::Null(_)).then_some(JointElement::IDENTITY);
        let (curve, w) = self.mint_mev_vertex_and_curve(point_key, v, mint, &provenance);
        let edge = self.mint_edge(curve, &provenance);
        let (he_plus, he_minus) = self.mint_halves(edge, (v, loop_key), (w, loop_key), &provenance);
        // The two halves form the whole cycle: v → w → v.
        self.link_half_edges(he_plus, he_minus, into_new);
        self.link_half_edges(he_minus, he_plus, into_new);
        crate::pcurves::apply_site_rows(self, rows, Some((he_plus.key(), he_minus.key())));
        // The splice is done; past it the halves are ordinary keys.
        let (he_plus, he_minus) = (he_plus.key(), he_minus.key());
        let Some(l) = self.get_loop_mut(loop_key) else {
            unreachable!("mev lone: `loop_key` proven live by mev_lone_plan")
        };
        l.boundary = LoopBoundary::Cycle { first: he_plus };
        let Some(vertex) = self.get_vertex_mut(v) else {
            unreachable!("mev lone: `v` proven live by mev_lone_plan (resolve_vertex_point)")
        };
        vertex.emanating = Some(he_plus);
        let Some(vertex) = self.get_vertex_mut(w) else {
            unreachable!("mev lone: `w` was minted by mint_mev_vertex_and_curve")
        };
        vertex.emanating = Some(he_minus);

        MevCreated {
            vertex: w,
            edge,
            he_plus,
            he_minus,
            point: point_key,
            curve,
        }
    }

    /// Mints the new vertex and the curve entry per the payload's
    /// documented order ([`Body::mev_fan_execute`]): `Certified` mints
    /// curve, then vertex; `Null` mints vertex, then the scaffolding
    /// entry whose F9 attribute names old (`v`) and new vertices per
    /// the declared side.
    fn mint_mev_vertex_and_curve(
        &mut self,
        point_key: crate::geometry::PointKey,
        v: VertexKey,
        mint: MevCurveMint<T>,
        provenance: &Provenance,
    ) -> (crate::geometry::CurveKey, VertexKey) {
        let vertex = |point| Vertex {
            point,
            emanating: None, // patched by the caller's surgery
        };
        match mint {
            MevCurveMint::Certified(certified) => {
                let curve = self.add_curve(certified);
                let w = self.add_vertex(vertex(point_key), provenance.clone());
                (curve, w)
            }
            MevCurveMint::Null(side) => {
                let w = self.add_vertex(vertex(point_key), provenance.clone());
                let attr = match side {
                    crate::null::NewVertexSide::Above => crate::null::NullEdge {
                        below_end: v,
                        above_end: w,
                    },
                    crate::null::NewVertexSide::Below => crate::null::NullEdge {
                        below_end: w,
                        above_end: v,
                    },
                };
                (self.add_null_curve(attr), w)
            }
        }
    }

    // ------------------------------------------------------------------
    // mef implementation
    // ------------------------------------------------------------------

    /// [`MefSite::Chords`]' refusals of its site, read and written
    /// nowhere: both half-edges resolve, in one loop.
    ///
    /// # Errors
    ///
    /// [`BadArgument::Stale`], [`EulerOpError::NotSameLoop`].
    pub(crate) fn chords_site(
        &self,
        he1: HalfEdgeKey,
        he2: HalfEdgeKey,
    ) -> Result<ChordsSite, EulerOpError> {
        let (he1_live, he1_data) = self.resolve_half_edge_live(he1, Arg("he1"))?;
        let (he2_live, he2_data) = self.resolve_half_edge_live(he2, Arg("he2"))?;
        let r#loop =
            shared_loop(&he1_data, &he2_data).ok_or(EulerOpError::NotSameLoop { he1, he2 })?;
        Ok(ChordsSite {
            he1_live,
            he1_data,
            he2_live,
            he2_data,
            r#loop,
        })
    }

    /// [`MefSite::Chords`] — precondition block, then the loop-split
    /// surgery.
    fn mef_chords(
        &mut self,
        site: MefSite,
        he1: HalfEdgeKey,
        he2: HalfEdgeKey,
        curve: NewCurve<T>,
        surface: FaceSurface<T>,
        tol: Tol,
    ) -> Result<MefCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        // ---- Preconditions. ----
        let ChordsSite {
            he1_live,
            he1_data,
            he2_live,
            he2_data,
            r#loop: loop_key,
        } = self.chords_site(he1, he2)?;
        let (u1, he1_prev) = (he1_data.start, he1_data.prev);
        let (u2, he2_prev) = (he2_data.start, he2_data.prev);
        let loop_data = linked(
            &self.loops,
            loop_key,
            EntityId::Loop,
            EntityId::HalfEdge(he1),
            "parent_loop",
        );
        assert!(
            !matches!(loop_data.boundary, LoopBoundary::Empty { .. }),
            "{he1:?} claims loop {loop_key:?}, which is empty: on a tier-1-valid body an empty \
             loop reaches no half-edge"
        );
        let face_key = loop_data.face;
        // The run [he1 .. he2) in next order — he1's side of the split.
        // Walked from he1 itself (not the loop's first), bounded (D9).
        let run: Vec<HalfEdgeKey> = if he1 == he2 {
            Vec::new() // circular one-edge face: empty run
        } else {
            let cycle = self.loop_walk(he1).closed("loop", he1);
            let Some(position) = cycle.iter().position(|&he| he == he2) else {
                unreachable!(
                    "{he2:?} claims loop {loop_key:?} and the cycle walk from {he1:?}, which \
                     claims it too, never reaches it: {CYCLES_ARE_CLAIMANTS}"
                )
            };
            cycle[..position].to_vec()
        };
        self.require_run_of(run.iter().copied(), loop_key, RunExtent::Part, &[]);
        // The splice writes through both prev links; prove them now so
        // the mutation below cannot fail midway (atomicity).
        let he1_prev = self.require_live(he1_prev, link(EntityId::HalfEdge(he1), "prev"));
        let he2_prev = self.require_live(he2_prev, link(EntityId::HalfEdge(he2), "prev"));
        let face_data = linked(
            &self.faces,
            face_key,
            EntityId::Face,
            EntityId::Loop(loop_key),
            "face",
        );
        let (inherit_surface, inherit_sense, shell_key) =
            (face_data.surface, face_data.sense, face_data.shell);
        require_key(
            &self.shells,
            shell_key,
            EntityId::Shell,
            link(EntityId::Face(face_key), "shell"),
        );
        let p1 = self.resolve_vertex_point(u1, link(EntityId::HalfEdge(he1), "start"));
        // he_minus is minted with start = u2; its point is the
        // certification's end endpoint (he_plus runs u1 → u2).
        let p2 = self.resolve_vertex_point(u2, link(EntityId::HalfEdge(he2), "start"));
        // ---- Geometry gates (still no mutation). ----
        // A fragment is a piece of the parent's region, so on the
        // parent's chart it takes the parent's bit. The run's rows are
        // stated in the old face's chart and stand on the new face only
        // where that is the same chart — decided once, here, for the
        // bit, the rows the surgery carries and the rows it mints.
        let resolved = self.resolve_face_surface(
            &surface,
            face_key,
            (inherit_surface, inherit_sense),
            ParentSide::With,
        )?;
        let carried = resolved.on_parent_chart;
        let after = Slot::of_spec(&surface, inherit_surface);
        // The run is the half the new edge runs along, alone, on one chart.
        let along = curve
            .along()
            .filter(|&half| carried && run.as_slice() == [half]);
        let new = self.gate_new_edge(
            curve,
            (u1, p1),
            (u2, p2),
            [face_key; 2],
            |spec| require_chord_adjacent(spec, (inherit_surface, after)),
            tol,
        )?;
        self.vouch_move(
            RechartDoor::Mef,
            face_key,
            self.landing_of_spec(inherit_surface, &surface),
            self.run_edges(&run),
            |he, _, _| run.contains(&he),
            carried,
            new.certified(),
        )?;
        // ---- The pcurve rows the new halves need (still no mutation).
        // The old loop becomes `he_plus` then he2's side, the new loop
        // `he_minus` then the run; both are re-anchored at the new half.
        let along = along.filter(|_| new.certified().is_some());
        let rows = match along.and_then(|half| self.rows_along(half)) {
            Some(rows) => vec![rows],
            None => self.plan_new_site_rows(
                &[loop_key],
                |body| {
                    let (old_side, new_side) = if he1 == he2 {
                        (body.site_cycle_from(he1, loop_key), Vec::new())
                    } else {
                        let whole = body.site_cycle_from(he1, loop_key);
                        let (run, rest) = whole.split_at(run.len());
                        (rest.to_vec(), run.to_vec())
                    };
                    let with = |new: SiteHalf, side: Vec<HalfEdgeKey>| {
                        core::iter::once(new)
                            .chain(side.into_iter().map(SiteHalf::Existing))
                            .collect::<Vec<_>>()
                    };
                    let old = body.site_face(
                        face_key,
                        &[(loop_key, with(SiteHalf::NewPlus, old_side))],
                        None,
                    );
                    let new = body.new_site_face(
                        face_key,
                        &surface,
                        ParentSide::With,
                        !carried,
                        with(SiteHalf::NewMinus, new_side),
                    )?;
                    Ok(vec![old, new])
                },
                &new,
                tol,
            )?,
        };

        // ---- Mutation (infallible from here on). ----
        // Minting order (documented on `mef`): surface (for New),
        // curve, edge, loop, face, he_plus, he_minus.
        let provenance = Provenance::Mef { site };
        let surface = self.mint_face_surface(surface, inherit_surface);
        let curve = self.add_new_edge_curve(new);
        let edge = self.mint_edge(curve, &provenance);
        let (new_loop, new_face) =
            self.mint_loop_and_face(surface, resolved.sense, shell_key, &provenance);
        let (he_plus, he_minus) = self.mint_halves(
            edge,
            // he_plus: start(he1) → start(he2), in the OLD loop.
            (u1, loop_key),
            // he_minus: start(he2) → start(he1), in the NEW loop.
            (u2, new_loop),
            &provenance,
        );

        // Splice (derivation in the module docs — Mäntylä's tail swap,
        // re-derived): he_minus closes he1's side into the new loop,
        // he_plus closes he2's side into the old loop.
        if he1 == he2 {
            // Circular one-edge face: the new loop is he_minus alone.
            self.link_half_edges(he_minus, he_minus, None);
            self.link_half_edges(he1_prev, he_plus, None);
            self.link_half_edges(he_plus, he1_live, None);
        } else {
            // New loop: … → prev(he2) → he_minus → he1 → … (he1's side)
            // Old loop: … → prev(he1) → he_plus → he2 → … (he2's side)
            self.link_half_edges(he2_prev, he_minus, None);
            self.link_half_edges(he_minus, he1_live, None);
            self.link_half_edges(he1_prev, he_plus, None);
            self.link_half_edges(he_plus, he2_live, None);
        }
        // The splice is done; past it the halves are ordinary keys.
        let (he_plus, he_minus) = (he_plus.key(), he_minus.key());
        // Move he1's side into the new loop.
        for &moved in &run {
            let Some(he) = self.get_half_edge_mut(moved) else {
                unreachable!(
                    "mef chords: the run's members were resolved by the plan phase's bounded walk"
                )
            };
            he.parent_loop = new_loop;
        }
        // The run's rows are stated in the old face's chart, and stand
        // on the new face only where that is the same chart. The run
        // is exactly the set of half-edges whose `parent_loop` moved
        // above, so it is exactly what the new loop's walk
        // (`pcurves::loop_rows`) attributes to the moved half-edges
        // once re-anchored. The drop comes first, so the site mint's
        // rows for the new loop — `he_minus` and the run, walked on the
        // new face's chart — are what the map keeps.
        if !carried {
            self.drop_rows(run.iter().copied());
        }
        crate::pcurves::apply_site_rows(self, rows, Some((he_plus, he_minus)));
        // Re-anchor both loops deterministically (the old loop's first
        // may have migrated to the new loop).
        let Some(l) = self.get_loop_mut(loop_key) else {
            unreachable!("mef chords: `loop_key` proven live by this function's plan phase")
        };
        l.boundary = LoopBoundary::Cycle { first: he_plus };
        let Some(l) = self.get_loop_mut(new_loop) else {
            unreachable!("mef chords: the loop was minted by mint_loop_and_face")
        };
        l.boundary = LoopBoundary::Cycle { first: he_minus };

        Ok(MefCreated {
            face: new_face,
            r#loop: new_loop,
            edge,
            he_plus,
            he_minus,
            curve,
        })
    }

    /// [`MefSite::Lone`] — precondition block, then the circular-edge
    /// surgery ("circular edge from a lone vertex", Mäntylä Fig. 9.8b).
    fn mef_lone(
        &mut self,
        site: MefSite,
        loop_key: LoopKey,
        curve: NewCurve<T>,
        surface: FaceSurface<T>,
        tol: Tol,
    ) -> Result<MefCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        // ---- Preconditions. ----
        let loop_data = lookup(&self.loops, loop_key, EntityId::Loop, Arg("loop"))?;
        // loop-discard: audited — a precondition refused by name, not a discard — the operator acts
        // on a lone-vertex loop only, and refuses a cycle as EulerOpError::LoopNotEmpty naming the
        // loop
        let LoopBoundary::Empty { vertex: v } = loop_data.boundary else {
            return Err(EulerOpError::LoopNotEmpty { r#loop: loop_key });
        };
        let face_key = loop_data.face;
        let anchor = self.resolve_vertex_point(v, link(EntityId::Loop(loop_key), "boundary"));
        let face_data = linked(
            &self.faces,
            face_key,
            EntityId::Face,
            EntityId::Loop(loop_key),
            "face",
        );
        let (inherit_surface, inherit_sense, shell_key) =
            (face_data.surface, face_data.sense, face_data.shell);
        require_key(
            &self.shells,
            shell_key,
            EntityId::Shell,
            link(EntityId::Face(face_key), "shell"),
        );
        // ---- Geometry gates (still no mutation): the new face's bit
        // and chart as the Chords site decides them, then the self-loop
        // edge, which closes at the lone vertex — both endpoints are
        // its point.
        let resolved = self.resolve_face_surface(
            &surface,
            face_key,
            (inherit_surface, inherit_sense),
            ParentSide::With,
        )?;
        let after = Slot::of_spec(&surface, inherit_surface);
        let new = self.gate_new_edge(
            curve,
            (v, anchor),
            (v, anchor),
            [face_key; 2],
            |spec| require_chord_adjacent(spec, (inherit_surface, after)),
            tol,
        )?;
        let carried = resolved.on_parent_chart;
        self.vouch_move(
            RechartDoor::Mef,
            face_key,
            self.landing_of_spec(inherit_surface, &surface),
            [],
            |_, _, _| false,
            carried,
            new.certified(),
        )?;
        // ---- The pcurve rows the new halves need (still no mutation):
        // each half is a one-half-edge loop of its own face.
        let rows = self.plan_new_site_rows(
            &[loop_key],
            |body| {
                let old = body.site_face(face_key, &[(loop_key, vec![SiteHalf::NewPlus])], None);
                let new = body.new_site_face(
                    face_key,
                    &surface,
                    ParentSide::With,
                    !carried,
                    vec![SiteHalf::NewMinus],
                )?;
                Ok(vec![old, new])
            },
            &new,
            tol,
        )?;

        // ---- Mutation (infallible from here on). ----
        // Same minting order as Chords: surface (for New), curve,
        // edge, loop, face, he_plus, he_minus.
        let provenance = Provenance::Mef { site };
        let surface = self.mint_face_surface(surface, inherit_surface);
        let curve = self.add_new_edge_curve(new);
        let edge = self.mint_edge(curve, &provenance);
        let (new_loop, new_face) =
            self.mint_loop_and_face(surface, resolved.sense, shell_key, &provenance);
        let (he_plus, he_minus) = self.mint_halves(edge, (v, loop_key), (v, new_loop), &provenance);
        // Both halves are one-half-edge loops at v: the old loop keeps
        // he_plus, the new face's outer loop gets he_minus (the same
        // association as Chords — he1's "side" is the new loop).
        self.link_half_edges(he_plus, he_plus, None);
        self.link_half_edges(he_minus, he_minus, None);
        crate::pcurves::apply_site_rows(self, rows, Some((he_plus.key(), he_minus.key())));
        // The splice is done; past it the halves are ordinary keys.
        let (he_plus, he_minus) = (he_plus.key(), he_minus.key());
        let Some(l) = self.get_loop_mut(loop_key) else {
            unreachable!("mef lone: `loop_key` proven live by this function's plan phase")
        };
        l.boundary = LoopBoundary::Cycle { first: he_plus };
        let Some(l) = self.get_loop_mut(new_loop) else {
            unreachable!("mef lone: the loop was minted by mint_loop_and_face")
        };
        l.boundary = LoopBoundary::Cycle { first: he_minus };
        // The lone vertex gains its first half-edge (the only case where
        // mef touches emanating).
        let Some(vertex) = self.get_vertex_mut(v) else {
            unreachable!(
                "mef lone: `v` proven live by this function's plan phase (resolve_vertex_point)"
            )
        };
        vertex.emanating = Some(he_plus);

        Ok(MefCreated {
            face: new_face,
            r#loop: new_loop,
            edge,
            he_plus,
            he_minus,
            curve,
        })
    }

    // ------------------------------------------------------------------
    // Shared internals
    // ------------------------------------------------------------------

    /// Proves that `he`, a half-edge a kill anchors `v` at, read one
    /// `next` step from `origin`, the killed half that starts at `v`,
    /// starts at `v`. An orbit walk needs no such proof:
    /// [`Body::orbit_walk`] proves its own members.
    ///
    /// # Panics
    ///
    /// Where it does not: on a tier-1-valid body, the `next` of a half
    /// ending at `v` starts at `v`.
    #[track_caller]
    pub(crate) fn require_starts_at(&self, he: HalfEdgeKey, v: VertexKey, origin: HalfEdgeKey) {
        assert!(
            self.half_edges.get(he).map(|data| data.start) == Some(v),
            "the anchor {he:?} a kill writes for {v:?}, one next step from {origin:?}, does \
             not start at {v:?}: on a tier-1-valid body the next of a half ending at a vertex \
             starts there"
        );
    }

    /// The first half-edge in arena order, other than `besides`, that
    /// starts at `v`: the incidence scan behind a kill's proof that it
    /// leaves `v` lone ([`Body::require_kill_anchors`]'s `Lone` proof) or
    /// that nothing it keeps starts at a vertex it removes
    /// ([`Body::require_vertex_unnamed`]). It reads the whole arena,
    /// since no walk from a killed half reaches a stranger a torn start
    /// put at `v`; a plan panics on a hit.
    pub(crate) fn starts_at_besides(
        &self,
        v: VertexKey,
        besides: &[HalfEdgeKey],
    ) -> Option<HalfEdgeKey> {
        let mut skip: SecondaryMap<HalfEdgeKey, ()> = SecondaryMap::new();
        for &he in besides {
            skip.insert(he, ());
        }
        self.half_edges
            .iter()
            .find(|&(he, data)| data.start == v && !skip.contains_key(he))
            .map(|(he, _)| he)
    }

    /// Proves the anchor writes of a kill that removes the half-edges
    /// `killed`, before it mutates: every `emanating` write, then the
    /// run it re-parents, then every loop write.
    ///
    /// One `(vertex, anchor, origin)` per `emanating` write, `origin`
    /// the killed half that starts at `vertex`. A
    /// [`KillAnchor::Step`] starts at `vertex`
    /// ([`Body::require_starts_at`]); a [`KillAnchor::Merged`] is
    /// proven by the caller's orbit walk and asks nothing here; a
    /// [`KillAnchor::Lone`] leaves `vertex` lone: no half-edge but
    /// `killed` starts at it, and a loop this kill writes is `Empty` at
    /// it. A kill that writes one vertex twice proves both writes.
    ///
    /// The run is proven by [`Body::require_run_of`], with `killed`.
    ///
    /// One `(loop, boundary)` per loop the kill keeps and re-anchors,
    /// and the loop the run mints if it mints one
    /// ([`KillInto::Minted`]). A
    /// `Cycle`'s `first` is not killed and lies in the loop once the
    /// kill has run: its `parent_loop`, or the run's destination for a
    /// member of the run. An `Empty` loop holds a vertex that `writes`
    /// anchors [`KillAnchor::Lone`] and keeps no member once the kill
    /// has run. An `Empty` loop is then the only loop `Empty` at its
    /// vertex.
    ///
    /// Each kill reads an anchor one `next` step from a killed half, and
    /// reads "no anchor" where that step lands on a killed half. A torn
    /// `next` can put the step on another vertex or into another loop,
    /// or land it on a killed half where the vertex or the loop keeps
    /// other members; a cycle walk it diverts through another loop
    /// hands the kill that loop's members as its run; and a torn start
    /// can put the vertex a kill empties a loop at on another lone
    /// vertex, leaving its own vertex with neither. The orbit and cycle
    /// walks from the killed half take the torn step first, so they
    /// close on the killed halves either way; the `Lone` and `Empty`
    /// proofs read the whole arena instead, bounded as the kill's orphan
    /// sweeps are. The validator reports the faults this refuses in pass
    /// 5 (`EmanatingStartMismatch`, `LoneVertexWithIncidence`,
    /// `EmptyLoopVertexWithEmanating`), in its cycle pass
    /// (`ParentLoopMismatch`, `UnreachableHalfEdge`), and as
    /// `MultiplyOwned` and `DanglingTopology`.
    ///
    /// # Panics
    ///
    /// At the first write that fails, naming it: every public door keeps
    /// the body tier-1-valid, where every one of them holds.
    #[track_caller]
    pub(crate) fn require_kill_anchors(
        &self,
        writes: &[(VertexKey, KillAnchor, HalfEdgeKey)],
        loops: &[(LoopKey, LoopBoundary)],
        killed: &[HalfEdgeKey],
        run: Option<KillRun<'_>>,
    ) {
        // Every loop write: the loop it lands on (`None`: the one the
        // run mints), the loop a refusal names, and the boundary.
        let minted = run.and_then(|run| match run.into {
            KillInto::Minted(boundary) => Some((None, run.from, boundary)),
            KillInto::Kept(_) => None,
        });
        let written: Vec<(Option<LoopKey>, LoopKey, LoopBoundary)> = loops
            .iter()
            .map(|&(r#loop, boundary)| (Some(r#loop), r#loop, boundary))
            .chain(minted)
            .collect();
        for &(vertex, anchor, origin) in writes {
            match anchor {
                KillAnchor::Step(step) => self.require_starts_at(step, vertex, origin),
                KillAnchor::Merged(_) => {}
                KillAnchor::Lone => {
                    let held = written
                        .iter()
                        .any(|&(_, _, boundary)| boundary == LoopBoundary::Empty { vertex });
                    let stray = self.starts_at_besides(vertex, killed);
                    assert!(
                        stray.is_none() && held,
                        "a kill takes {vertex:?}, where {origin:?} starts, for lone, and \
                         {stray:?} still starts there or no loop it writes is empty there \
                         ({held}): on a tier-1-valid body the vertex a kill's next step leaves \
                         without an anchor has no other half-edge, and its loop is the one the \
                         kill empties"
                    );
                }
            }
        }
        let mut moved: SecondaryMap<HalfEdgeKey, ()> = SecondaryMap::new();
        let mut joins = None;
        if let Some(KillRun {
            members,
            from,
            extent,
            into,
        }) = run
        {
            moved = self.require_run_of(members.iter().map(|m| m.key()), from, extent, killed);
            joins = match into {
                KillInto::Kept(r#loop) => Some(r#loop),
                KillInto::Minted(_) => None,
            };
        }
        let stays_in = |he: HalfEdgeKey, data: &HalfEdge, target: Option<LoopKey>| {
            !killed.contains(&he)
                && if moved.contains_key(he) {
                    joins == target
                } else {
                    Some(data.parent_loop) == target
                }
        };
        for (target, name, boundary) in written {
            let holds = match boundary {
                LoopBoundary::Cycle { first } => self
                    .half_edges
                    .get(first)
                    .is_some_and(|data| stays_in(first, data, target)),
                LoopBoundary::Empty { vertex } => {
                    writes
                        .iter()
                        .any(|&(lone, anchor, _)| lone == vertex && anchor == KillAnchor::Lone)
                        && !self
                            .half_edges
                            .iter()
                            .any(|(he, data)| stays_in(he, data, target))
                }
            };
            assert!(
                holds,
                "the {boundary:?} a kill writes for loop {name:?} does not hold once the kill \
                 has run: {CYCLES_ARE_CLAIMANTS}, so the anchor read one step from a killed half stays in the loop"
            );
            if let LoopBoundary::Empty { vertex } = boundary
                && let Some(other) = self.empty_at_besides(vertex, target.as_slice())
            {
                unreachable!(
                    "a kill empties loop {name:?} at {vertex:?}, where loop {other:?} is already \
                     empty: on a tier-1-valid body a vertex is the lone vertex of one empty loop, \
                     and a vertex a kill leaves lone had half-edges"
                );
            }
        }
    }

    /// Proves the run a plan's cycle walk took from `from` and moves
    /// out of it, before it mutates: every member claims `from`, so the
    /// move takes nothing out of a third loop; and for a
    /// [`RunExtent::Whole`] run, whose loop the plan removes or moves
    /// whole, no half-edge but the run and `killed` claims `from`, so
    /// none is left naming a dead loop or carrying a row the move does
    /// not dispose of. Returns the run as a set.
    ///
    /// A walk that steps `next` alone ([`Body::loop_cycle`]) can be
    /// diverted by a torn `next` through another loop and back, or
    /// closed past a member; one that checks each member's claim
    /// ([`Body::loop_cycle_of`]) can only be closed past one. The first
    /// proof catches the diversion, the second the closing. The second proof reads the whole arena, bounded
    /// as [`Body::require_kill_anchors`]'s `Lone` proof is. The
    /// validator reports these faults in its cycle pass
    /// (`ParentLoopMismatch`, `UnreachableHalfEdge`) and as
    /// `DanglingTopology`.
    ///
    /// # Panics
    ///
    /// Where either proof fails, naming the half-edge: on a tier-1-valid
    /// body a loop's `next` cycle is exactly the half-edges that claim it.
    #[track_caller]
    pub(crate) fn require_run_of(
        &self,
        members: impl IntoIterator<Item = HalfEdgeKey>,
        from: LoopKey,
        extent: RunExtent,
        killed: &[HalfEdgeKey],
    ) -> SecondaryMap<HalfEdgeKey, ()> {
        let mut run: SecondaryMap<HalfEdgeKey, ()> = SecondaryMap::new();
        for member in members {
            assert!(
                self.claims(member, from),
                "{member:?}, walked as a member of loop {from:?}'s cycle, does not claim it: {CYCLES_ARE_CLAIMANTS}"
            );
            run.insert(member, ());
        }
        if extent == RunExtent::Whole
            && let Some((stray, _)) = self.half_edges.iter().find(|&(he, data)| {
                data.parent_loop == from && !run.contains_key(he) && !killed.contains(&he)
            })
        {
            unreachable!(
                "{stray:?} claims loop {from:?} and its cycle walk does not reach it: {CYCLES_ARE_CLAIMANTS}"
            );
        }
        run
    }

    /// Proves that no record a kill keeps names the vertex `v` it
    /// removes: no half-edge but `moved` starts at `v`, then no loop but
    /// `killed` is `Empty` at `v`. `moved` is every half-edge the kill
    /// removes or re-bases off `v`, and `killed` every loop it removes.
    ///
    /// A plan reads what starts at `v` from an orbit walk, or finds `v`
    /// lone, and a torn `next`, start or boundary puts on `v` a record
    /// that neither reaches. Both proofs read the whole arena, one pass
    /// over the half-edges and one over the loops, bounded as
    /// [`Body::require_run_of`]'s `Whole` proof is. The validator reports
    /// what they would find as `DanglingTopology` once `v` is gone.
    ///
    /// # Panics
    ///
    /// Naming the first record that names `v`, in arena order: on a
    /// tier-1-valid body the orbit, or the lone vertex's empty loop, is
    /// everything that names a vertex.
    #[track_caller]
    pub(crate) fn require_vertex_unnamed(
        &self,
        v: VertexKey,
        moved: &[HalfEdgeKey],
        killed: &[LoopKey],
    ) {
        if let Some(he) = self.starts_at_besides(v, moved) {
            unreachable!(
                "a kill removes {v:?}, and {he:?}, which it keeps, starts there: on a \
                 tier-1-valid body a vertex's orbit holds every half-edge starting there"
            );
        }
        if let Some(r#loop) = self.empty_at_besides(v, killed) {
            unreachable!(
                "a kill removes {v:?}, and loop {loop:?}, which it keeps, is empty there: on a \
                 tier-1-valid body a vertex with half-edges is no loop's lone vertex",
                loop = r#loop
            );
        }
    }

    /// Proves that no half-edge but `halves`, the two a kill removes with
    /// it, names the edge `edge`: a torn `edge` field the edge's slots do
    /// not reach.
    /// [`require_halves`] proves the two are the edge's; this reads the
    /// whole half-edge arena, bounded as [`Body::require_run_of`]'s
    /// `Whole` proof is, so a kill runs it after every cheaper check.
    ///
    /// # Panics
    ///
    /// Naming the first other half-edge that names `edge`, in arena
    /// order: on a tier-1-valid body an edge's two slots are every
    /// half-edge naming it.
    #[track_caller]
    pub(crate) fn require_edge_unnamed(&self, edge: EdgeKey, halves: [HalfEdgeKey; 2]) {
        if let Some((he, _)) = self
            .half_edges
            .iter()
            .find(|&(he, data)| data.edge == edge && !halves.contains(&he))
        {
            unreachable!(
                "{he:?} names edge {edge:?}, whose slots hold {halves:?}: on a tier-1-valid \
                 body an edge's two slots are every half-edge naming it"
            );
        }
    }

    /// Proves that no record a kill keeps names either of the two
    /// half-edges `halves` it removes, once it has written what
    /// `clearing` says: no half-edge's `next` or `prev`, as the kill's
    /// links leave it, then no loop's `first`, no vertex's `emanating`
    /// and no slot of an edge but those `clearing` clears.
    ///
    /// A plan reads a killed half's neighbours from its own `next` and
    /// `prev`, the loops it re-anchors from the halves' `parent_loop`,
    /// and the endpoints from their `start`, and a torn link, `first`,
    /// `emanating` or slot names a killed half from a record none of
    /// those reach. The loops and vertices `clearing` clears are the
    /// ones whose anchor the kill writes, which
    /// [`Body::require_kill_anchors`] proves. The proof reads every
    /// half-edge, loop, vertex and edge once, bounded as
    /// [`Body::require_run_of`]'s `Whole` proof is.
    ///
    /// # Panics
    ///
    /// Naming the first record that names a killed half, in that order
    /// and in arena order within each arena: [`kill_leaves_dangling`].
    #[track_caller]
    pub(crate) fn require_killed_halves_unnamed(
        &self,
        halves: [HalfEdgeKey; 2],
        clearing: Clearing<'_>,
    ) {
        let killed = |he: HalfEdgeKey| halves.contains(&he);
        let by_link = self
            .half_edges
            .iter()
            .filter(|&(h, _)| !killed(h))
            .find_map(|(h, data)| {
                clearing
                    .links_of(h, data)
                    .into_iter()
                    .find(|&he| killed(he))
                    .map(|he| (EntityId::HalfEdge(h), he))
            });
        let by_loop = || {
            self.loops.iter().find_map(|(l, data)| match data.boundary {
                LoopBoundary::Cycle { first } if killed(first) && !clearing.clears_loop(l) => {
                    Some((EntityId::Loop(l), first))
                }
                _ => None,
            })
        };
        let by_vertex = || {
            self.vertices.iter().find_map(|(v, data)| {
                data.emanating
                    .filter(|&he| killed(he) && !clearing.clears_vertex(v))
                    .map(|he| (EntityId::Vertex(v), he))
            })
        };
        let by_edge = || {
            self.edges.iter().find_map(|(e, data)| {
                [data.he_plus, data.he_minus]
                    .into_iter()
                    .find(|&he| killed(he) && !clearing.clears_edge(e))
                    .map(|he| (EntityId::Edge(e), he))
            })
        };
        if let Some((from, he)) = by_link.or_else(by_loop).or_else(by_vertex).or_else(by_edge) {
            kill_leaves_dangling(from, EntityId::HalfEdge(he));
        }
    }

    /// Proves that no face but those in `clearing` lists the loop `l` a
    /// kill removes, as its outer loop or a ring, panicking
    /// ([`kill_leaves_dangling`]) naming the first that does in arena
    /// order. The half-edges that claim `l` are
    /// [`Body::require_run_of`]'s to prove.
    ///
    /// A plan reads the face `l` leaves from `l`'s own `face`, and a torn
    /// `rings` or `outer` lists it on a face that field does not name. The
    /// proof reads every face's list once, bounded as
    /// [`Body::require_run_of`]'s `Whole` proof is.
    #[track_caller]
    pub(crate) fn require_loop_unlisted(&self, l: LoopKey, clearing: Clearing<'_>) {
        let stray = self
            .faces
            .iter()
            .find(|&(face, data)| data.holds_loop(l) && !clearing.clears_face(face));
        if let Some((face, _)) = stray {
            kill_leaves_dangling(EntityId::Face(face), EntityId::Loop(l));
        }
    }

    /// Proves that no loop or shell but those in `clearing` names the face
    /// `f` a kill removes: no loop's `face` is `f`, then no shell lists
    /// it, panicking ([`kill_leaves_dangling`]) naming the first that
    /// does in arena order.
    ///
    /// A plan reads a face's loops from its `outer` and `rings`, and its
    /// shell from its `shell`, and a torn `face` or `faces` names `f` from
    /// a record neither reaches. The proof reads every loop and every
    /// shell's list once, bounded as [`Body::require_run_of`]'s `Whole`
    /// proof is.
    #[track_caller]
    pub(crate) fn require_face_unnamed(&self, f: FaceKey, clearing: Clearing<'_>) {
        let by_loop = self
            .loops
            .iter()
            .find(|&(l, data)| data.face == f && !clearing.clears_loop(l))
            .map(|(l, _)| EntityId::Loop(l));
        let by_shell = || {
            self.shells
                .iter()
                .find(|&(s, data)| data.faces.contains(&f) && !clearing.clears_shell(s))
                .map(|(s, _)| EntityId::Shell(s))
        };
        if let Some(from) = by_loop.or_else(by_shell) {
            kill_leaves_dangling(from, EntityId::Face(f));
        }
    }

    /// Proves that no face or solid but those in `clearing` names the
    /// shell `s` a kill removes: no face's `shell` is `s`, then no solid
    /// lists it, panicking ([`kill_leaves_dangling`]) naming the first
    /// that does in arena order. Read as
    /// [`Body::require_face_unnamed`] reads, and bounded as it is.
    #[track_caller]
    pub(crate) fn require_shell_unnamed(&self, s: ShellKey, clearing: Clearing<'_>) {
        let by_face = self
            .faces
            .iter()
            .find(|&(f, data)| data.shell == s && !clearing.clears_face(f))
            .map(|(f, _)| EntityId::Face(f));
        let by_solid = || {
            self.solids
                .iter()
                .find(|&(so, data)| data.shells.contains(&s) && !clearing.clears_solid(so))
                .map(|(so, _)| EntityId::Solid(so))
        };
        if let Some(from) = by_face.or_else(by_solid) {
            kill_leaves_dangling(from, EntityId::Shell(s));
        }
    }

    /// Proves that no shell but those in `clearing` names the solid a
    /// kill removes as its `solid`, panicking ([`kill_leaves_dangling`])
    /// naming the first that does in arena order. Read as [`Body::require_face_unnamed`] reads, and
    /// bounded as it is.
    #[track_caller]
    pub(crate) fn require_solid_unnamed(&self, solid: SolidKey, clearing: Clearing<'_>) {
        if let Some((s, _)) = self
            .shells
            .iter()
            .find(|&(s, data)| data.solid == solid && !clearing.clears_shell(s))
        {
            kill_leaves_dangling(EntityId::Shell(s), EntityId::Solid(solid));
        }
    }

    /// **A make operator's gate on its new edge**, from `u` at `p_u`
    /// to `w` at `p_w` in `faces`: the spec `curve` states, held to
    /// `adjacent` and certified ([`Body::certify_edge_spec`]); or no
    /// carrier, where `curve` is the chord sugar at one vertex (a
    /// self-loop until described) or a null joint, which sits on one
    /// stored point by structure and is refused
    /// [`EulerOpError::JointAcrossPoints`] across two. An edge with no
    /// carrier asks nothing of any geometry, the session box included
    /// ([`crate::null`]). Pure.
    pub(crate) fn gate_new_edge(
        &self,
        curve: NewCurve<T>,
        (u, p_u): (VertexKey, Point3<T>),
        (w, p_w): (VertexKey, Point3<T>),
        faces: [FaceKey; 2],
        adjacent: impl FnOnce(&EdgeCurveSpec<T>) -> Result<(), EulerOpError>,
        tol: Tol,
    ) -> Result<NewEdge<T>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let kept = curve.kept();
        match curve.spec(self, u == w, p_u, p_w) {
            Ok(spec) => {
                adjacent(&spec)?;
                Self::certify_edge_spec(
                    &crate::wedge_reach::FacePoints::of(self),
                    Origin::Callers,
                    EdgeSubject::Minted,
                    None,
                    &kept,
                    spec,
                    p_u,
                    p_w,
                    faces,
                    tol,
                )
                .map(NewEdge::Certified)
            }
            Err(crate::null::NoCarrier::Joint) => {
                let key = |v| proven(&self.vertices, v, EntityId::Vertex).point;
                if key(u) == key(w) {
                    Ok(NewEdge::NoCarrier(crate::null::NoCarrier::Joint))
                } else {
                    Err(EulerOpError::JointAcrossPoints { from: u, to: w })
                }
            }
            Err(kind) => Ok(NewEdge::NoCarrier(kind)),
        }
    }

    /// **The row of a new edge along `half`'s**, for the `mef` that parts
    /// `half` off alone: the new plus half takes `half`'s place in the loop,
    /// on `half`'s chart, carrier and interval ([`NewCurve::Along`]), so its
    /// image is `half`'s, row and certificate.
    ///
    /// Nothing else is stated. The caller glues the new face, between `half`
    /// and the new minus half, into another, whose chart those two are then
    /// on; and a joint left unstated is derived where the body is completed.
    ///
    /// `None` where `half` is on no spline chart, whose rows the site
    /// mint derives, or stores no row there: the face is not minted.
    fn rows_along(&self, half: HalfEdgeKey) -> Option<SiteRows<T>> {
        let on = self.proven_face(self.face_of_half_edge(half)?);
        on.slot().described().ok()?.spline_chart()?;
        Some(SiteRows::Mint {
            images: vec![(SiteHalf::NewPlus, self.pcurve(half)?.clone())],
            joints: Vec::new(),
        })
    }

    /// [`Body::plan_site_rows`] for a make operator's new edge: none
    /// where it has no carrier, whose halves hold their loops open
    /// until the door that releases them mints their rows, as
    /// [`Body::mev_null`](crate::construction::Construct::mev_null)'s do.
    pub(crate) fn plan_new_site_rows(
        &self,
        touched: &[LoopKey],
        faces: impl FnOnce(&Self) -> Result<Vec<SiteFace<T>>, EulerOpError>,
        edge: &NewEdge<T>,
        tol: Tol,
    ) -> Result<Vec<SiteRows<T>>, EulerOpError> {
        match edge {
            NewEdge::Certified(curve) => self.plan_site_rows(touched, faces, curve, tol),
            NewEdge::NoCarrier(_) => Ok(Vec::new()),
        }
    }

    /// Inserts a make operator's new edge's curve entry.
    pub(crate) fn add_new_edge_curve(&mut self, edge: NewEdge<T>) -> CurveKey {
        self.curves.insert(match edge {
            NewEdge::Certified(curve) => crate::null::CurveGeom::Certified(curve),
            NewEdge::NoCarrier(kind) => crate::null::CurveGeom::NoCarrier(kind),
        })
    }

    /// The attachment gate (D4 ¶2 at operation time): certifies an
    /// [`EdgeCurveSpec`] against its endpoint points, with surface keys
    /// resolved from this body's arena, through the scalar's edge door
    /// ([`geom_brep::EdgeCurve::attach`]), as `origin`'s data
    /// ([`Origin`]).
    /// `edge` is the existing edge whose stored image and certificate
    /// the spec is read against (a re-description, a split child, a
    /// merged member), `None` where the door mints a new edge; `subject`
    /// is the edge a refusal names, which for a split's second child is
    /// the minted one though `edge` is its parent; `faces` are the two faces the edge bounds as this door
    /// leaves them, read as the body stands before it (the face a minted
    /// strut or chord lies in, twice), which lever its wedge
    /// ([`fn@crate::wedge_reach`]). Those are not always the faces of the
    /// operation's result: a boolean splits an operand's edge against
    /// that operand's untrimmed faces, and later discards one piece of a
    /// face a chord divides. What guarantees the result is the at-rest
    /// gate, which re-reads every edge at the faces it bounds there
    /// (tier 3's re-certification and check 4). The locus certificate
    /// of `edge`'s own curve, and those `kept` (what a door holds of the
    /// curve it mints a piece of), are read where they cover the spec, and
    /// one is proved where none does ([`geom_brep::EdgeCurve::attach`]):
    /// so each child of a split reads its parent's.
    /// The body is `points`', which a door that certifies several edges
    /// of one face shares between them.
    /// Pure (no mutation) — ops call it inside their precondition phase.
    ///
    /// # Errors
    ///
    /// [`EulerOpError::DescriptionUncertified`] on the door's refusal.
    #[allow(clippy::too_many_arguments)] // the certification's, plus whose data it is
    pub(crate) fn certify_edge_spec(
        points: &crate::wedge_reach::FacePoints<'_, T>,
        origin: Origin,
        subject: EdgeSubject,
        edge: Option<EdgeKey>,
        kept: &[geom_brep::Kept<T>],
        spec: EdgeCurveSpec<T>,
        p_start: Point3<T>,
        p_end: Point3<T>,
        faces: [FaceKey; 2],
        tol: Tol,
    ) -> Result<EdgeCurve<T>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let body = points.body();
        let band = Band::linear(tol).map_err(EulerOpError::Band)?;
        // The spec moves into certification; the reach reads its own
        // copy of the carrier for its bound from above.
        let carrier = spec.carrier.clone();
        let reach_read =
            points.wedge_reach(faces, &carrier, (spec.param_start, spec.param_end), band);
        let reach = reach_read.bounds();
        let stated = spec
            .description
            .resting_pair()
            .zip(edge)
            .and_then(|(pair, edge)| body.stated_pair_image(edge, pair));
        let own = edge
            .and_then(|edge| body.edge(edge))
            .and_then(crate::live::EdgeView::certified)
            .map(geom_brep::Kept::of_edge);
        let kept: Vec<_> = kept.iter().cloned().chain(own).collect();
        crate::policy_lane::attach(
            origin,
            spec,
            p_start,
            p_end,
            |k| body.resolve_surface(k),
            reach,
            band,
            stated.as_ref(),
            &kept,
        )
        .map_err(|error| EulerOpError::DescriptionUncertified {
            edge: subject,
            error,
        })
    }

    /// **`spec`, restated from an edge over another interval, with the
    /// images it states placed over its own** on this body's surfaces
    /// ([`EdgeCurveSpec::placed`]): what a door that cuts, joins or
    /// re-anchors an edge does before it certifies.
    ///
    /// # Errors
    ///
    /// [`EulerOpError::DescriptionUncertified`] naming `subject`.
    pub(crate) fn placed_spec(
        &self,
        subject: EdgeSubject,
        spec: EdgeCurveSpec<T>,
        band: Band,
    ) -> Result<EdgeCurveSpec<T>, EulerOpError> {
        spec.placed(|key| self.get_surface(key).ok(), band)
            .map_err(|error| EulerOpError::DescriptionUncertified {
                edge: subject,
                error,
            })
    }

    /// The image `edge` already carries on the spline side of its
    /// `OnPair` description's `pair`: the pcurve the mint stored on the half of
    /// `edge` bounding a face of that surface, which certification then
    /// meters as it stands rather than derive another — at the op and
    /// at rest alike (tier 3's re-certification). `None` where nothing
    /// is stored.
    ///
    /// **A fit stored there is handed on as its door admitted it**
    /// (`Pcurve::Fitted`): the incidence limb meters the drawn net as a
    /// witness of where the carrier lies on the wall, and its residual
    /// bounds the carrier against the wall, not the fit, so no reader
    /// takes the fit's net for the boundary's (DL5.2). At another scalar
    /// the fit crosses as no image (`copy_out`, DL5.3), and the door there
    /// derives its own.
    pub(crate) fn stated_pair_image(
        &self,
        edge: EdgeKey,
        pair: geom_brep::SurfacePair,
    ) -> Option<geom_brep::StatedImage<T>> {
        let edge_data = self.edges.get(edge)?;
        [edge_data.he_plus, edge_data.he_minus]
            .into_iter()
            .find_map(|he| {
                let surface = self.faces.get(self.face_of_half_edge(he)?)?.surface;
                let on_pair = pair.keys().contains(&surface);
                let spline = self.get_surface(surface).ok()?.spline_chart().is_some();
                (on_pair && spline).then_some((he, surface))
            })
            .and_then(|(he, surface)| {
                Some(geom_brep::StatedImage {
                    surface,
                    pcurve: self.pcurve(he)?.pcurve().clone(),
                })
            })
    }

    /// `edge`'s two endpoint points, `he_plus` forward order (the
    /// interval's `t₀` end is `start(he_plus)`, its `t₁` end
    /// `start(he_minus)`), once `run` has moved onto a vertex at
    /// `p_new`: `p_new` at a half in the run, the half's current start
    /// point elsewhere. The one reading of "the endpoints the move
    /// gives it" that both re-basing doors certify against. Pure.
    ///
    /// `edge` is an edge of the run's ([`Body::run_edges`]), and every
    /// key read past it is a link a tier-1-valid body resolves.
    #[track_caller]
    pub(crate) fn rebased_endpoints(
        &self,
        edge: EdgeKey,
        run: &[HalfEdgeKey],
        p_new: Point3<T>,
    ) -> (Point3<T>, Point3<T>) {
        let edge_data = proven(&self.edges, edge, EntityId::Edge);
        let endpoint = |he: HalfEdgeKey, field| -> Point3<T> {
            if run.contains(&he) {
                return p_new;
            }
            let start = linked(
                &self.half_edges,
                he,
                EntityId::HalfEdge,
                EntityId::Edge(edge),
                field,
            )
            .start;
            self.linked_vertex_point(start, EntityId::HalfEdge(he), "start")
        };
        (
            endpoint(edge_data.he_plus, "he_plus"),
            endpoint(edge_data.he_minus, "he_minus"),
        )
    }

    /// Every edge with a half-edge in `run`, once, in run order: the
    /// unit both re-basing gates give one verdict per, since a
    /// self-loop at the moved vertex has both halves in the run. Pure.
    /// `run` is a walk's members, proven live.
    #[track_caller]
    pub(crate) fn run_edges(&self, run: &[HalfEdgeKey]) -> Vec<EdgeKey> {
        let mut edges: Vec<EdgeKey> = Vec::with_capacity(run.len());
        let mut seen = std::collections::BTreeSet::new();
        for &moved in run {
            let edge = proven(&self.half_edges, moved, EntityId::HalfEdge).edge;
            if seen.insert(edge) {
                edges.push(edge);
            }
        }
        edges
    }

    /// What moving `run` makes of `edge` before any band is asked: its
    /// certified carrier, which the move re-bases; `None` for a null
    /// edge with BOTH halves in the run, which moves whole and stays
    /// one vertex by structure; and [`EulerOpError::RebasedNoCarrier`]
    /// for a null edge with one half in it
    /// ([`Body::certify_rebased_run`] says why). The null arm of both
    /// re-basing gates and of [`Body::kev`](crate::construction::Construct::kev)'s keys-only one. Pure.
    pub(crate) fn rebased_carrier(
        &self,
        edge: EdgeKey,
        run: &[HalfEdgeKey],
    ) -> Result<Option<&EdgeCurve<T>>, EulerOpError> {
        let edge_data = self.proven_edge(edge);
        match edge_data.curve() {
            crate::null::CurveGeom::Certified(curve) => Ok(Some(curve)),
            // Not a withheld edge: it has a locus, which the move changes.
            curve
                if curve.stands_at_no_locus()
                    && run.contains(&edge_data.record().he_plus)
                    && run.contains(&edge_data.record().he_minus) =>
            {
                Ok(None)
            }
            crate::null::CurveGeom::NoCarrier(_) => Err(EulerOpError::RebasedNoCarrier { edge }),
        }
    }

    /// The **re-basing gate**: every edge of a run of half-edges about
    /// to start at a vertex whose point is `p_new`, re-certified
    /// against the endpoints it will have once the run has moved.
    ///
    /// A fan site re-parents half-edges, not carriers: an
    /// edge whose start moves keeps the [`EdgeCurve`] it was certified
    /// with, which pins `carrier(t₀)` to the point the edge USED to
    /// run from. So the operator asks, before it mutates, whether that
    /// certificate is still true of the edge it is about to make —
    /// through [`EdgeCurve::recertify`], the same door `split_edge`
    /// certifies its children through, which runs every check again and
    /// reads the edge's locus certificate only where that covers the edge
    /// as it stands ([`geom_brep::LocusCertificate::covers`]). Where it
    /// holds the certificate is carried untouched (the coincident-point case: no endpoint
    /// moved, so nothing is re-minted and no byte changes); where it
    /// fails because of the move the operator refuses
    /// [`EulerOpError::RebasedCarrier`] naming the edge.
    ///
    /// **Exact re-certification, never a re-fit.** The description is
    /// authoritative (D2/U2) and the carrier is its certified cache,
    /// so re-fitting a moved edge would mean minting a description no
    /// modeler stated: an `Intersection`'s locus is its two surfaces'
    /// and moving an endpoint off it is a contradiction, a `Chart`
    /// image's pcurve IS the authority record, a `Scaffold` names a
    /// mapped source, and even a conventional line or circle would
    /// have its direction and interval recomputed — the silent
    /// geometry move [`Body::describe_at_rest`](crate::construction::Construct::describe_at_rest) refuses to make. A
    /// re-description is [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve)'s, with the caller's
    /// own spec.
    ///
    /// **A move is refused where the ends it gives an edge are not shown
    /// to lie on the edge's curve.** Tier 3 reads every edge at rest,
    /// against its two faces as they stand then, so a failure that says
    /// nothing against the new ends is carried. Two are:
    ///
    /// - **An endpoint residual the edge already has**: the gate asks the
    ///   same question of the endpoints the edge has NOW, and carries it
    ///   where that fails the same way, the carrier having already missed
    ///   its own endpoint. No re-basing door leaves one (this gate refuses, and
    ///   both kill doors refuse or re-describe what a merge would strand),
    ///   so it is fed only by a body that arrives with one.
    /// - **Any check read after the endpoint pins**
    ///   ([`past_the_endpoint_pins`]): that it refused says that the ends
    ///   the move gives the edge passed, and none of those checks reads
    ///   an end, so none is asked again: a move that mends a stale end
    ///   passes here. What does change under them is the edge's two faces: a
    ///   finish moves ends while faces are half joined, and a wedge
    ///   levered at such a face's reach can go undecided where the wedge
    ///   the edge was minted at, and the one the finish leaves it, cross.
    ///
    /// Every other failure is refused, whether or not the edge had it
    /// before the move: a check read before the pins hides what the pins
    /// would say, and an endpoint read in band shows neither.
    ///
    /// **A null edge is refused where the run moves one of its ends and
    /// not the other** ([`EulerOpError::RebasedNoCarrier`]). It carries
    /// no certificate ([`crate::CurveGeom::NoCarrier`]); what it has
    /// instead is the F9 shape [`Body::mev_null`](crate::construction::Construct::mev_null) minted, a zero-length
    /// edge at ONE point. Where the run holds BOTH its halves (a null
    /// self-loop at the moved vertex), both ends move onto the one new
    /// vertex, so the edge stays one vertex and one point by structure
    /// and the gate carries it without asking anything. Where the run
    /// holds exactly one half, the moved end lands on `p_new` and the
    /// other stays on `p_old`, and whether those are one point is the
    /// exact question below, which the gate does not ask: it refuses,
    /// at the old point as at any other.
    ///
    /// **The question this gate does not ask: is `p_new` the point
    /// `p_old`, bit for bit.** Bitwise, not within band, because a point
    /// within band of the old one is still a move, and carrying a
    /// certificate (or a null edge's one-point shape) across it is the
    /// staleness this gate exists to close; a band decision
    /// (`Decide::sign_within` over a distance) is the wrong question and
    /// has an `Indeterminate` arm besides. At this gate's bound,
    /// `T: Real`, there is no door for the exact question: `Point3<T>`
    /// derives no `PartialEq`, `Real` offers no bit accessor, and
    /// `Real::register_equal` is a site-allowlisted identity axiom, not
    /// an equality. A bit comparison of points could be spelled one
    /// bound up, at `T: Bounds`, by comparing `lo()`/`hi()` bits, so the
    /// absence of a door is not what decides; `docs/DESIGN.md`'s
    /// standing outcome that
    /// production bit-identity coincidence checking is RETIRED is, and
    /// whether a kernel gate may ask this question, and through which
    /// door, is on
    /// `work/topo/the-re-basing-gate-refuses-m7-8-where-nothing-moves.md`.
    /// Every other doc that meets this question points here.
    ///
    /// **Each edge is certified again through the scalar's edge door**
    /// ([`geom_brep::EdgeCurve::reattach`]): every check where the
    /// scalar certifies (its locus read by its support), nothing where it
    /// never does. A run
    /// moving one half of a null edge is refused at the old point at
    /// every scalar, an over-refusal of a move that moves nothing. A fan split that
    /// keeps the old point is [`Body::mev_null`](crate::construction::Construct::mev_null)'s, which copies the old
    /// point and so skips this gate structurally; every kernel run site
    /// (the splitting and boolean pipelines' null-edge insertion) goes
    /// through it. That is the no-move SPLIT, not an atomic or an
    /// at-rest-certified door: its new edge is a null edge, which tier 2
    /// refuses at rest; describing it afterwards through
    /// [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve) is a second call, which can fail on its
    /// own and leave that null edge behind; and on the M7-8 pillow the
    /// only spec that certifies there (a closed circle at the point)
    /// passes tiers 1 and 2 and not tier 3, since the edge lies where
    /// its two faces meet in a line.
    ///
    /// Pure (no mutation) — one verdict per EDGE in run order (D9),
    /// since a self-loop at the moved vertex has both halves in the
    /// run and both endpoints moving.
    pub(crate) fn certify_rebased_run(
        &self,
        run: &[HalfEdgeKey],
        p_new: Point3<T>,
        tol: Tol,
    ) -> Result<(), EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let band = Band::linear(tol).map_err(EulerOpError::Band)?;
        for edge_key in self.run_edges(run) {
            let Some(curve) = self.rebased_carrier(edge_key, run)? else {
                continue;
            };
            let (p_start, p_end) = self.rebased_endpoints(edge_key, run, p_new);
            let surfaces = |k| self.resolve_surface(k);
            let reach_read = crate::wedge_reach::wedge_reach_unfinished(
                self,
                crate::edge_faces(self, edge_key),
                curve.carrier(),
                curve.params(),
                band,
            );
            let reach = reach_read.bounds();
            let recertify = |start, end| {
                let origin = Origin::Kernels(KernelSite::ReBasedRun);
                crate::policy_lane::reattach(origin, curve, start, end, surfaces, reach, band, None)
            };
            let Err(error) = recertify(p_start, p_end) else {
                continue;
            };
            if past_the_endpoint_pins(error) {
                continue;
            }
            if is_endpoint_residual(error) {
                // Ask the same question of the endpoints it has NOW: an
                // identical answer means that this move is not what made
                // it false.
                let (now_start, now_end) = self.rebased_endpoints(edge_key, &[], p_new);
                if recertify(now_start, now_end).err() == Some(error) {
                    continue;
                }
            }
            return Err(EulerOpError::RebasedCarrier {
                edge: edge_key,
                error,
            });
        }
        Ok(())
    }

    /// **The move that joins vertices on two stored points**: each of
    /// `vertices` rebound onto `onto`'s stored point.
    ///
    /// That two stored points are one point is a coincidence, which its
    /// margin decides whatever their bits (`[verdicts]`): the distance
    /// between each vertex's point and `onto`'s, decided in the band,
    /// joins at Zero, refuses [`EulerOpError::PointsApart`] apart and
    /// [`EulerOpError::PointsUndecided`] in the band. The rebind moves the
    /// vertex up to the band, so every edge ending at a moved vertex is
    /// certified again with its ends where the move leaves them
    /// ([`Body::certify_rebased_run`] over the moved vertices' fans,
    /// read as one run, so an edge between two of them moves at both
    /// ends). A vertex already on `onto`'s point moves nothing and is
    /// asked nothing. Each refusal comes before any write, so it leaves
    /// the body untouched; on `Ok` each old point no vertex sits on any
    /// longer is freed ([`Body::share_point`]).
    ///
    /// # Errors
    ///
    /// [`EulerOpError::Argument`] where `onto` or a vertex does not
    /// resolve; the two above; [`Body::certify_rebased_run`]'s.
    pub(crate) fn join_vertices_onto(
        &mut self,
        vertices: &[VertexKey],
        onto: VertexKey,
        tol: Tol,
    ) -> Result<(), EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let band = Band::linear(tol).map_err(EulerOpError::Band)?;
        let target = lookup(&self.vertices, onto, EntityId::Vertex, Arg("onto"))?.point;
        let p_onto = self.resolve_vertex_point(onto, Arg("onto"))?;
        let mut moved = Vec::with_capacity(vertices.len());
        for &vertex in vertices {
            let key = lookup(&self.vertices, vertex, EntityId::Vertex, Arg("vertices"))?.point;
            if key == target {
                continue;
            }
            let p = self.resolve_vertex_point(vertex, Arg("vertices"))?;
            match geom_core::k_stats::decide_magnitude_reported(
                VertexJoinRead::Join,
                geom_core::Margin::norm3(p - p_onto),
                band,
            ) {
                Ok((geom_core::k_stats::Magnitude::Zero, _)) => moved.push(vertex),
                Ok((geom_core::k_stats::Magnitude::Positive, margin)) => {
                    return Err(EulerOpError::PointsApart {
                        vertex,
                        onto,
                        margin,
                    });
                }
                Err(diag) => {
                    return Err(EulerOpError::PointsUndecided {
                        vertex,
                        onto,
                        diag: diag.erased(),
                    });
                }
            }
        }
        let run: Vec<HalfEdgeKey> = moved
            .iter()
            .flat_map(|&v| self.vertex_orbit_linked(v))
            .collect();
        self.certify_rebased_run(&run, p_onto, tol)?;
        if self.share_point(&moved, target).is_none() {
            unreachable!("every vertex the move rebinds, and `onto`, resolved above");
        }
        Ok(())
    }

    /// Resolves `spec` against `parent` — the face a new face is
    /// minted from, or the face re-charted in place — in a door's plan
    /// phase: whether the spec lands on the parent's chart, and the
    /// [`crate::entity::Face::sense`] the face carries. D1's
    /// orientation bullet, implemented once:
    ///
    /// - **On the parent's chart** ([`Body::same_chart`]: one key, or
    ///   keys sharing one payload; `Inherit` always), the bit is
    ///   derived from the operator's topology: the parent's for
    ///   [`ParentSide::With`], its negation for
    ///   [`ParentSide::Against`]. A spec that states the other bit is
    ///   refused.
    /// - **On any other chart**, the stated bit is written as given.
    ///   Nothing is defaulted: the chart normal is the caller's, and so
    ///   is the side the material lies on against it.
    ///
    /// Where the parent bounds no region yet (an `mvfs` seed), its bit
    /// and so the derived one are provisional; the constructor states
    /// the honest bit when it charts the face.
    ///
    /// The chart question is asked here once, before any key is
    /// minted, and the door takes [`ResolvedFace::on_parent_chart`]
    /// for its pcurve rows as well as its bit.
    ///
    /// # Errors
    ///
    /// [`BadArgument::StaleGeometry`] if the spec's `Shared` key does
    /// not resolve; then [`EulerOpError::SenseContradictsChart`].
    pub(crate) fn resolve_face_surface(
        &self,
        spec: &FaceSurface<T>,
        parent: FaceKey,
        (parent_surface, parent_sense): (SurfaceKey, geom_brep::FaceSense),
        side: ParentSide,
    ) -> Result<ResolvedFace, EulerOpError> {
        if let FaceSurface::Shared { key, .. } = spec
            && !self.surfaces.contains_key(*key)
        {
            return Err(Arg("surface").miss_geometry(GeomRef::Surface(*key)));
        }
        if let FaceSurface::New {
            surface: Surface::Approx(_),
            ..
        } = spec
        {
            return Err(EulerOpError::ApproxUncertified);
        }
        let on_parent_chart = self.same_chart_spec(parent_surface, spec);
        let derived = match side {
            ParentSide::With => parent_sense,
            ParentSide::Against => !parent_sense,
        };
        let sense = match *spec {
            FaceSurface::Inherit => derived,
            FaceSurface::New { sense, .. }
            | FaceSurface::Slot { sense, .. }
            | FaceSurface::Shared { sense, .. }
            | FaceSurface::Pending { sense } => {
                if on_parent_chart && sense != derived {
                    return Err(EulerOpError::SenseContradictsChart {
                        face: parent,
                        stated: sense.same_sense(),
                        derived: derived.same_sense(),
                    });
                }
                sense
            }
        };
        Ok(ResolvedFace {
            on_parent_chart,
            sense,
        })
    }

    /// Mutation half of [`FaceSurface`] resolution: the new face's
    /// surface key — `inherit` for `Inherit`, a fresh insertion for
    /// `New` (part of the op's documented minting order), the given key
    /// for `Shared` (pre-validated by
    /// [`Body::resolve_face_surface`]).
    pub(crate) fn mint_face_surface(
        &mut self,
        spec: FaceSurface<T>,
        inherit: SurfaceKey,
    ) -> SurfaceKey {
        match spec {
            FaceSurface::Inherit => inherit,
            FaceSurface::New { surface, .. } => self.add_slot(plain_resolved(surface)),
            FaceSurface::Slot { slot, .. } => self.add_slot(slot),
            FaceSurface::Pending { .. } => self.add_pending_surface(),
            FaceSurface::Shared { key, .. } => key,
        }
    }

    /// Mints an edge with provisional half-edge slots (the halves are
    /// minted next by [`Body::mint_halves`], which patches the slots).
    pub(crate) fn mint_edge(&mut self, curve: CurveKey, provenance: &Provenance) -> EdgeKey {
        self.add_edge(
            Edge {
                // Provisional: the halves do not exist yet; patched by
                // mint_halves.
                he_plus: HalfEdgeKey::default(),
                he_minus: HalfEdgeKey::default(),
                curve,
            },
            provenance.clone(),
        )
    }

    /// Mints an edge's two halves (`he_plus` first, then `he_minus` —
    /// part of every op's documented minting order) and wires the
    /// edge ↔ half-edge bijection. Each half is described by its
    /// `(start vertex, parent loop)` pair; `next`/`prev` are left
    /// provisional (null keys) for the caller's splice — which is why
    /// the halves come back [`Live`]: they were just inserted, and the
    /// caller's next act is to splice them.
    pub(crate) fn mint_halves(
        &mut self,
        edge: EdgeKey,
        plus: (VertexKey, LoopKey),
        minus: (VertexKey, LoopKey),
        provenance: &Provenance,
    ) -> (Live, Live) {
        let half = |(start, parent_loop): (VertexKey, LoopKey)| HalfEdge {
            edge,
            start,
            parent_loop,
            next: HalfEdgeKey::default(), // provisional; caller splices
            prev: HalfEdgeKey::default(), // provisional; caller splices
        };
        let he_plus = self.add_half_edge(half(plus), provenance.clone());
        let he_minus = self.add_half_edge(half(minus), provenance.clone());
        let Some(e) = self.get_edge_mut(edge) else {
            unreachable!(
                "mint_halves: `edge` comes from `mint_edge` in the caller's same mutation phase"
            )
        };
        e.he_plus = he_plus;
        e.he_minus = he_minus;
        let (Some(he_plus), Some(he_minus)) = (Live::of(self, he_plus), Live::of(self, he_minus))
        else {
            unreachable!("mint_halves: both halves were inserted four statements above")
        };
        (he_plus, he_minus)
    }

    /// **The pcurve rows the surgery's new halves need**, one plan per
    /// face they land on, decided before the surgery mutates: the site
    /// mint as an Euler operator runs it, over [`Body::plan_site_mint`].
    /// `faces` describes the faces as the surgery will leave them.
    pub(crate) fn plan_site_rows(
        &self,
        touched: &[LoopKey],
        faces: impl FnOnce(&Self) -> Result<Vec<SiteFace<T>>, EulerOpError>,
        edge: &EdgeCurve<T>,
        tol: Tol,
    ) -> Result<Vec<SiteRows<T>>, EulerOpError> {
        self.plan_site_mint(
            touched,
            |body, _| faces(body),
            crate::pcurves::SiteCarriers::New(edge),
            tol,
        )
    }

    /// **A site mint's plan**: which faces it re-mints, and the rows it
    /// writes onto each, decided before its door mutates.
    ///
    /// `touched` names the loops the door's halves are in, as the body
    /// holds them now; their faces are what [`Body::plan_site_mint_of`]
    /// reads, each loop resolved as its face is reached.
    ///
    /// # Errors
    ///
    /// [`Body::plan_site_mint_of`]'s. `touched` are loops the door
    /// already resolved.
    pub(crate) fn plan_site_mint(
        &self,
        touched: &[LoopKey],
        faces: impl FnOnce(
            &Self,
            &[(FaceKey, crate::pcurves::SiteFrom)],
        ) -> Result<Vec<SiteFace<T>>, EulerOpError>,
        curves: crate::pcurves::SiteCarriers<'_, T>,
        tol: Tol,
    ) -> Result<Vec<SiteRows<T>>, EulerOpError> {
        let read = touched
            .iter()
            .map(|&lk| proven(&self.loops, lk, EntityId::Loop).face);
        self.plan_site_mint_of(read, faces, curves, Some(tol))
    }

    /// **A site mint's plan over the faces whose rows decide it**
    /// (`read`, as the body holds them now, a face named twice read
    /// once), decided before its door mutates.
    ///
    /// Each face is read first, once — one walk of each face on a
    /// chart that mints — and only a face
    /// [`crate::pcurves::site_rows_from`] reads further can be
    /// re-minted; every other face is left as found. So whether the
    /// door reads more than those faces, and whether it can refuse
    /// here, depends on them alone — never on rows held elsewhere in
    /// the body — and when none is read further, `faces` does not run.
    /// `faces` is handed those faces as found and describes the faces
    /// as the door leaves them; [`crate::pcurves::site_rows`] decides
    /// each one. `curves` carries the door's new or described halves
    /// ([`crate::pcurves::SiteCarriers`]). `tol` is
    /// the band the rows are derived at; `None` for a keys-only door,
    /// which derives nothing and refuses
    /// [`crate::pcurves::SiteRowRefusal::KeysOnly`] where a face would
    /// be written ([`crate::pcurves::site_rows_owed`]).
    ///
    /// # Errors
    ///
    /// Only when a face is read further: what `faces` raises, then
    /// [`EulerOpError::PcurveMint`] naming the face.
    ///
    /// # Panics
    ///
    /// Where a face of `read`, read out of the body's records, or its
    /// surface, or a loop's walk, or a half's edge or curve, does not
    /// resolve ([`crate::pcurves::site_rows_from`]).
    pub(crate) fn plan_site_mint_of(
        &self,
        read: impl IntoIterator<Item = FaceKey>,
        faces: impl FnOnce(
            &Self,
            &[(FaceKey, crate::pcurves::SiteFrom)],
        ) -> Result<Vec<SiteFace<T>>, EulerOpError>,
        curves: crate::pcurves::SiteCarriers<'_, T>,
        tol: Option<Tol>,
    ) -> Result<Vec<SiteRows<T>>, EulerOpError> {
        let mut minted: Vec<(FaceKey, crate::pcurves::SiteFrom)> = Vec::new();
        let mut seen: Vec<FaceKey> = Vec::new();
        for face in read {
            if seen.contains(&face) {
                continue;
            }
            seen.push(face);
            let view = self.proven_face(face);
            if let Some(from) = crate::pcurves::site_rows_from(self, face, view.slot()) {
                minted.push((face, from));
            }
        }
        if minted.is_empty() {
            return Ok(Vec::new());
        }
        let described = faces(self, &minted)?;
        let from_of = |face: &SiteFace<T>| {
            minted
                .iter()
                .find(|(f, _)| *f == face.rows_from)
                .map(|(_, from)| from)
        };
        let Some(tol) = tol else {
            for face in &described {
                let Some(from) = from_of(face) else { continue };
                let refused = |refusal| EulerOpError::PcurveMint {
                    face: face.rows_from,
                    refusal,
                };
                if crate::pcurves::site_rows_owed(self, face, from).map_err(refused)? {
                    return Err(refused(crate::pcurves::SiteRowRefusal::KeysOnly));
                }
            }
            return Ok(Vec::new());
        };
        let band = Band::linear(tol).map_err(EulerOpError::Band)?;
        described
            .iter()
            .map(|face| {
                let Some(from) = from_of(face) else {
                    return Ok(SiteRows::Leave);
                };
                crate::pcurves::site_rows(self, face, from, curves, band).map_err(|refusal| {
                    EulerOpError::PcurveMint {
                        face: face.rows_from,
                        refusal,
                    }
                })
            })
            .collect()
    }

    /// `face` as a surgery leaves it, for [`Body::plan_site_mint`]: its
    /// chart, and its loops outer first — each loop named in `rewired`
    /// replaced by the half-edge sequence given there, `killed` gone,
    /// every other loop kept.
    pub(crate) fn site_face(
        &self,
        face: FaceKey,
        rewired: &[(LoopKey, Vec<SiteHalf>)],
        killed: Option<LoopKey>,
    ) -> SiteFace<T> {
        let view = self.proven_face(face);
        let surface = view.slot().clone();
        let loops = view
            .record()
            .loop_keys()
            .filter(|&lk| Some(lk) != killed)
            .map(|lk| match rewired.iter().find(|(k, _)| *k == lk) {
                Some((_, halves)) => SiteLoop::Rewired(halves.clone()),
                None => SiteLoop::Kept(lk),
            })
            .collect();
        SiteFace {
            rows_from: face,
            surface,
            sense: view.sense(),
            moved: false,
            loops,
        }
    }

    /// The half-edges of `r#loop` in `next` order from its member `he`,
    /// every one claiming the loop ([`Body::loop_cycle_of`]).
    ///
    /// # Panics
    ///
    /// Where the walk does not close or strays out of the loop: on a
    /// tier-1-valid body a loop's `next` cycle is the half-edges that
    /// claim it.
    #[track_caller]
    pub(crate) fn site_cycle_from(&self, he: HalfEdgeKey, r#loop: LoopKey) -> Vec<HalfEdgeKey> {
        self.loop_cycle_of(he, r#loop).unwrap_or_else(|| {
            unreachable!(
                "the cycle walk of loop {loop:?} from {he:?} does not close on the half-edges \
                 that claim it: {CYCLES_ARE_CLAIMANTS}",
                loop = r#loop
            )
        })
    }

    /// A face a door makes out of `from` as the surgery leaves it —
    /// `mef`'s new face, `mfkrh`'s promoted one: one loop, `halves`, on
    /// the chart `surface` names, whose rows `from`'s decide. `moved`
    /// is whether that loop arrives without its rows standing
    /// ([`SiteFace::moved`]): stated in `from`'s chart where the new
    /// face's is another, or missing.
    pub(crate) fn new_site_face(
        &self,
        from: FaceKey,
        surface: &FaceSurface<T>,
        side: ParentSide,
        moved: bool,
        halves: Vec<SiteHalf>,
    ) -> Result<SiteFace<T>, EulerOpError> {
        let from_data = self.proven_face(from);
        // The bit the door writes ([`Body::resolve_face_surface`]): the
        // stated one, or the one the door's topology derives.
        let sense = match *surface {
            FaceSurface::New { sense, .. }
            | FaceSurface::Slot { sense, .. }
            | FaceSurface::Shared { sense, .. }
            | FaceSurface::Pending { sense } => sense,
            FaceSurface::Inherit => match side {
                ParentSide::With => from_data.sense(),
                ParentSide::Against => !from_data.sense(),
            },
        };
        let chart = match surface {
            FaceSurface::Inherit => from_data.slot().clone(),
            FaceSurface::Shared { key, .. } => self
                .surface_slot(*key)
                .cloned()
                .ok_or_else(|| Arg("surface").miss_geometry(GeomRef::Surface(*key)))?,
            FaceSurface::New { surface, .. } => SurfaceSlot::plain(surface.clone())
                .map_err(|crate::UncertifiedApprox| EulerOpError::ApproxUncertified)?,
            FaceSurface::Slot { slot, .. } => slot.clone(),
            FaceSurface::Pending { .. } => SurfaceSlot::pending(),
        };
        Ok(SiteFace {
            rows_from: from,
            surface: chart,
            sense,
            moved,
            loops: vec![SiteLoop::Rewired(halves)],
        })
    }

    /// The half-edges of `r#loop` in `next` order from its `first`, as
    /// the surgery finds them (empty for an empty loop): the one rows
    /// walk ([`crate::pcurves::loop_rows`]), every member claiming the
    /// loop. `r#loop` is a loop the door already resolved.
    ///
    /// # Panics
    ///
    /// Where the walk does not close or strays out of the loop: on a
    /// tier-1-valid body a loop's `next` cycle is the half-edges that
    /// claim it.
    #[track_caller]
    pub(crate) fn site_cycle(&self, r#loop: LoopKey) -> Vec<HalfEdgeKey> {
        crate::pcurves::loop_rows(self, r#loop)
    }

    /// [`Body::site_cycle`] proven to be every half-edge that claims
    /// `r#loop` ([`Body::require_run_of`], [`RunExtent::Whole`]): the
    /// members a door carries or drops rows for when it moves the loop
    /// to another face or re-charts the face it is on. A walk closed
    /// short of a member would leave that member's row stated in the
    /// chart its loop left. The proof reads the whole half-edge arena,
    /// and panics as [`Body::require_run_of`] does.
    #[track_caller]
    pub(crate) fn whole_cycle(&self, r#loop: LoopKey) -> Vec<HalfEdgeKey> {
        let cycle = self.site_cycle(r#loop);
        self.require_run_of(cycle.iter().copied(), r#loop, RunExtent::Whole, &[]);
        cycle
    }

    /// Mints `mef`'s new loop and face (in that order — part of `mef`'s
    /// documented minting order) and joins the new face to the old
    /// face's shell. The loop's boundary anchor is provisional; the
    /// caller re-anchors it after the splice. `surface` and `sense`
    /// are the plan phase's ([`Body::resolve_face_surface`]).
    fn mint_loop_and_face(
        &mut self,
        surface: SurfaceKey,
        sense: geom_brep::FaceSense,
        shell: ShellKey,
        provenance: &Provenance,
    ) -> (LoopKey, FaceKey) {
        let new_loop = self.add_loop(
            Loop {
                // Provisional in both fields: the face is minted next
                // (cyclic reference), and the boundary's first half-edge
                // is spliced by the caller.
                boundary: LoopBoundary::Cycle {
                    first: HalfEdgeKey::default(),
                },
                face: FaceKey::default(),
            },
            provenance.clone(),
        );
        let new_face = self.add_face(
            Face {
                sense,
                surface,
                outer: new_loop,
                rings: vec![],
                shell,
            },
            provenance.clone(),
        );
        let Some(l) = self.get_loop_mut(new_loop) else {
            unreachable!("mint_loop_and_face: `new_loop` is minted by this function, above")
        };
        l.face = new_face;
        let Some(s) = self.get_shell_mut(shell) else {
            unreachable!(
                "mint_loop_and_face: `shell` proven live by the caller's plan phase (mef_chords / mef_lone)"
            )
        };
        s.faces.push(new_face);
        (new_loop, new_face)
    }

    /// Writes the mutual `next`/`prev` link `a → b`.
    ///
    /// **The precondition is the argument type.** Every door that hands
    /// out a [`Live`] performs the lookup, so a key nothing has
    /// resolved cannot arrive here. **Which doors those are is not
    /// restated here**: the [`live`](crate::live) module owns the list
    /// and a source-level row there enumerates it, so a fifth door reds
    /// against that row — while a copy of the names in this file would
    /// go stale against it silently, which is the direction a
    /// cross-reference fails in. What the token does and does not claim
    /// — in particular that it is a statement about the moment it was
    /// made, and that half-edge removal is therefore the last thing a
    /// mutation phase may do — is those same module docs.
    ///
    /// **A bounded walk proves its members, not their `prev` fields.**
    /// [`Body::loop_cycle_live`] hands out a token per member and
    /// nothing else. The walk steps `next`, so having walked from `he`
    /// says nothing about `prev(he)`: that key wants
    /// [`Body::require_live`] in the plan phase, like any other
    /// value read out of the arena.
    ///
    /// A failed lookup here is the D2 addendum's row 4 — a token that
    /// outlived the removal of its key. The two arms cannot name their
    /// call site the way a per-site `unreachable!` does, a shared
    /// helper knowing none of its callers, so this is `#[track_caller]`
    /// and the panic reports the caller's location instead.
    ///
    /// **A link is a joint, and the write takes its element** (C4,
    /// [`crate::joint`]): `element` is the element of the joint `a → b`,
    /// stored on `b`, or `None` where the door decides none — a side of
    /// the joint is rowless, or its element is the site mint's to derive,
    /// which writes it after the splice ([`crate::pcurves::apply_site_rows`]).
    /// A kill sums the elements it bridges ([`JointElement::then`]).
    #[track_caller]
    pub(crate) fn link_half_edges(&mut self, a: Live, b: Live, element: Option<JointElement>) {
        let Some(he) = self.get_half_edge_mut(a.key()) else {
            unreachable!("link_half_edges: `a`'s proof outlived its key")
        };
        he.next = b.key();
        let Some(he) = self.get_half_edge_mut(b.key()) else {
            unreachable!("link_half_edges: `b`'s proof outlived its key")
        };
        he.prev = a.key();
        self.write_joint(b.key(), element);
    }

    /// **The element of the joint a kill makes by bridging a killed
    /// edge** (C4, [`crate::joint`], "Kills are sums"): the elements of
    /// the joints into `path`'s half-edges, summed in order
    /// ([`JointElement::then`]). A kill's path enters a killed half and
    /// leaves into a survivor — `e(x) · e(n)` — and crosses between the
    /// killed edge's two halves where they meet, where their one image
    /// makes the exit of the one the entry of the other, so that crossing
    /// carries nothing; where the killed edge closes on itself the path
    /// also takes the closed half's own joint. `None` where any element
    /// is: a side of the bridge is rowless.
    pub(crate) fn bridged_joint(&self, path: &[HalfEdgeKey]) -> Option<JointElement> {
        let mut elements = path.iter().map(|&he| self.joint(he));
        let first = elements.next()??;
        elements.try_fold(first, |sum, next| Some(sum.then(next?)))
    }

    /// D1's ratified postcondition-assert clause: after a successful
    /// operator, the arena deltas must match the [`ArenaDelta`] the op
    /// declares — a different quantity from its Euler vector, which is
    /// prose here and a `seqgen` ledger entry there — and the body must
    /// be tier-1 valid.
    ///
    /// **The delta check is unconditional; the tier-1 sweep is the
    /// door's.** The delta is O(1) and is this operator's own declared
    /// contract, so it runs at every call. The sweep re-derives the
    /// whole body, and inside an open surgery scope
    /// ([`crate::surgery`]) it is the composing door that runs it, once,
    /// over the state the caller will see. An operator a consumer calls
    /// directly is itself a door and sweeps here.
    ///
    /// On tier-1-valid input a failure
    /// here is a kernel bug (a per-call violation of the ch. 9
    /// soundness theorem by our transcription) — and with the raw
    /// builder `pub(crate)` since PR 5, every publicly-constructible
    /// input IS tier-1-valid, so this debug-only panic is unreachable
    /// by input through the public API. It remains reachable from
    /// in-crate raw corruption that slips past an op's preconditions
    /// (e.g. consistently swapped `parent_loop`s); release builds
    /// return a garbage body instead. That residue is corruption the
    /// plan phase cannot see, so every lookup succeeds and writes the
    /// wrong topology — not a discarded lookup: under the D2 addendum
    /// the mutation phases announce an impossible lookup rather than
    /// swallowing it (module docs, operator contracts).
    #[cfg(debug_assertions)]
    pub(crate) fn assert_euler_postcondition(
        &self,
        before: ArenaCounts,
        delta: ArenaDelta,
        op: &str,
    ) {
        debug_assert_eq!(
            self.arena_counts(),
            before.plus(delta),
            "{op} postcondition: arena deltas do not match the op's declared \
             arena delta (kernel bug)",
        );
        self.assert_tier1_postcondition(op);
    }
}

/// The plan-phase reads that need no scalar decision, so serve every
/// scalar backend.
impl<T: Real> Body<T> {
    /// The first loop in arena order, other than `besides`, that is
    /// `Empty` at `v`: the scan behind a kill's proof that the loop it
    /// empties at `v` is the only one there
    /// ([`Body::require_kill_anchors`]) and that no loop it keeps holds a
    /// vertex it removes ([`Body::require_vertex_unnamed`]). It reads the
    /// whole loop arena.
    pub(crate) fn empty_at_besides(&self, v: VertexKey, besides: &[LoopKey]) -> Option<LoopKey> {
        self.loops
            .iter()
            .find(|&(l, data)| {
                data.boundary == LoopBoundary::Empty { vertex: v } && !besides.contains(&l)
            })
            .map(|(l, _)| l)
    }

    /// Resolves a half-edge, copying out its fields, its miss answered
    /// as `from` says ([`KeySource`]).
    ///
    /// An operator that also splices through the key wants
    /// [`Body::resolve_half_edge_live`], which is this lookup keeping
    /// the proof it earns rather than re-earning it.
    #[track_caller]
    pub(crate) fn resolve_half_edge<S: KeySource>(
        &self,
        he: HalfEdgeKey,
        from: S,
    ) -> S::Answer<HalfEdge> {
        S::map(self.resolve_half_edge_live(he, from), |(_, data)| data)
    }

    /// `he`'s mate, read from `he`'s own edge and proven its pair: `he`
    /// resolves (its miss answered as `from` says), its edge resolves,
    /// the edge claims `he`, the mate the claim gives resolves, and the
    /// two are the edge's halves ([`require_halves`]), in that order. The
    /// one hop from a half-edge to its mate a plan may read without
    /// proving more; [`Body::mate`] answers `None` for every one of these
    /// faults alike and proves no pair.
    ///
    /// # Panics
    ///
    /// Where any hop past `he` fails: on a tier-1-valid body the edge ↔
    /// half-edge bijection holds.
    #[track_caller]
    pub(crate) fn proven_mate<S: KeySource>(
        &self,
        he: HalfEdgeKey,
        from: S,
    ) -> S::Answer<ProvenMate<'_>> {
        S::map(self.resolve_half_edge(he, from), |he_data| {
            self.mate_of(he, he_data)
        })
    }

    /// [`Body::proven_mate`] past its first lookup: `he` resolved to
    /// `he_data`, and every hop from there is a link.
    #[track_caller]
    fn mate_of(&self, he: HalfEdgeKey, he_data: HalfEdge) -> ProvenMate<'_> {
        let edge = he_data.edge;
        let edge_data = linked(
            &self.edges,
            edge,
            EntityId::Edge,
            EntityId::HalfEdge(he),
            "edge",
        );
        let Some(claim) = edge_data.claim(he) else {
            unreachable!(
                "{he:?}'s edge {edge:?} does not claim it in either slot: on a tier-1-valid \
                 body an edge claims the two half-edges that name it"
            )
        };
        let mate = claim.mate;
        let mate_data = linked(
            &self.half_edges,
            mate,
            EntityId::HalfEdge,
            EntityId::Edge(edge),
            claim.mate_field(),
        )
        .clone();
        require_halves(edge, edge_data, he, (mate, mate_data.edge));
        ProvenMate {
            he_data,
            edge,
            edge_data,
            mate,
            mate_data,
        }
    }
}

/// A run of half-edges a kill re-parents
/// ([`Body::require_kill_anchors`]): the members its cycle walk took
/// from the loop `from`, which join `into`.
#[derive(Clone, Copy)]
pub(crate) struct KillRun<'a> {
    /// The run, as the walk returned it.
    pub(crate) members: &'a [Live],
    /// The loop the walk was of.
    pub(crate) from: LoopKey,
    /// How much of `from` the run is.
    pub(crate) extent: RunExtent,
    /// The loop the run joins.
    pub(crate) into: KillInto,
}

/// The records a kill's removal proofs
/// ([`Body::require_loop_unlisted`], [`Body::require_face_unnamed`],
/// [`Body::require_shell_unnamed`], [`Body::require_solid_unnamed`],
/// [`Body::require_killed_halves_unnamed`]) pass over, since the kill leaves
/// none of them naming the record it removes: those it removes beside
/// it, those it keeps and rewrites the proof's field of, and the
/// `next` links it writes. Each proof reads one field per arena, so a
/// clearing is built for the fields that proof reads.
#[derive(Clone, Copy, Default)]
pub(crate) struct Clearing<'a> {
    /// The records the kill removes.
    pub(crate) removed: Records<'a>,
    /// The records the kill keeps and rewrites the field of: `kef`'s
    /// shell and `kfmrh`'s same-shell form's, which drop the dying
    /// face, `mekr`'s face, which drops
    /// the ring, `kfmrh`'s demoted ring, which re-homes onto `f1`, and
    /// in its fusion form the faces that move to `f1`'s shell and the
    /// solid that drops the dying shell, and a kill's re-anchored loops
    /// and endpoints.
    pub(crate) edited: Records<'a>,
    /// The links the kill writes, in write order: each `(a, b)` sets
    /// `a.next = b` and `b.prev = a` ([`Body::link_half_edges`]).
    pub(crate) links: &'a [(Live, Live)],
}

/// One list per arena: a [`Clearing`]'s half.
#[derive(Clone, Copy, Default)]
pub(crate) struct Records<'a> {
    pub(crate) loops: &'a [LoopKey],
    pub(crate) faces: &'a [FaceKey],
    pub(crate) shells: &'a [ShellKey],
    pub(crate) solids: &'a [SolidKey],
    pub(crate) vertices: &'a [VertexKey],
    pub(crate) edges: &'a [EdgeKey],
}

impl Clearing<'_> {
    fn clears_loop(&self, l: LoopKey) -> bool {
        self.removed.loops.contains(&l) || self.edited.loops.contains(&l)
    }

    fn clears_vertex(&self, v: VertexKey) -> bool {
        self.removed.vertices.contains(&v) || self.edited.vertices.contains(&v)
    }

    fn clears_edge(&self, e: EdgeKey) -> bool {
        self.removed.edges.contains(&e) || self.edited.edges.contains(&e)
    }

    /// `he`'s `next` and `prev` once the kill has written its links.
    fn links_of(&self, he: HalfEdgeKey, data: &HalfEdge) -> [HalfEdgeKey; 2] {
        let next = self.links.iter().rev().find(|(a, _)| a.key() == he);
        let prev = self.links.iter().rev().find(|(_, b)| b.key() == he);
        [
            next.map_or(data.next, |(_, b)| b.key()),
            prev.map_or(data.prev, |(a, _)| a.key()),
        ]
    }

    fn clears_face(&self, f: FaceKey) -> bool {
        self.removed.faces.contains(&f) || self.edited.faces.contains(&f)
    }

    fn clears_shell(&self, s: ShellKey) -> bool {
        self.removed.shells.contains(&s) || self.edited.shells.contains(&s)
    }

    fn clears_solid(&self, s: SolidKey) -> bool {
        self.removed.solids.contains(&s) || self.edited.solids.contains(&s)
    }
}

/// How much of the loop it was walked from a moved run is
/// ([`Body::require_run_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RunExtent {
    /// Part of the loop, which keeps the rest.
    Part,
    /// All of the loop but the halves the plan kills: the loop dies, or
    /// moves to another face whole ([`Body::whole_cycle`]).
    Whole,
}

/// The loop a [`KillRun`] joins.
#[derive(Clone, Copy)]
pub(crate) enum KillInto {
    /// A loop the kill keeps.
    Kept(LoopKey),
    /// The loop the kill mints, at this boundary, which
    /// [`Body::require_kill_anchors`] proves as it proves a kept loop's.
    Minted(LoopBoundary),
}

/// A vertex anchor a kill writes ([`Body::require_kill_anchors`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KillAnchor {
    /// A half-edge read one `next` step from a killed half.
    Step(HalfEdgeKey),
    /// The first member of a fan the kill merges onto the vertex, which
    /// the kill's own orbit walk proves.
    Merged(HalfEdgeKey),
    /// No half-edge: the kill leaves the vertex lone, held by an `Empty`
    /// loop it writes.
    Lone,
}

impl KillAnchor {
    /// The anchor a kill reads one `next` step away, `Lone` where that
    /// step lands on a killed half.
    pub(crate) fn step(anchor: Option<HalfEdgeKey>) -> Self {
        anchor.map_or(Self::Lone, Self::Step)
    }

    /// The `emanating` the write stores.
    pub(crate) fn key(self) -> Option<HalfEdgeKey> {
        match self {
            Self::Step(he) | Self::Merged(he) => Some(he),
            Self::Lone => None,
        }
    }
}

/// The loop both half-edges claim, `None` where they claim two: the one
/// comparison behind [`EulerOpError::NotSameLoop`] (a caller's pair that
/// [`MefSite::Chords`] or [`Body::kemr`](crate::construction::Construct::kemr) needs in one loop) and
/// [`Body::kev`](crate::construction::Construct::kev)'s adjacent-arm proof (a torn `next` that reads two
/// loops' halves as adjacent panics).
pub(crate) fn shared_loop(a: &HalfEdge, b: &HalfEdge) -> Option<LoopKey> {
    (a.parent_loop == b.parent_loop).then_some(a.parent_loop)
}

/// What [`Body::chords_site`] proves of a [`MefSite::Chords`]: its two
/// half-edges, live, and the one loop they share.
pub(crate) struct ChordsSite {
    he1_live: Live,
    he1_data: HalfEdge,
    he2_live: Live,
    he2_data: HalfEdge,
    r#loop: LoopKey,
}

/// A half-edge, its edge and its mate, as [`Body::proven_mate`] proves
/// them.
pub(crate) struct ProvenMate<'a> {
    /// The half-edge the hop starts from.
    pub(crate) he_data: HalfEdge,
    /// Its edge.
    pub(crate) edge: EdgeKey,
    /// The edge's record, which claims both halves.
    pub(crate) edge_data: &'a Edge,
    /// The other half the edge claims.
    pub(crate) mate: HalfEdgeKey,
    /// The mate's record, which names `edge`.
    pub(crate) mate_data: HalfEdge,
}

/// Whether `he1` and `he2` are the two halves of `edge`, the edge `he1`
/// names: they are distinct, `edge` claims `he1` with `he2` as its mate
/// ([`Edge::claim`]), and `he2` names `edge` (`he2_edge`). Reads the
/// edge's slots and one field, O(1).
pub(crate) fn are_halves(
    edge: EdgeKey,
    edge_data: &Edge,
    he1: HalfEdgeKey,
    (he2, he2_edge): (HalfEdgeKey, EdgeKey),
) -> bool {
    he1 != he2 && he2_edge == edge && edge_data.claim(he1).map(|c| c.mate) == Some(he2)
}

/// Proves [`are_halves`] for a pair a kill read out of the body, before
/// any other check that reads the mate: a torn bijection can claim one
/// half in both slots, or hand the kill a mate whose own edge is
/// another, which the kill would leave naming a dead edge.
/// [`Body::require_edge_unnamed`] proves the rest of the arena.
///
/// # Panics
///
/// Where they are not: on a tier-1-valid body the edge ↔ half-edge
/// bijection holds, so the mate an edge's slot gives is the other half.
#[track_caller]
pub(crate) fn require_halves(
    edge: EdgeKey,
    edge_data: &Edge,
    he1: HalfEdgeKey,
    (he2, he2_edge): (HalfEdgeKey, EdgeKey),
) {
    assert!(
        are_halves(edge, edge_data, he1, (he2, he2_edge)),
        "{he1:?} and {he2:?}, read as edge {edge:?}'s halves, are not ({he2:?} names \
         {he2_edge:?}): on a tier-1-valid body the edge <-> half-edge bijection holds"
    );
}

/// The panic for a kill that would remove `to` while `from`, a record it
/// keeps, still names it: a record the kill reads `to` through owns it,
/// and on a tier-1-valid body ownership is exclusive, so no record
/// outside it names `to`.
#[track_caller]
pub(crate) fn kill_leaves_dangling(from: EntityId, to: EntityId) -> ! {
    unreachable!(
        "a kill removes {to}, which {from}, a record it keeps, still names: on a tier-1-valid \
         body ownership is exclusive, so nothing outside the records the kill reads {to} \
         through names it"
    )
}

/// A loop's half-edges after a splice that inserts new halves, in walk
/// order from the loop's `first` — which the splice keeps. `cycle` is
/// the loop from its `first` before the splice; each `(x, halves)` puts
/// `halves` immediately before `x`. Splicing before `first` itself lands
/// the halves between `prev(first)` and `first`, which a walk from
/// `first` reaches last.
pub(crate) fn spliced_before(
    cycle: &[HalfEdgeKey],
    inserts: &[(HalfEdgeKey, &[SiteHalf])],
) -> Vec<SiteHalf> {
    let before = |he: HalfEdgeKey| {
        inserts
            .iter()
            .filter(move |(x, _)| *x == he)
            .flat_map(|(_, halves)| halves.iter().copied())
    };
    let mut out: Vec<SiteHalf> = Vec::with_capacity(cycle.len() + 2);
    for (i, &he) in cycle.iter().enumerate() {
        if i > 0 {
            out.extend(before(he));
        }
        out.push(SiteHalf::Existing(he));
    }
    if let Some(&first) = cycle.first() {
        out.extend(before(first));
    }
    out
}

// Deviation from the PR 2 spec's optional clause, recorded in-tree:
// random-op-sequence property tests are deliberately deferred to PR 4,
// whose make/kill roundtrip properties own the sequence generator.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Point3;
    use geom_core::Tol;

    use super::*;
    use crate::fixtures::{NgonPillow, assert_err_deep_unchanged, deep_snapshot, pillow, prov};
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};
    use crate::validate::validate;

    fn p(x: f64) -> Point3<f64> {
        Point3::new(x, 0.0, 0.0)
    }

    // ------------------------------------------------------------------
    // mvfs
    // ------------------------------------------------------------------

    #[test]
    fn mvfs_creates_the_skeletal_body() {
        let mut body = Body::<f64>::new();
        let c = body
            .mvfs(Point3::new(1.0, 2.0, 3.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        assert_eq!(validate(&body), Ok(()));

        let vertex = body.get_vertex(c.vertex).unwrap();
        assert_eq!(vertex.emanating, None);
        assert_eq!(vertex.point, c.point);
        let point = body.get_point(c.point).unwrap();
        assert_eq!((point.x, point.y, point.z), (1.0, 2.0, 3.0));
        let l = body.get_loop(c.r#loop).unwrap();
        assert_eq!(l.boundary, LoopBoundary::Empty { vertex: c.vertex });
        assert_eq!(l.face, c.face);
        let face = body.get_face(c.face).unwrap();
        assert_eq!(face.outer, c.r#loop);
        assert!(face.rings.is_empty());
        assert_eq!(face.shell, c.shell);
        assert_eq!(face.surface, c.surface);
        let shell = body.get_shell(c.shell).unwrap();
        assert_eq!(shell.faces, vec![c.face]);
        assert_eq!(shell.solid, c.solid);
        assert_eq!(body.get_solid(c.solid).unwrap().shells, vec![c.shell]);

        for id in [
            EntityId::Solid(c.solid),
            EntityId::Shell(c.shell),
            EntityId::Face(c.face),
            EntityId::Loop(c.r#loop),
            EntityId::Vertex(c.vertex),
        ] {
            assert_eq!(body.provenance(id), Some(&Provenance::Mvfs), "for {id}");
        }
    }

    // ------------------------------------------------------------------
    // mev: Lone (segment), Fan strut, Fan split (direction pin)
    // ------------------------------------------------------------------

    #[test]
    fn lone_mev_grows_a_segment() {
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        let site = MevSite::Lone {
            r#loop: seed.r#loop,
        };
        let seg = body.mev_line(site, p(1.0), Tol::witness()).unwrap();
        assert_eq!(validate(&body), Ok(()));

        // he_plus runs OLD vertex → NEW vertex (the documented deviation
        // from Mäntylä's new → old).
        assert_eq!(body.get_half_edge(seg.he_plus).unwrap().start, seed.vertex);
        assert_eq!(body.half_edge_end(seg.he_plus), Some(seg.vertex));
        assert_eq!(body.get_half_edge(seg.he_minus).unwrap().start, seg.vertex);
        assert_eq!(body.half_edge_end(seg.he_minus), Some(seed.vertex));
        // The empty loop became the two-half-edge cycle, anchored at
        // he_plus.
        assert_eq!(
            body.get_loop(seed.r#loop).unwrap().boundary,
            LoopBoundary::Cycle { first: seg.he_plus }
        );
        assert_eq!(
            body.loop_cycle(seg.he_plus),
            Some(vec![seg.he_plus, seg.he_minus])
        );
        // Emanating rule: old vertex → he_plus, new vertex → he_minus.
        assert_eq!(
            body.get_vertex(seed.vertex).unwrap().emanating,
            Some(seg.he_plus)
        );
        assert_eq!(
            body.get_vertex(seg.vertex).unwrap().emanating,
            Some(seg.he_minus)
        );
        // The created-keys struct names the real edge slots.
        let edge = body.get_edge(seg.edge).unwrap();
        assert_eq!(edge.he_plus, seg.he_plus);
        assert_eq!(edge.he_minus, seg.he_minus);
        assert_eq!(edge.curve, seg.curve);
        assert_eq!(body.mate(seg.he_plus), Some(seg.he_minus));

        // Typed provenance with the exact site.
        for id in [
            EntityId::Vertex(seg.vertex),
            EntityId::Edge(seg.edge),
            EntityId::HalfEdge(seg.he_plus),
            EntityId::HalfEdge(seg.he_minus),
        ] {
            assert_eq!(
                body.provenance(id),
                Some(&Provenance::Mev { site }),
                "for {id}"
            );
        }
    }

    #[test]
    fn strut_mev_splices_plus_then_minus_before_he1() {
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p(1.0),
                Tol::witness(),
            )
            .unwrap();
        // he1 == he2 at the old vertex: empty run, dangling strut.
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: seg.he_plus,
                    he2: seg.he_plus,
                },
                p(2.0),
                Tol::witness(),
            )
            .unwrap();
        assert_eq!(validate(&body), Ok(()));

        // Documented splice: … → he_plus → he_minus → he1 → …, i.e. the
        // loop walks v → w → v → (old segment).
        assert_eq!(
            body.loop_cycle(seg.he_plus),
            Some(vec![
                seg.he_plus,
                seg.he_minus,
                strut.he_plus,
                strut.he_minus
            ])
        );
        // The new vertex dangles: valence 1.
        assert_eq!(
            body.vertex_orbit(strut.he_minus),
            Some(vec![strut.he_minus])
        );
        // The old vertex's orbit gained the strut's plus half.
        assert_eq!(
            body.vertex_orbit(strut.he_plus),
            Some(vec![strut.he_plus, seg.he_plus])
        );
        assert_eq!(body.half_edge_end(strut.he_plus), Some(strut.vertex));
        assert_eq!(body.half_edge_end(strut.he_minus), Some(seed.vertex));
    }

    /// Builds `mvfs + segment + three struts`: a central vertex `v` of
    /// valence 4 whose clockwise orbit is `[pa, pb, pc, pd]` (each `p*`
    /// the plus half of one spoke, minted in that order).
    fn four_spoke_star() -> (Body<f64>, MvfsCreated, [MevCreated; 4]) {
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        let a = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p(1.0),
                Tol::witness(),
            )
            .unwrap();
        let strut_at = |body: &mut Body<f64>, x: f64| {
            body.mev_line(
                MevSite::Fan {
                    he1: a.he_plus,
                    he2: a.he_plus,
                },
                p(x),
                Tol::witness(),
            )
            .unwrap()
        };
        let b = strut_at(&mut body, 2.0);
        let c = strut_at(&mut body, 3.0);
        let d = strut_at(&mut body, 4.0);
        // The construction's clockwise orbit at v (hand-derived from the
        // strut splice, pinned here so the split test below stands on
        // verified ground): pa, pb, pc, pd.
        assert_eq!(
            body.vertex_orbit(a.he_plus),
            Some(vec![a.he_plus, b.he_plus, c.he_plus, d.he_plus])
        );
        (body, seed, [a, b, c, d])
    }

    /// The carrier of `edge`, printed — the byte-for-byte comparison
    /// this module makes about a certificate that must not move.
    fn carrier_bits(body: &Body<f64>, edge: EdgeKey) -> String {
        let curve = body.get_edge(edge).unwrap().curve;
        format!("{:?}", body.get_curve_geom(curve).unwrap())
    }

    #[test]
    fn a_fan_mev_that_would_move_a_run_off_its_carriers_refuses_untouched() {
        // The red-first row. On the merge base this returned `Ok` and
        // left every moved spoke describing a locus that no longer ran
        // to it — the state `split_edge` and `set_edge_curve` then
        // refused on, and the one `seqgen`'s split filter routes
        // around. The refusal names the first re-based edge in run
        // order, and the body is untouched to the byte.
        let (mut body, _seed, [_a, b, _c, d]) = four_spoke_star();
        let before = deep_snapshot(&body);
        let err = body
            .mev_line(
                MevSite::Fan {
                    he1: b.he_plus,
                    he2: d.he_plus,
                },
                p(5.0),
                Tol::witness(),
            )
            .unwrap_err();
        assert!(
            matches!(
                err,
                EulerOpError::RebasedCarrier {
                    edge,
                    error: geom_brep::CertifyError::ResidualExceeded {
                        check: geom_brep::CertCheck::EndpointStart,
                        sample: 0,
                        ..
                    },
                } if edge == b.edge
            ),
            "{err:?}"
        );
        assert_eq!(deep_snapshot(&body), before);
    }

    #[test]
    fn a_coincident_fan_split_carries_every_certificate_byte_for_byte() {
        // The control. `mev_null`'s new vertex sits on the old
        // vertex's point, so no re-based edge's endpoint moves: the
        // gate has nothing to refuse and nothing is re-minted — each
        // moved spoke carries the certificate it already had.
        let (mut body, _seed, [_a, b, c, d]) = four_spoke_star();
        let before = [carrier_bits(&body, b.edge), carrier_bits(&body, c.edge)];
        body.mev_null(
            MevSite::Fan {
                he1: b.he_plus,
                he2: d.he_plus,
            },
            crate::construction::NewVertexSide::Above,
        )
        .unwrap();
        let after = [carrier_bits(&body, b.edge), carrier_bits(&body, c.edge)];
        assert_eq!(
            before, after,
            "the moved run's certificates are the ones it had"
        );
    }

    // ------------------------------------------------------------------
    // The re-basing gate, per carrier kind and per arm
    //
    // `certify_rebased_run`'s `Ok` arm over a NON-EMPTY run is what the
    // operator's whole claim rests on, and until these rows it was
    // pinned by nothing: the only control was a `mev_null` surgery,
    // which never calls the gate at all. Each row below drives the gate
    // over a one-member run at the member's OWN start point (which must
    // carry, with the re-certification actually executed) and at a
    // moved point (which must refuse, naming the edge and the endpoint
    // check).
    // ------------------------------------------------------------------

    /// A digon pillow whose second face carries a plane: the smallest
    /// body that can hold a `Chart` or an `Intersection` description.
    fn described_pillow(tol: Tol) -> (Body<f64>, MevCreated, crate::construction::MefCreated) {
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(1.0, 0.0, 0.0),
                tol,
            )
            .unwrap();
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
        };
        let split = body
            .mef(
                MefSite::Chords {
                    he1: seg.he_plus,
                    he2: seg.he_minus,
                },
                geom_brep::EdgeCurveSpec::line_between(
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                ),
                FaceSurface::New {
                    surface: plane,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .unwrap();
        (body, seg, split)
    }

    /// Both gate arms over the one-member run `[he]`: its own start
    /// point carries, a point one unit off refuses on the start
    /// endpoint.
    fn assert_both_gate_arms(body: &Body<f64>, he: HalfEdgeKey, kind: &str) {
        let tol = Tol::witness();
        let v = body.get_half_edge(he).unwrap().start;
        let here = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        assert_eq!(
            body.certify_rebased_run(&[he], here, tol),
            Ok(()),
            "{kind}: a run that does not move must carry"
        );
        let moved = Point3::new(here.x, here.y, here.z + 1.0);
        let err = body.certify_rebased_run(&[he], moved, tol).unwrap_err();
        assert!(
            matches!(
                err,
                EulerOpError::RebasedCarrier {
                    error: geom_brep::CertifyError::ResidualExceeded {
                        check: geom_brep::CertCheck::EndpointStart,
                        ..
                    },
                    ..
                }
            ),
            "{kind}: a moved run must refuse, got {err:?}"
        );
    }

    #[test]
    fn the_gate_carries_and_refuses_a_line_under_a_scaffold_description() {
        let (body, seg, _split) = described_pillow(Tol::witness());
        assert_both_gate_arms(&body, seg.he_plus, "line + scaffold");
    }

    #[test]
    fn the_gate_carries_and_refuses_a_line_under_an_intersection_description() {
        let tol = Tol::witness();
        let (mut body, _seg, split) = described_pillow(tol);
        let s_plus = body.get_face(split.face).unwrap().surface;
        let seed_face = body.face_of_half_edge(split.he_plus).unwrap();
        let s_seed = body.get_face(seed_face).unwrap().surface;
        body.surfaces[s_seed] = crate::SurfaceSlot::plain(geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
        })
        .unwrap();
        *body.surface_mut(s_plus).unwrap() = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::unit_y(),
                geom_core::Vec3::unit_x(),
            ),
        };
        let mut spec = geom_brep::EdgeCurveSpec::line_between(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
        );
        spec.description = geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(s_seed, s_plus),
            selector: geom_brep::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
        };
        body.set_edge_curve(split.edge, spec, tol).unwrap();
        let hp = body.get_edge(split.edge).unwrap().he_plus;
        assert_both_gate_arms(&body, hp, "line + intersection");
    }

    #[test]
    fn the_gate_carries_and_refuses_a_line_under_a_chart_description() {
        let tol = Tol::witness();
        let (mut body, _seg, split) = described_pillow(tol);
        let s_plus = body.get_face(split.face).unwrap().surface;
        let mut spec = geom_brep::EdgeCurveSpec::line_between(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
        );
        spec.description = geom_brep::EdgeDescriptionSpec::chart(s_plus);
        body.set_edge_curve(split.edge, spec, tol).unwrap();
        let hp = body.get_edge(split.edge).unwrap().he_plus;
        assert_both_gate_arms(&body, hp, "line + chart");
    }

    #[test]
    fn the_gate_carries_and_refuses_a_circle_under_a_scaffold_description() {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let circ = body
            .mef(
                MefSite::Lone {
                    r#loop: seed.r#loop,
                },
                crate::test_support_fixtures::unit_circle_from(Point3::new(0.0, 0.0, 0.0)),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        assert_both_gate_arms(&body, circ.he_plus, "circle + scaffold");
    }

    /// A segment `v0 → v1` with a null strut minted at `v1` by
    /// `mev_null`: `v1`'s fan is `[nul.he_plus, seg.he_minus]`, so
    /// `Fan { nul.he_plus, seg.he_minus }` is a run site whose run is
    /// exactly one half of the null edge.
    fn null_strut_on_a_segment() -> (Body<f64>, MevCreated, MevCreated) {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(1.0, 0.0, 0.0),
                tol,
            )
            .unwrap();
        let nul = body
            .mev_null(
                MevSite::Fan {
                    he1: seg.he_minus,
                    he2: seg.he_minus,
                },
                crate::construction::NewVertexSide::Above,
            )
            .unwrap();
        (body, seg, nul)
    }

    /// The bits of the points at `edge`'s two ends, `he_plus` start
    /// first — equal exactly when the edge is still one point. Points
    /// compare by `to_bits` here and whole curve entries by `Debug`
    /// text in [`carrier_bits`]: a point has three scalars to read
    /// bits from, a curve entry has no bits accessor, and `f64`'s
    /// `Debug` is round-trip exact, so both are bit-faithful short of a
    /// NaN payload.
    fn end_point_bits(body: &Body<f64>, edge: EdgeKey) -> [[u64; 3]; 2] {
        let e = body.get_edge(edge).unwrap();
        let bits = |he: HalfEdgeKey| {
            let v = body.get_half_edge(he).unwrap().start;
            let q = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            [q.x.to_bits(), q.y.to_bits(), q.z.to_bits()]
        };
        [bits(e.he_plus), bits(e.he_minus)]
    }

    #[test]
    fn the_gate_refuses_a_run_that_moves_one_end_of_a_null_edge_wherever_it_moves() {
        // The run holds one half of the null edge, so the move splits
        // its two ends between the new vertex and the old one. The gate
        // refuses without comparing points (why: `certify_rebased_run`'s
        // docs), at a far point and at the null edge's own point alike.
        let tol = Tol::witness();
        let (body, _seg, nul) = null_strut_on_a_segment();
        for p_new in [Point3::new(99.0, 99.0, 99.0), Point3::new(1.0, 0.0, 0.0)] {
            assert_eq!(
                body.certify_rebased_run(&[nul.he_plus], p_new, tol),
                Err(EulerOpError::RebasedNoCarrier { edge: nul.edge }),
                "one half of a null edge in the run at {p_new:?}"
            );
        }
    }

    #[test]
    fn a_fan_mev_refuses_to_move_one_end_of_a_null_edge_and_leaves_the_body_untouched() {
        // The public door, where the hole was: a certified `mev` at a
        // run site holding one half of a null edge. At a far point
        // (a chord spec) and at the old vertex's own point (the closed
        // spec, the only one that certifies a zero-span edge) alike,
        // the refusal is typed and the body is untouched, the null edge
        // still one point.
        let tol = Tol::witness();
        let (mut body, seg, nul) = null_strut_on_a_segment();
        let here = Point3::new(1.0, 0.0, 0.0);
        let far = Point3::new(99.0, 99.0, 99.0);
        let ends = end_point_bits(&body, nul.edge);
        assert_eq!(ends[0], ends[1], "mev_null minted one point");
        let before = deep_snapshot(&body);
        for (point, spec) in [
            (far, geom_brep::EdgeCurveSpec::line_between(here, far)),
            (here, crate::test_support_fixtures::unit_circle_from(here)),
        ] {
            let site = MevSite::Fan {
                he1: nul.he_plus,
                he2: seg.he_minus,
            };
            assert_eq!(
                body.mev(site, point, spec, tol).map(|_| ()),
                Err(EulerOpError::RebasedNoCarrier { edge: nul.edge }),
                "mev to {point:?}"
            );
            assert_eq!(deep_snapshot(&body), before, "mev to {point:?}");
        }
    }

    /// A null edge made a self-loop at one vertex `v` at `(1, 2, 3)`,
    /// with a real strut at `v` beside it: `mev_null` at a lone vertex,
    /// a closed circle edge between its two coincident ends, a kill of
    /// that circle edge merging the new vertex's fan (the null edge's
    /// other half) onto `v`, then the strut. Tier-1 green. Returns the
    /// body, the null edge and the strut's half at `v`.
    ///
    /// **No door builds this.** The kill moves ONE end of the null
    /// edge, which both kill doors refuse (`RebasedNoCarrier`, the
    /// re-basing gate's null arm) — and a null edge only ever joins its
    /// minting vertex to a fresh one, so there is no other way to close
    /// one onto a single vertex. The fixture takes the kill's ungated
    /// execution, `Body::kev_ungated`, because the rows it serves pin
    /// the both-halves arm, which only this state exercises.
    fn null_self_loop_beside_a_strut() -> (Body<f64>, EdgeKey, HalfEdgeKey) {
        let tol = Tol::witness();
        let here = Point3::new(1.0, 2.0, 3.0);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(here, geom_brep::FaceSense::ALONG).unwrap();
        let nul = body
            .mev_null(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                crate::construction::NewVertexSide::Above,
            )
            .unwrap();
        let circle = body
            .mef(
                MefSite::Chords {
                    he1: nul.he_minus,
                    he2: nul.he_plus,
                },
                crate::test_support_fixtures::unit_circle_from(here),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        // `kev(he)` kills `end(he)`: take the half that starts at the
        // seed vertex, so the vertex `mev_null` minted dies.
        let kill = if body.get_half_edge(circle.he_plus).unwrap().start == seed.vertex {
            circle.he_plus
        } else {
            circle.he_minus
        };
        body.kev_ungated(kill).unwrap();
        let hp = body.get_edge(nul.edge).unwrap().he_plus;
        let (s, t) = body.edge_vertices(nul.edge).unwrap();
        assert_eq!(s, t, "the null edge is a self-loop");
        let strut = body
            .mev_line(
                MevSite::Fan { he1: hp, he2: hp },
                Point3::new(5.0, 2.0, 3.0),
                tol,
            )
            .unwrap();
        assert_eq!(validate(&body), Ok(()));
        (body, nul.edge, strut.he_plus)
    }

    #[test]
    fn a_fan_mev_moving_both_halves_of_a_null_edge_keeps_it_one_vertex() {
        // Both halves in the run: both ends move onto the one new
        // vertex, so the null edge stays one vertex and one point by
        // structure, with nothing compared. The gate carries it at the
        // old point and at a far one, and the certified door runs.
        let tol = Tol::witness();
        let (mut body, nul_edge, strut) = null_self_loop_beside_a_strut();
        let here = Point3::new(1.0, 2.0, 3.0);
        let far = Point3::new(40.0, 2.0, 3.0);
        let e = body.get_edge(nul_edge).unwrap();
        let (hp, hm) = (e.he_plus, e.he_minus);
        // From the strut the orbit is [strut, x, y]; the run
        // `[x .. strut)` is exactly the null edge's two halves.
        let orbit = body.vertex_orbit(strut).unwrap();
        assert_eq!(orbit.len(), 3);
        let run = [orbit[1], orbit[2]];
        assert!(run.contains(&hp) && run.contains(&hm), "{orbit:?}");
        for p_new in [here, far] {
            assert_eq!(
                body.certify_rebased_run(&run, p_new, tol),
                Ok(()),
                "both halves in the run at {p_new:?}"
            );
        }
        let created = body
            .mev(
                MevSite::Fan {
                    he1: orbit[1],
                    he2: strut,
                },
                far,
                geom_brep::EdgeCurveSpec::line_between(here, far),
                tol,
            )
            .unwrap();
        for he in [hp, hm] {
            assert_eq!(body.get_half_edge(he).unwrap().start, created.vertex);
        }
        let ends = end_point_bits(&body, nul_edge);
        assert_eq!(ends[0], ends[1], "the null edge is still one point");
        assert_eq!(validate(&body), Ok(()));
    }

    #[test]
    fn a_fan_mev_refuses_in_run_order_between_a_null_edge_and_a_moved_carrier() {
        // `mev`'s precondition list is per edge of the moved run IN RUN
        // ORDER: a run whose first member is one half of a null edge
        // refuses `RebasedNoCarrier`, and a run whose first member is a
        // chord the move breaks refuses `RebasedCarrier`, though each
        // run holds both. `v1` carries the segment's far end, the null
        // strut and a second chord strut.
        let tol = Tol::witness();
        let (mut body, _seg, nul) = null_strut_on_a_segment();
        body.mev_line(
            MevSite::Fan {
                he1: nul.he_plus,
                he2: nul.he_plus,
            },
            Point3::new(1.0, 5.0, 0.0),
            tol,
        )
        .unwrap();
        let o = body.vertex_orbit(nul.he_plus).unwrap();
        assert_eq!(o.len(), 3);
        let chord_after_null = body.get_half_edge(o[2]).unwrap().edge;
        let far = Point3::new(7.0, 7.0, 7.0);
        let spec = geom_brep::EdgeCurveSpec::line_between(Point3::new(1.0, 0.0, 0.0), far);
        let before = deep_snapshot(&body);
        // Run [o0, o1]: the null half first.
        assert_eq!(
            body.mev(
                MevSite::Fan {
                    he1: o[0],
                    he2: o[2],
                },
                far,
                spec.clone(),
                tol,
            )
            .map(|_| ()),
            Err(EulerOpError::RebasedNoCarrier { edge: nul.edge })
        );
        assert_eq!(deep_snapshot(&body), before);
        // Run [o2, o0]: a chord first, the null half second.
        let err = body
            .mev(
                MevSite::Fan {
                    he1: o[2],
                    he2: o[1],
                },
                far,
                spec,
                tol,
            )
            .map(|_| ())
            .unwrap_err();
        assert!(
            matches!(err, EulerOpError::RebasedCarrier { edge, .. } if edge == chord_after_null),
            "{err:?}"
        );
        assert_eq!(deep_snapshot(&body), before);
    }

    #[test]
    fn the_gate_panics_on_a_moved_edge_whose_curve_key_dangles_with_the_body_untouched() {
        // A tier-1-corrupt body: the first moved spoke's curve entry is
        // gone. The gate names the edge and the dangling key rather than
        // skipping the edge, before anything is written.
        let (mut body, _seed, [_a, b, _c, d]) = four_spoke_star();
        body.curves.remove(b.curve).unwrap();
        assert!(validate(&body).is_err(), "the plant is tier-1-corrupt");
        let premise = format!(
            "{}'s curve names {}, which does not resolve",
            EntityId::Edge(b.edge),
            GeomRef::Curve(b.curve)
        );
        assert_torn_op_panics(
            "the re-basing gate",
            &mut body,
            &[&premise, ROW_FOUR],
            |body| {
                body.mev_line(
                    MevSite::Fan {
                        he1: b.he_plus,
                        he2: d.he_plus,
                    },
                    p(5.0),
                    Tol::witness(),
                )
            },
        );
    }

    #[test]
    fn mev_null_splits_a_fan_across_null_scaffolding_and_keeps_it_one_point() {
        // The door a no-move fan split takes: `mev_null` re-bases the
        // same run the certified door refuses, and the null edge's two
        // ends stay one point, because the new vertex sits on the old
        // one's point.
        let (mut body, seg, nul) = null_strut_on_a_segment();
        let before = end_point_bits(&body, nul.edge);
        let old_point = body
            .get_vertex(body.get_half_edge(seg.he_minus).unwrap().start)
            .unwrap()
            .point;
        let created = body
            .mev_null(
                MevSite::Fan {
                    he1: nul.he_plus,
                    he2: seg.he_minus,
                },
                crate::construction::NewVertexSide::Above,
            )
            .unwrap();
        assert_eq!(
            body.get_half_edge(nul.he_plus).unwrap().start,
            created.vertex,
            "the run moved onto the new vertex"
        );
        assert_eq!(created.point, old_point, "the new vertex shares the point");
        assert_eq!(end_point_bits(&body, nul.edge), before);
        assert_eq!(validate(&body), Ok(()));
    }

    #[test]
    fn kevs_fan_merge_refuses_to_move_one_end_of_a_null_edge_and_leaves_the_body_untouched() {
        // Killing the segment's far end `v1` would merge its fan, which
        // holds one half of the null edge, onto `v0`, so the null edge
        // would span `(0,0,0)` and `(1,0,0)`. Both kill doors refuse it
        // through the re-basing gate's null arm, body untouched and the
        // null edge still one point: the keys-only kill structurally,
        // the describing kill with a band and nothing listed.
        let tol = Tol::witness();
        let (mut body, seg, nul) = null_strut_on_a_segment();
        let ends = end_point_bits(&body, nul.edge);
        assert_eq!(ends[0], ends[1]);
        let before = deep_snapshot(&body);
        assert_eq!(
            body.kev(seg.he_plus).map(|_| ()),
            Err(EulerOpError::RebasedNoCarrier { edge: nul.edge })
        );
        assert_eq!(deep_snapshot(&body), before);
        assert_eq!(
            body.kev_describing(seg.he_plus, &[], tol).map(|_| ()),
            Err(EulerOpError::RebasedNoCarrier { edge: nul.edge })
        );
        assert_eq!(deep_snapshot(&body), before);
        assert_eq!(end_point_bits(&body, nul.edge), ends);
    }

    #[test]
    fn kevs_fan_merge_moving_both_halves_of_a_null_edge_keeps_it_one_vertex() {
        // The both-halves arm on the kill side. `w` carries a null
        // self-loop and a strut from `v`; killing the strut toward `w`
        // merges both halves of the null edge onto `v`, so it stays one
        // vertex and one point by structure. The keys-only kill carries
        // it with nothing compared, and so does the describing kill.
        let (body, nul_edge, strut) = null_self_loop_beside_a_strut();
        let tol = Tol::witness();
        let toward_w = body.mate(strut).unwrap();
        let v = body.get_half_edge(toward_w).unwrap().start;
        for describing in [false, true] {
            let mut body = body.clone();
            let killed = if describing {
                body.kev_describing(toward_w, &[], tol).unwrap()
            } else {
                body.kev(toward_w).unwrap()
            };
            assert_ne!(killed.killed_vertex, v);
            let e = body.get_edge(nul_edge).unwrap();
            for he in [e.he_plus, e.he_minus] {
                assert_eq!(body.get_half_edge(he).unwrap().start, v);
            }
            let ends = end_point_bits(&body, nul_edge);
            assert_eq!(ends[0], ends[1], "the null edge is still one point");
            assert_eq!(validate(&body), Ok(()));
        }
    }

    /// [`described_pillow`] with its seed face on a described NURBS
    /// patch in the `z = 0` plane and its second face on the plane
    /// `y = 0`, so the chord edge `(0,0,0) → (1,0,0)` is re-described as
    /// a plane × NURBS `Intersection` (M7-8).
    /// Returns the body and that edge.
    fn m7_8_pillow(tol: Tol) -> (Body<f64>, EdgeKey) {
        use geom_core::spline::KnotVector;
        let (mut body, _seg, split) = described_pillow(tol);
        let s_plus = body.get_face(split.face).unwrap().surface;
        let seed_face = body.face_of_half_edge(split.he_plus).unwrap();
        let s_seed = body.get_face(seed_face).unwrap().surface;
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let ticks = [-1.0, 0.5, 2.0];
        let control: Vec<_> = ticks
            .iter()
            .flat_map(|&x| ticks.iter().map(move |&y| Point3::new(x, y, 0.0)))
            .collect();
        let weights = vec![1.0; control.len()];
        let patch = geom::NurbsSurface::new(k.clone(), k, control, weights).unwrap();
        assert!(patch.is_finite());
        assert!(
            body.describe_slot_for_tests(s_seed, geom::Surface::Nurbs(std::sync::Arc::new(patch)))
        );
        *body.surface_mut(s_plus).unwrap() = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::unit_y(),
                geom_core::Vec3::unit_x(),
            ),
        };
        // The lane's certificate is a hull statement about a control
        // net, so the declared carrier is the chord as a degree-1 spline.
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let chord = geom::NurbsCurve3::new(
            kv,
            vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
            vec![1.0, 1.0],
        )
        .unwrap();
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(s_seed, s_plus),
                selector: geom_brep::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
            },
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(chord))),
            param_start: 0.0,
            param_end: 1.0,
        };
        body.set_edge_curve(split.edge, spec, tol).unwrap();
        (body, split.edge)
    }

    /// The M7-8 pillow's fan site at the old vertex whose run is the
    /// plane × NURBS edge, with that vertex's point.
    fn m7_8_site(body: &Body<f64>, edge: EdgeKey) -> (MevSite, HalfEdgeKey, Point3<f64>) {
        let hp = body.get_edge(edge).unwrap().he_plus;
        let v = body.get_half_edge(hp).unwrap().start;
        let here = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let orbit = body.vertex_orbit(hp).unwrap();
        assert_eq!(orbit.len(), 2, "the pillow's vertex has valence two");
        let site = MevSite::Fan {
            he1: hp,
            he2: orbit[1],
        };
        (site, hp, here)
    }

    #[test]
    fn a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it() {
        // Pinned red: the pcurve pass reports the split circle's image,
        // whose refinement on the wall runs out at this ε, ahead of the
        // pillow's unminted face
        // (`work/pcert/main-red-a-fan-mev-plane-x-nurbs-row-escalates-its-general-lane-at-1e-12`).
        test_utils::pinned_red::row(
            Tol::witness().eps(),
            &[test_utils::least_eps()],
            "the fan mev split",
            &[
                "WallImage(Spent(",
                "Pcurve { finding: Unminted",
            ],
            a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it_row,
        );
    }

    /// The row [`a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it`] runs, under its pin.
    fn a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it_row()
     {
        // The re-basing gate re-derives the M7-8 edge through the lane
        // `f64`'s policy holds: a fan `mev` at the old vertex's own point
        // (the closed spec) carries the edge onto the new vertex, bit for
        // bit, and a move its carrier does not follow (a chord lifting the
        // vertex off both surfaces) is refused on that edge's endpoint
        // residual, body untouched. The no-move split is `mev_null`, which
        // carries the run's certificate untouched; its new edge is then
        // described by a second call.
        let tol = Tol::witness();
        let (pillow, edge) = m7_8_pillow(tol);
        let (site, hp, here) = m7_8_site(&pillow, edge);

        let mut body = pillow.clone();
        let carried = body
            .mev(
                site,
                here,
                crate::test_support_fixtures::unit_circle_from(here),
                tol,
            )
            .expect("the M7-8 edge re-certifies where nothing moves");
        assert_eq!(
            body.get_half_edge(hp).unwrap().start,
            carried.vertex,
            "the M7-8 edge moved onto the new vertex"
        );
        assert_eq!(carrier_bits(&body, edge), carrier_bits(&pillow, edge));

        let mut body = pillow.clone();
        let moved = Point3::new(here.x, here.y, here.z + 1.0);
        let before = deep_snapshot(&body);
        let refused = body.mev(
            site,
            moved,
            geom_brep::EdgeCurveSpec::line_between(here, moved),
            tol,
        );
        assert!(
            matches!(
                refused,
                Err(EulerOpError::RebasedCarrier { edge: e, error })
                    if e == edge && is_endpoint_residual(error)
            ),
            "the M7-8 edge, mev to {moved:?}: {refused:?}"
        );
        assert_eq!(deep_snapshot(&body), before, "mev to {moved:?}");

        let mut body = pillow.clone();
        let carrier_before = carrier_bits(&body, edge);
        let created = body
            .mev_null(site, crate::construction::NewVertexSide::Above)
            .unwrap();
        assert_eq!(
            body.get_half_edge(hp).unwrap().start,
            created.vertex,
            "the M7-8 edge moved onto the new vertex"
        );
        assert_eq!(carrier_bits(&body, edge), carrier_before);
        body.set_edge_curve(
            created.edge,
            crate::test_support_fixtures::unit_circle_from(here),
            tol,
        )
        .unwrap();
        // What the two calls leave: tiers 1 and 2 accept it.
        assert_eq!(validate(&body), Ok(()));
        assert_eq!(crate::validate::validate_closed(&body), Ok(()));
        // Tier 3 does not. Over the pillow's own at-rest reading it
        // adds two, both on the new edge, and a third above 1e-12
        // (below): its circle's description is
        // the scaffolding door's, which is transient and not at rest
        // (`ScaffoldAtRest`), and the circle leaves the plane face it
        // bounds (`PlanarBoundaryResidual`). No
        // description could do better here: the new edge lies on the
        // plane `y = 0` and the `z = 0` patch, which meet in a line, and
        // a closed edge of positive length cannot lie in a line. The
        // no-move split is therefore not an at-rest-certified door.
        let (pillow, _) = m7_8_pillow(tol);
        let mut expected = crate::validate::validate_geometric(&pillow, tol).unwrap_err();
        let plane_face = [created.he_plus, created.he_minus]
            .into_iter()
            .map(|he| body.face_of_half_edge(he).unwrap())
            .find(|&f| {
                matches!(
                    body.face(f).map(|f| f.surface()),
                    Some(Ok(geom::Surface::Plane { .. }))
                )
            })
            .unwrap();
        // Both checks run before check 6, which reads no side of the rowless
        // spline face, and before the pcurve pass (check 8). The pillow
        // reads its rowless spline face as unminted, an image derivable
        // for every edge, and the split's circle, in the patch's plane,
        // has one too: its `General` image.
        let at = expected
            .iter()
            .position(|e| {
                matches!(
                    e,
                    crate::ValidationError::CurvedSideUnread { .. }
                        | crate::ValidationError::Pcurve { .. }
                )
            })
            .unwrap_or(expected.len());
        expected.splice(
            at..at,
            [
                crate::ValidationError::ScaffoldAtRest { edge: created.edge },
                crate::ValidationError::PlanarBoundaryResidual {
                    face: plane_face,
                    edge: created.edge,
                },
            ],
        );
        // The pillow's edges 1 and 2 meet at the M7-8 edge's start as a
        // tie tier 3 cannot read (`TiedVertexUnread`). The split moves
        // that edge onto the new vertex, so the two no longer meet there:
        // the start now joins edge 1 to the new edge, the new vertex the
        // new edge to the M7-8 edge, and no tie is read at either.
        // The pillow's plane face lies between edges 1 and 2 alone, which are
        // along one segment, so it runs nowhere from either and neither is
        // read as a crease (`WedgeCheck::Dihedral`). The split's loop holds
        // the circle too, which that face runs out to.
        let start = pillow.get_half_edge(hp).unwrap().start;
        expected.retain(|e| {
            !matches!(e, crate::ValidationError::TiedVertexUnread { vertex, .. } if *vertex == start)
                && !matches!(
                    e,
                    crate::ValidationError::SliverDihedral {
                        check: crate::validate::WedgeCheck::Dihedral,
                        ..
                    }
                )
        });
        // The two vertices stand on one point key, a pinch of the plane
        // face's boundary. The pillow's own two edges along one line leave
        // that loop undecided already, and it reports one finding.
        // A third finding on the new edge differs by ε. At the default
        // ε and at 1e-6 the circle leaves the patch it bounds by enough
        // that the sign of the wedge between its faces is read at a
        // margin of rounding, and escalates (`WedgeCheck::Sign`). At
        // 1e-12 no sign is read: the new edge's image on the spline face
        // does not derive (its `General` lane escalates, the pinned red
        // of `pcert/main-red-a-fan-mev-plane-x-nurbs-row-escalates-its-
        // general-lane-at-1e-12`), so the fold stops at the image
        // (`WedgeCheck::Image`) before any station is read.
        let mut found = crate::validate::validate_geometric(&body, tol).unwrap_err();
        let third = if Tol::witness().eps() <= test_utils::least_eps() {
            crate::validate::WedgeCheck::Image
        } else {
            crate::validate::WedgeCheck::Sign
        };
        let at = found.iter().position(|e| {
            matches!(
                e,
                crate::ValidationError::SliverDihedral { edge, check, .. }
                    if *edge == created.edge && *check == third
            )
        });
        found.remove(
            at.unwrap_or_else(|| panic!("the new edge's wedge escalates at {third:?}: {found:?}")),
        );
        // The plane face's loop turns no way that a reading can tell, in
        // either body, and each is refused for its own reason. The pillow's
        // is its two edges, which lie along one segment. The split's holds
        // the circle as well, which that plane sees edge-on, so no two of
        // its edges are the whole of why: there is no room beside it.
        let turn_unread = |findings: &mut Vec<crate::ValidationError>| {
            let unread = |e: &crate::ValidationError| {
                matches!(e, crate::ValidationError::LoopTurnUndecided { .. })
            };
            let at = findings
                .iter()
                .position(unread)
                .expect("the turn is not read");
            match findings.remove(at) {
                crate::ValidationError::LoopTurnUndecided { face, unread, .. } => {
                    assert_eq!(face, plane_face);
                    unread.why
                }
                _ => unreachable!("the finding at its own place"),
            }
        };
        let pillows = turn_unread(&mut expected);
        assert!(
            matches!(pillows, crate::LoopTurnWhy::Together(_)),
            "{pillows:?}"
        );
        assert_eq!(turn_unread(&mut found), crate::LoopTurnWhy::Thin);
        assert_eq!(found, expected);
    }

    #[test]
    fn the_no_move_split_leaves_a_null_edge_at_rest_when_its_second_call_fails() {
        // The two calls are not one door: `mev_null` has already run
        // when `set_edge_curve` refuses, and what is left is a null edge
        // at rest, which tier 2 refuses. (A single certified door would
        // leave the body untouched on `Err`.)
        let tol = Tol::witness();
        let (mut body, edge) = m7_8_pillow(tol);
        let (site, _hp, here) = m7_8_site(&body, edge);
        let created = body
            .mev_null(site, crate::construction::NewVertexSide::Above)
            .unwrap();
        let off = Point3::new(here.x + 1.0, here.y, here.z);
        let err = body.set_edge_curve(
            created.edge,
            geom_brep::EdgeCurveSpec::line_between(here, off),
            tol,
        );
        assert!(
            matches!(err, Err(EulerOpError::DescriptionUncertified { .. })),
            "{err:?}"
        );
        assert_eq!(
            crate::validate::validate_closed(&body),
            Err(vec![crate::ValidationError::NoCarrierAtRest {
                edge: created.edge
            }])
        );
    }

    #[test]
    fn a_certified_mev_reaches_a_run_moving_fan_site_through_a_closed_carrier() {
        // The certified door is NOT confined to strut sites. A closed
        // carrier's two endpoints are the same point, so a self-loop
        // circle minted AT the old vertex's own point gives the new
        // edge a forward interval — and the run then moves onto a
        // vertex at its own coordinates, which every spoke's chord
        // still reaches. The gate carries, and the surgery runs.
        let tol = Tol::witness();
        let (mut body, _seed, [_a, b, c, d]) = four_spoke_star();
        let p_old = p(0.0);
        let before = [carrier_bits(&body, b.edge), carrier_bits(&body, c.edge)];
        let created = body
            .mev(
                MevSite::Fan {
                    he1: b.he_plus,
                    he2: d.he_plus,
                },
                p_old,
                crate::test_support_fixtures::unit_circle_from(p_old),
                tol,
            )
            .unwrap();
        assert_eq!(validate(&body), Ok(()));
        assert_eq!(
            body.get_half_edge(b.he_plus).unwrap().start,
            created.vertex,
            "the run moved onto the new vertex"
        );
        let after = [carrier_bits(&body, b.edge), carrier_bits(&body, c.edge)];
        assert_eq!(
            before, after,
            "the moved run's certificates are the ones it had"
        );
    }

    #[test]
    fn the_gate_carries_a_run_an_earlier_kev_had_already_made_stale() {
        // The gate's claim is the narrow one: no edge's carrier is made
        // false BY THIS MOVE. A carrier already missing its own
        // endpoint is planted here with the kill's ungated execution
        // (both kill doors refuse to leave one), and a later `mev` that
        // moves that edge nowhere must not refuse in its name — the
        // edge is no worse for this op, and tier 3 is what reports it.
        let tol = Tol::witness();
        let (mut body, _seed, [a, _b, _c, _d]) = four_spoke_star();
        let s = body
            .mev_line(
                MevSite::Fan {
                    he1: a.he_minus,
                    he2: a.he_minus,
                },
                p(9.0),
                tol,
            )
            .unwrap();
        // Kills the far tip; `s` merges onto `a`'s start vertex while
        // its chord still runs to the dead vertex's point.
        body.kev_ungated(a.he_plus).unwrap();
        let stale = body.get_edge(s.edge).unwrap().he_plus;
        let orbit = body.vertex_orbit(stale).unwrap();
        let i = orbit.iter().position(|&h| h == stale).unwrap();
        let he2 = orbit[(i + 1) % orbit.len()];
        let p_old = p(0.0);
        assert_eq!(
            body.certify_rebased_run(&[stale], p_old, tol),
            Ok(()),
            "a carrier this move does not touch is not this operator's refusal"
        );
        body.mev(
            MevSite::Fan { he1: stale, he2 },
            p_old,
            crate::test_support_fixtures::unit_circle_from(p_old),
            tol,
        )
        .unwrap();
        assert_eq!(validate(&body), Ok(()));
    }

    /// [`described_pillow`] with its chord edge described as the
    /// `Intersection` of its two faces' surfaces, the unit cylinder that
    /// lies on `z = 0` along it and the plane `y = 0`, and the plane then
    /// turned about that line to `sine` off the wall: the edge's carrier
    /// still lies on both, pinned at both ends, and its wedge reads `sine`
    /// at half its unit length. Two planes would be asked nothing of how
    /// they meet. Returns the body and a half of that edge.
    fn pillow_of_a_plane_on_a_round_wall_at(sine: f64, tol: Tol) -> (Body<f64>, HalfEdgeKey) {
        let (mut body, _seg, split) = described_pillow(tol);
        let origin = Point3::new(0.0, 0.0, 0.0);
        let x = geom_core::Vec3::unit_x();
        let plane = |normal| geom::Surface::Plane {
            frame: geom::Frame::new(origin, normal, x),
        };
        let s_plus = body.get_face(split.face).unwrap().surface;
        let seed_face = body.face_of_half_edge(split.he_plus).unwrap();
        let s_seed = body.get_face(seed_face).unwrap().surface;
        let turned = geom_core::Vec3::new(0.0, sine, (1.0 - sine * sine).sqrt());
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -1.0), x, geom_core::Vec3::unit_z()),
            radius: geom::Radius::fixture_at(1.0, tol),
        };
        assert!(body.describe_slot_for_tests(s_seed, wall));
        *body.surface_mut(s_plus).unwrap() = plane(geom_core::Vec3::unit_y());
        let chord = geom_brep::EdgeCurveSpec::line_between(origin, Point3::new(1.0, 0.0, 0.0));
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(s_seed, s_plus),
                selector: geom_brep::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
            },
            ..chord
        };
        body.set_edge_curve(split.edge, spec, tol).unwrap();
        *body.surface_mut(s_plus).unwrap() = plane(turned);
        (body, split.he_plus)
    }

    /// An edge whose two faces are not shown to cross along it, at the
    /// ends it has and at the ends a move gives it alike, is carried
    /// where the move keeps its ends on the carrier, and refused for its
    /// END where the move takes one off. The second half holds the order
    /// of the certification's checks: a wedge read before the endpoint
    /// pins would hide the moved end behind a refusal the gate carries.
    #[test]
    fn the_gate_refuses_a_moved_end_and_not_a_wedge_the_move_leaves_alone() {
        use geom_brep::{CertCheck, CertifyError};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        // Half the unit edge is the arm: a tenth of the zero, which the wall's
        // curvature is read tangent at, and thrice it, which is undecided.
        for sine in [0.2 * band.zero(), 6.0 * band.zero()] {
            let (body, he) = pillow_of_a_plane_on_a_round_wall_at(sine, tol);
            let edge = body.get_half_edge(he).unwrap().edge;
            let curve = body.proven_edge(edge).certified().unwrap();
            let (start, end) = body.rebased_endpoints(edge, &[], Point3::new(0.0, 0.0, 0.0));
            let reach = crate::wedge_reach::wedge_reach_unfinished(
                &body,
                crate::edge_faces(&body, edge),
                curve.carrier(),
                curve.params(),
                band,
            );
            let at_rest = curve
                .reattach(
                    start,
                    end,
                    |k| body.resolve_surface(k),
                    reach.bounds(),
                    band,
                    None,
                )
                .map(|_| ());
            assert!(
                matches!(
                    at_rest,
                    Err(CertifyError::NotTransverse { .. }
                        | CertifyError::Escalated {
                            check: CertCheck::Transversality,
                            ..
                        })
                ),
                "sine {sine:e}: the edge refuses its wedge where it stands: {at_rest:?}"
            );
            assert_both_gate_arms(&body, he, "a plane nearly tangent to a wall");
        }
    }

    /// A wedge undecided at the edge's own ends does not hide a moved END.
    #[test]
    fn the_gate_refuses_a_moved_far_end_behind_an_undecided_wedge() {
        use geom_brep::{CertCheck, CertifyError};
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        for sine in [0.2 * zero, 6.0 * zero] {
            let (body, he) = pillow_of_a_plane_on_a_round_wall_at(sine, tol);
            let edge = body.get_half_edge(he).unwrap().edge;
            let far = body.get_edge(edge).unwrap().he_minus;
            let v = body.get_half_edge(far).unwrap().start;
            let here = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            assert_eq!(body.certify_rebased_run(&[far], here, tol), Ok(()));
            let off = Point3::new(here.x, here.y, here.z + 1.0);
            let got = body.certify_rebased_run(&[far], off, tol);
            assert!(
                matches!(
                    got,
                    Err(EulerOpError::RebasedCarrier {
                        error: CertifyError::ResidualExceeded {
                            check: CertCheck::EndpointEnd | CertCheck::EndpointStart,
                            ..
                        },
                        ..
                    })
                ),
                "sine {sine:e}: {got:?}"
            );
        }
    }

    /// A later check that is not the wedge: a face's plane off the carrier.
    #[test]
    fn the_gate_carries_an_edge_its_face_already_left() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        for gap in [3.0 * zero, 1.0e3 * zero] {
            let (mut body, he) = pillow_of_a_plane_on_a_round_wall_at(1.0, tol);
            let face = body.face_of_half_edge(he).unwrap();
            let s = body.get_face(face).unwrap().surface;
            *body.surface_mut(s).unwrap() = geom::Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, gap, 0.0),
                    geom_core::Vec3::unit_y(),
                    geom_core::Vec3::unit_x(),
                ),
            };
            assert_both_gate_arms(&body, he, "a face off its edge");
        }
    }

    /// A check read BEFORE the pins (a pending face) says nothing of the ends,
    /// so a moved end behind it is refused.
    #[test]
    fn the_gate_does_not_carry_what_a_check_before_the_pins_hides() {
        let tol = Tol::witness();
        let (mut body, he) = pillow_of_a_plane_on_a_round_wall_at(1.0, tol);
        let face = body.face_of_half_edge(he).unwrap();
        let s = body.get_face(face).unwrap().surface;
        body.surfaces[s] = crate::SurfaceSlot::pending();
        let got = body.certify_rebased_run(&[he], Point3::new(0.0, 0.0, 1.0), tol);
        assert!(
            matches!(got, Err(EulerOpError::RebasedCarrier { .. })),
            "{got:?}"
        );
    }

    /// A move that mends a stale end is carried, though a check after the
    /// pins does not pass: the start stands `1` off the curve, and the run
    /// moves it back.
    #[test]
    fn the_gate_carries_a_move_that_mends_a_stale_end() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let (mut body, he) = pillow_of_a_plane_on_a_round_wall_at(6.0 * zero, tol);
        let vertex = body.get_half_edge(he).unwrap().start;
        let point = body.get_vertex(vertex).unwrap().point;
        let on = *body.get_point(point).unwrap();
        *body.points.get_mut(point).unwrap() = Point3::new(on.x, on.y, on.z + 1.0);
        assert_eq!(body.certify_rebased_run(&[he], on, tol), Ok(()));
    }

    #[test]
    fn fan_mev_moves_the_clockwise_run_exclusive_of_he2() {
        // THE direction-pinning test. At a valence-4 vertex with
        // clockwise orbit [pa, pb, pc, pd], splitting Fan { he1: pb,
        // he2: pd } must move exactly {pb, pc} — the run walked
        // CLOCKWISE (next ∘ mate) from pb to pd. A counterclockwise walk
        // would move the complementary asymmetric set {pb, pa}; the
        // assertions below distinguish the two.
        let (mut body, seed, [a, b, c, d]) = four_spoke_star();
        let site = MevSite::Fan {
            he1: b.he_plus,
            he2: d.he_plus,
        };
        // A certified mev cannot reach this surgery AT A MOVED POINT:
        // the run's spokes would start at a vertex their chords do not
        // run to, and the re-basing gate refuses. At the old vertex's
        // own point it reaches it through a closed carrier
        // (`a_certified_mev_reaches_a_run_moving_fan_site_through_a_closed_carrier`);
        // this row is about WHICH halves move, so it drives the
        // surgery through `mev_null`, whose new vertex is the old
        // one's point — nothing moves, so every spoke's certificate is
        // still its own.
        assert!(matches!(
            body.clone().mev_line(site, p(5.0), Tol::witness()),
            Err(EulerOpError::RebasedCarrier { edge, .. }) if edge == b.edge
        ));
        let split = body
            .mev_null(site, crate::construction::NewVertexSide::Above)
            .unwrap();
        assert_eq!(validate(&body), Ok(()));

        let v = seed.vertex;
        let w = split.vertex;
        let start = |body: &Body<f64>, he| body.get_half_edge(he).unwrap().start;
        // Moved: the clockwise run [pb, pc).. i.e. {pb, pc}.
        assert_eq!(start(&body, b.he_plus), w);
        assert_eq!(start(&body, c.he_plus), w);
        // NOT moved: pa (which the CCW walk would have moved) and pd
        // (exclusive end).
        assert_eq!(start(&body, a.he_plus), v);
        assert_eq!(start(&body, d.he_plus), v);
        // The new edge runs old → new.
        assert_eq!(start(&body, split.he_plus), v);
        assert_eq!(body.half_edge_end(split.he_plus), Some(w));
        // Full orbits after the split, hand-derived: at v the plus half
        // replaces the moved run; at w the minus half precedes it.
        assert_eq!(
            body.vertex_orbit(split.he_plus),
            Some(vec![split.he_plus, d.he_plus, a.he_plus])
        );
        assert_eq!(
            body.vertex_orbit(split.he_minus),
            Some(vec![split.he_minus, b.he_plus, c.he_plus])
        );
        // Emanating rule held on both vertices.
        assert_eq!(body.get_vertex(v).unwrap().emanating, Some(split.he_plus));
        assert_eq!(body.get_vertex(w).unwrap().emanating, Some(split.he_minus));
    }

    #[test]
    fn fan_mev_splices_across_two_loops() {
        // GWB's two-face mev form: he1 and he2 start at the same vertex
        // but sit in DIFFERENT loops (the new halves land in different
        // loops too — he_plus in he1's, he_minus in he2's).
        // Build the digon pillow through the ops (as in the module
        // doctest): at the seed vertex v the orbit is [p, hp2] with p in
        // the new face's loop and hp2 in the old loop.
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p(1.0),
                Tol::witness(),
            )
            .unwrap();
        let split = body
            .mef_chord(
                MefSite::Chords {
                    he1: seg.he_plus,
                    he2: seg.he_minus,
                },
                Tol::witness(),
            )
            .unwrap();
        assert_eq!(
            body.vertex_orbit(seg.he_plus),
            Some(vec![seg.he_plus, split.he_plus])
        );

        let site = MevSite::Fan {
            he1: seg.he_plus,
            he2: split.he_plus,
        };
        // As in the valence-4 star: the certified door refuses to move
        // `seg`'s chord to p(2.0), a vertex it does not run to, so the
        // cross-loop splice is pinned through the coincident door.
        assert!(matches!(
            body.clone().mev_line(site, p(2.0), Tol::witness()),
            Err(EulerOpError::RebasedCarrier { edge, .. }) if edge == seg.edge
        ));
        let fan = body
            .mev_null(site, crate::construction::NewVertexSide::Above)
            .unwrap();
        assert_eq!(validate(&body), Ok(()));

        // The run [seg.he_plus] moved to the new vertex.
        assert_eq!(body.get_half_edge(seg.he_plus).unwrap().start, fan.vertex);
        // Each new half landed in its addressing half-edge's loop.
        assert_eq!(
            body.get_half_edge(fan.he_plus).unwrap().parent_loop,
            split.r#loop, // seg.he_plus's loop (the mef moved it there)
        );
        assert_eq!(
            body.get_half_edge(fan.he_minus).unwrap().parent_loop,
            seed.r#loop, // split.he_plus's loop
        );
        // v's orbit swapped the moved half for the new plus half.
        assert_eq!(
            body.vertex_orbit(fan.he_plus),
            Some(vec![fan.he_plus, split.he_plus])
        );
    }

    // ------------------------------------------------------------------
    // mef: self-loop, Lone (circular edge), ring split
    // ------------------------------------------------------------------

    #[test]
    fn self_loop_mef_makes_a_one_edge_circular_face() {
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p(1.0),
                Tol::witness(),
            )
            .unwrap();
        // he1 == he2 at the new vertex: empty run, self-loop face.
        let site = MefSite::Chords {
            he1: seg.he_minus,
            he2: seg.he_minus,
        };
        let circ = body.mef_chord(site, Tol::witness()).unwrap();
        assert_eq!(validate(&body), Ok(()));

        // New face's outer loop: the self-cycled minus half alone.
        assert_eq!(body.loop_cycle(circ.he_minus), Some(vec![circ.he_minus]));
        assert_eq!(
            body.get_loop(circ.r#loop).unwrap().boundary,
            LoopBoundary::Cycle {
                first: circ.he_minus
            }
        );
        assert_eq!(body.get_face(circ.face).unwrap().outer, circ.r#loop);
        // Old loop: plus half spliced before he1, both ends at w.
        assert_eq!(
            body.loop_cycle(seg.he_plus),
            Some(vec![seg.he_plus, circ.he_plus, seg.he_minus])
        );
        let w = seg.vertex;
        assert_eq!(body.edge_vertices(circ.edge), Some((w, w)));
        // New face shares the old face's surface (M1 geometry policy).
        assert_eq!(body.get_face(circ.face).unwrap().surface, seed.surface);
        // Chords never touches emanating.
        assert_eq!(body.get_vertex(w).unwrap().emanating, Some(seg.he_minus));
        // Typed provenance with the exact site.
        assert_eq!(
            body.provenance(EntityId::Face(circ.face)),
            Some(&Provenance::Mef { site })
        );
    }

    #[test]
    fn lone_mef_makes_a_circular_edge_from_a_lone_vertex() {
        // Mäntylä Fig. 9.8(b): lone dot ⇒ circle through the dot — one
        // self-loop edge, two one-half-edge loops, two faces.
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        let circ = body
            .mef_chord(
                MefSite::Lone {
                    r#loop: seed.r#loop,
                },
                Tol::witness(),
            )
            .unwrap();
        assert_eq!(validate(&body), Ok(()));

        assert_eq!(body.vertices().count(), 1);
        assert_eq!(body.edges().count(), 1);
        assert_eq!(body.faces().count(), 2);
        assert_eq!(body.loops().count(), 2);
        assert_eq!(body.half_edges().count(), 2);
        // Old loop keeps the plus half; the new face's outer loop gets
        // the minus half (he1's "side", degenerately).
        assert_eq!(
            body.get_loop(seed.r#loop).unwrap().boundary,
            LoopBoundary::Cycle {
                first: circ.he_plus
            }
        );
        assert_eq!(
            body.get_loop(circ.r#loop).unwrap().boundary,
            LoopBoundary::Cycle {
                first: circ.he_minus
            }
        );
        assert_eq!(body.loop_cycle(circ.he_plus), Some(vec![circ.he_plus]));
        assert_eq!(body.loop_cycle(circ.he_minus), Some(vec![circ.he_minus]));
        // The lone vertex gained its first half-edge (the one case where
        // mef touches emanating); its orbit covers both halves.
        assert_eq!(
            body.get_vertex(seed.vertex).unwrap().emanating,
            Some(circ.he_plus)
        );
        assert_eq!(
            body.vertex_orbit(circ.he_plus),
            Some(vec![circ.he_plus, circ.he_minus])
        );
        // Surface shared, shell joined.
        let new_face = body.get_face(circ.face).unwrap();
        assert_eq!(new_face.surface, seed.surface);
        assert_eq!(new_face.shell, seed.shell);
        assert_eq!(
            body.get_shell(seed.shell).unwrap().faces,
            vec![seed.face, circ.face]
        );
    }

    /// The island keys added by [`pillow_with_island`].
    struct Island {
        v2: VertexKey,
        v3: VertexKey,
        /// Island face C's cycle: `c0: v2 → v3`, `c1: v3 → v2`.
        c0: HalfEdgeKey,
        c1: HalfEdgeKey,
        /// Ring R's cycle (their mates): `r0: v3 → v2`, `r1: v2 → v3`.
        r0: HalfEdgeKey,
        r1: HalfEdgeKey,
        /// The ring loop, an interior loop of the pillow's face A.
        ring: LoopKey,
        face_c: FaceKey,
    }

    /// Grafts a digon *island* into the pillow's face A: a floating
    /// two-vertex face C inside A, whose boundary's mates form a RING of
    /// A. The minimal tier-1-valid body with an interior loop (rings
    /// cannot be built through Euler ops until PR 3's kemr, so the raw
    /// builder supplies the fixture).
    fn pillow_with_island() -> (NgonPillow, Island) {
        let mut t = pillow(Tol::witness());
        let body = &mut t.body;
        let null_he = HalfEdgeKey::default();

        let p2 = body.add_point(p(10.0));
        let p3 = body.add_point(p(11.0));
        let v2 = body.add_vertex(
            Vertex {
                point: p2,
                emanating: None,
            },
            prov(),
        );
        let v3 = body.add_vertex(
            Vertex {
                point: p3,
                emanating: None,
            },
            prov(),
        );
        let cu2 = body.add_curve(crate::fixtures::test_curve(p(10.0), Tol::witness()));
        let cu3 = body.add_curve(crate::fixtures::test_curve(p(11.0), Tol::witness()));
        let e2 = body.add_edge(
            Edge {
                he_plus: null_he,
                he_minus: null_he,
                curve: cu2,
            },
            prov(),
        );
        let e3 = body.add_edge(
            Edge {
                he_plus: null_he,
                he_minus: null_he,
                curve: cu3,
            },
            prov(),
        );
        let half = |body: &mut Body<f64>, edge, start| {
            body.add_half_edge(
                HalfEdge {
                    edge,
                    start,
                    parent_loop: LoopKey::default(),
                    next: null_he,
                    prev: null_he,
                },
                prov(),
            )
        };
        let c0 = half(body, e2, v2);
        let c1 = half(body, e3, v3);
        let r0 = half(body, e2, v3);
        let r1 = half(body, e3, v2);
        let ring = body.add_loop(
            Loop {
                boundary: LoopBoundary::Cycle { first: r0 },
                face: t.face_a,
            },
            prov(),
        );
        let loop_c = body.add_loop(
            Loop {
                boundary: LoopBoundary::Cycle { first: c0 },
                face: FaceKey::default(),
            },
            prov(),
        );
        let surface_c = body.add_pending_surface();
        let face_c = body.add_face(
            Face {
                sense: geom_brep::FaceSense::ALONG,
                surface: surface_c,
                outer: loop_c,
                rings: vec![],
                shell: t.shell,
            },
            prov(),
        );
        body.get_loop_mut(loop_c).unwrap().face = face_c;
        body.get_shell_mut(t.shell).unwrap().faces.push(face_c);
        body.get_face_mut(t.face_a).unwrap().rings.push(ring);
        // Close the two digon cycles and the bijection.
        for (a, b, parent) in [(c0, c1, loop_c), (r0, r1, ring)] {
            for (x, y) in [(a, b), (b, a)] {
                let he = body.get_half_edge_mut(x).unwrap();
                he.next = y;
                he.prev = y;
                he.parent_loop = parent;
            }
        }
        body.get_edge_mut(e2).unwrap().he_plus = c0;
        body.get_edge_mut(e2).unwrap().he_minus = r0;
        body.get_edge_mut(e3).unwrap().he_plus = c1;
        body.get_edge_mut(e3).unwrap().he_minus = r1;
        body.get_vertex_mut(v2).unwrap().emanating = Some(c0);
        body.get_vertex_mut(v3).unwrap().emanating = Some(c1);

        assert_eq!(validate(&t.body), Ok(()), "fixture must be tier-1 valid");
        (
            t,
            Island {
                v2,
                v3,
                c0,
                c1,
                r0,
                r1,
                ring,
                face_c,
            },
        )
    }

    #[test]
    fn mef_splits_a_ring_and_the_ring_stays_a_ring() {
        let (mut t, island) = pillow_with_island();
        let site = MefSite::Chords {
            he1: island.r0,
            he2: island.r1,
        };
        let split = t.body.mef_chord(site, Tol::witness()).unwrap();
        assert_eq!(validate(&t.body), Ok(()));

        // he1's side (r0) became the NEW face's outer loop...
        assert_eq!(
            t.body.get_half_edge(island.r0).unwrap().parent_loop,
            split.r#loop
        );
        assert_eq!(t.body.get_face(split.face).unwrap().outer, split.r#loop);
        assert_eq!(
            t.body.loop_cycle(split.he_minus),
            Some(vec![split.he_minus, island.r0])
        );
        // ...while the old loop is STILL a ring of face A (mef does not
        // reclassify rings; ring_move is PR 3), re-anchored at he_plus.
        assert_eq!(t.body.get_face(t.face_a).unwrap().rings, vec![island.ring]);
        assert_eq!(t.body.get_face(t.face_a).unwrap().outer, t.loop_a);
        assert_eq!(
            t.body.get_loop(island.ring).unwrap().boundary,
            LoopBoundary::Cycle {
                first: split.he_plus
            }
        );
        assert_eq!(
            t.body.loop_cycle(split.he_plus),
            Some(vec![split.he_plus, island.r1])
        );
        // The new edge joins start(he1) = v3 to start(he2) = v2, plus
        // half in the old loop.
        assert_eq!(
            t.body.edge_vertices(split.edge),
            Some((island.v3, island.v2))
        );
        // Shared surface with face A (the split face), same shell.
        assert_eq!(
            t.body.get_face(split.face).unwrap().surface,
            t.body.get_face(t.face_a).unwrap().surface
        );
        assert_eq!(t.body.get_face(split.face).unwrap().shell, t.shell);
    }

    // ------------------------------------------------------------------
    // find_half_edge
    // ------------------------------------------------------------------

    #[test]
    fn find_half_edge_scans_outer_then_rings_in_cycle_order() {
        let (t, island) = pillow_with_island();
        // Outer loop of face A: a0 runs v0 → v1, a1 runs v1 → v0.
        assert_eq!(
            t.body
                .find_half_edge(t.face_a, t.vertices[0], t.vertices[1]),
            Some(t.hes_a[0])
        );
        assert_eq!(
            t.body
                .find_half_edge(t.face_a, t.vertices[1], t.vertices[0]),
            Some(t.hes_a[1])
        );
        // Ring members are found through face A (scanned after the
        // outer loop): r1 runs v2 → v3, r0 runs v3 → v2.
        assert_eq!(
            t.body.find_half_edge(t.face_a, island.v2, island.v3),
            Some(island.r1)
        );
        assert_eq!(
            t.body.find_half_edge(t.face_a, island.v3, island.v2),
            Some(island.r0)
        );
        // The island's own face finds its halves (c0: v2 → v3,
        // c1: v3 → v2).
        assert_eq!(
            t.body.find_half_edge(island.face_c, island.v2, island.v3),
            Some(island.c0)
        );
        assert_eq!(
            t.body.find_half_edge(island.face_c, island.v3, island.v2),
            Some(island.c1)
        );
        // No such half-edge in this face: the pillow's rim pair does not
        // appear in the island face.
        assert_eq!(
            t.body
                .find_half_edge(island.face_c, t.vertices[0], t.vertices[1]),
            None
        );
        // Totality: a stale face key is None, not a panic.
        assert_eq!(
            t.body
                .find_half_edge(FaceKey::default(), island.v2, island.v3),
            None
        );
    }

    // ------------------------------------------------------------------
    // Preconditions: every EulerOpError variant reachable and exact,
    // with the body untouched on Err; a torn body panics in the plan,
    // the body untouched.
    // ------------------------------------------------------------------

    #[test]
    fn stale_half_edge_key_is_rejected() {
        let mut t = pillow(Tol::witness());
        let dead = t.body.add_half_edge(
            HalfEdge {
                edge: t.edges[0],
                start: t.vertices[0],
                parent_loop: t.loop_a,
                next: t.hes_a[0],
                prev: t.hes_a[0],
            },
            prov(),
        );
        t.body.half_edges.remove(dead);
        let live = t.hes_a[0];
        for (he1, he2, role) in [(dead, dead, "he1"), (live, dead, "he2")] {
            let expected = EulerOpError::Argument(BadArgument::Stale {
                role,
                key: EntityId::HalfEdge(dead),
            });
            assert_err_deep_unchanged(&mut t.body, &expected, |body| {
                body.mev_line(MevSite::Fan { he1, he2 }, p(9.0), Tol::witness())
                    .unwrap_err()
            });
            // Same rejection through mef's addressing.
            assert_err_deep_unchanged(&mut t.body, &expected, |body| {
                body.mef_chord(MefSite::Chords { he1, he2 }, Tol::witness())
                    .unwrap_err()
            });
        }
    }

    #[test]
    fn stale_loop_key_is_rejected() {
        let mut t = pillow(Tol::witness());
        let dead = t.body.add_loop(
            Loop {
                boundary: LoopBoundary::Empty {
                    vertex: t.vertices[0],
                },
                face: t.face_a,
            },
            prov(),
        );
        t.body.loops.remove(dead);
        let expected = EulerOpError::Argument(BadArgument::Stale {
            role: "loop",
            key: EntityId::Loop(dead),
        });
        assert_err_deep_unchanged(&mut t.body, &expected, |body| {
            body.mev_line(MevSite::Lone { r#loop: dead }, p(9.0), Tol::witness())
                .unwrap_err()
        });
        assert_err_deep_unchanged(&mut t.body, &expected, |body| {
            body.mef_chord(MefSite::Lone { r#loop: dead }, Tol::witness())
                .unwrap_err()
        });
    }

    #[test]
    fn a_dangling_anchor_point_panics_naming_the_vertex() {
        let mut t = pillow(Tol::witness());
        // Torn: v0's point is removed; mef needs its coordinates for
        // the placeholder curve anchor.
        let dead_point = t.body.points.remove(t.points[0]);
        assert!(dead_point.is_some());
        let premise = format!(
            "{}'s point names {}, which does not resolve",
            EntityId::Vertex(t.vertices[0]),
            GeomRef::Point(t.points[0])
        );
        // a0 starts at v0 (whose point is now gone); every earlier
        // precondition (same loop, cycle walk, prevs, face, shell)
        // passes, so the anchor resolution is what fires.
        assert_torn_op_panics("mef's anchor", &mut t.body, &[&premise, ROW_FOUR], |body| {
            body.mef_chord(
                MefSite::Chords {
                    he1: t.hes_a[0],
                    he2: t.hes_a[1],
                },
                Tol::witness(),
            )
        });
    }

    #[test]
    fn fan_start_mismatch_is_rejected() {
        let mut t = pillow(Tol::witness());
        // a0 starts at v0, a1 at v1.
        let expected = EulerOpError::FanStartMismatch {
            he1: t.hes_a[0],
            he2: t.hes_a[1],
        };
        assert_err_deep_unchanged(&mut t.body, &expected, |body| {
            body.mev_line(
                MevSite::Fan {
                    he1: t.hes_a[0],
                    he2: t.hes_a[1],
                },
                p(9.0),
                Tol::witness(),
            )
            .unwrap_err()
        });
    }

    #[test]
    fn broken_fan_orbit_panics() {
        let mut t = pillow(Tol::witness());
        // Tear the edge ↔ half-edge bijection so mate(a0) fails: the
        // orbit walk from a0 breaks. a0 and b1 both start at v0.
        t.body.get_edge_mut(t.edges[0]).unwrap().he_plus = t.hes_a[1];
        let walk = format!("the orbit walk from {:?}", t.hes_a[0]);
        assert_torn_op_panics("mev fan", &mut t.body, &[&walk, ROW_FOUR], |body| {
            body.mev_line(
                MevSite::Fan {
                    he1: t.hes_a[0],
                    he2: t.hes_b[1],
                },
                p(9.0),
                Tol::witness(),
            )
        });
    }

    /// A segment with a strut at its far end, torn by two `next`
    /// writes so that the far vertex's clockwise walk from the strut is
    /// `[strut+, seg+, seg−]`: it closes and reaches both halves at the
    /// vertex, through `seg+`, which starts at the segment's other end.
    fn torn_strutted_segment() -> (Body<f64>, MevCreated, MevCreated) {
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p(1.0),
                Tol::witness(),
            )
            .unwrap();
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: seg.he_minus,
                    he2: seg.he_minus,
                },
                p(2.0),
                Tol::witness(),
            )
            .unwrap();
        body.get_half_edge_mut(strut.he_minus).unwrap().next = seg.he_plus;
        body.get_half_edge_mut(seg.he_minus).unwrap().next = seg.he_minus;
        assert_eq!(
            crate::validate::vertex_orbit_reading_no_start(&body, strut.he_plus),
            Some(vec![strut.he_plus, seg.he_plus, seg.he_minus])
        );
        (body, seg, strut)
    }

    /// Every fan door at `(he1, he2)` on `body`, each panicking on the
    /// orbit walk from `he1` in the plan phase, the body untouched: `mev_null`,
    /// `mev_line` to a moved point, and a certified `mev` that moves
    /// nothing (a closed carrier at the old point, which the re-basing
    /// gate passes wherever the run starts at the split vertex).
    fn every_fan_door_panics_on_the_torn_walk(
        body: &mut Body<f64>,
        he1: HalfEdgeKey,
        he2: HalfEdgeKey,
    ) {
        let walk = format!("the orbit walk from {he1:?}");
        let premise = &[walk.as_str(), ROW_FOUR];
        let tol = Tol::witness();
        let site = MevSite::Fan { he1, he2 };
        let v = body.get_half_edge(he1).unwrap().start;
        let at = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        assert_torn_op_panics("mev_null", body, premise, |b| {
            b.mev_null(site, crate::construction::NewVertexSide::Above)
        });
        assert_torn_op_panics("mev_line", body, premise, |b| {
            b.mev_line(site, at + geom_core::Vec3::new(0.5, 0.0, 0.0), tol)
        });
        assert_torn_op_panics("mev", body, premise, |b| {
            b.mev(
                site,
                at,
                crate::test_support_fixtures::unit_circle_from(at),
                tol,
            )
        });
    }

    #[test]
    fn a_torn_orbit_at_a_fan_site_panics_in_every_fan_door() {
        // From the strut the torn half is in the moved run, and a fan
        // split would re-base `seg+` off the segment's other end; from
        // the segment the run is `[seg−]` and the torn half follows
        // `he2`, and a split would carry the torn walk into its
        // result. Both are the split vertex's orbit only by the walk's
        // say-so, and every door panics in the plan phase.
        let (mut body, seg, strut) = torn_strutted_segment();
        every_fan_door_panics_on_the_torn_walk(&mut body, strut.he_plus, seg.he_minus);
        every_fan_door_panics_on_the_torn_walk(&mut body, seg.he_minus, strut.he_plus);
    }

    /// The declined cube torn by two `next` writes, by position in its
    /// half-edge arena, with the arena's keys. A static witness: the
    /// walk from `halves[5]` closes through `halves[6]` and leaves its
    /// start vertex on the way, and so does the walk from `halves[6]`.
    fn twice_torn_cube() -> (Body<f64>, Vec<HalfEdgeKey>) {
        let tol = Tol::witness();
        let mut body = crate::test_support_fixtures::declined_cube::<f64>(tol).body;
        let halves: Vec<HalfEdgeKey> = body.half_edges().map(|(k, _)| k).collect();
        body.get_half_edge_mut(halves[19]).unwrap().next = halves[6];
        body.get_half_edge_mut(halves[4]).unwrap().next = halves[11];
        for (from, to) in [(halves[5], halves[6]), (halves[6], halves[5])] {
            let v = body.get_half_edge(from).unwrap().start;
            let orbit = crate::validate::vertex_orbit_reading_no_start(&body, from).unwrap();
            assert!(orbit.contains(&to), "the walk from {from:?} reaches {to:?}");
            assert!(
                orbit
                    .iter()
                    .any(|&h| body.get_half_edge(h).unwrap().start != v),
                "the walk from {from:?} leaves its start vertex"
            );
        }
        (body, halves)
    }

    #[test]
    fn a_twice_torn_declined_cube_panics_on_a_fan_split() {
        let (mut body, halves) = twice_torn_cube();
        let (a, b) = (halves[5], halves[6]);
        every_fan_door_panics_on_the_torn_walk(&mut body, a, b);
        every_fan_door_panics_on_the_torn_walk(&mut body, b, a);
    }

    #[test]
    fn a_strut_on_a_torn_orbit_panics_in_every_fan_door() {
        // A strut moves no half-edge but splices its new plus half into
        // the walk from `he1`; on a walk that leaves the vertex that is
        // a torn orbit, and every door panics in the plan phase.
        let (mut body, seg, strut) = torn_strutted_segment();
        for he in [strut.he_plus, seg.he_minus] {
            every_fan_door_panics_on_the_torn_walk(&mut body, he, he);
        }
        let (mut cube, halves) = twice_torn_cube();
        for he in [halves[5], halves[6]] {
            every_fan_door_panics_on_the_torn_walk(&mut cube, he, he);
        }
    }

    /// The declined cube torn by one `next` write, on `mate(a)`, a
    /// half-edge that starts at another vertex and ends at the seed
    /// corner `v`, whose clockwise orbit is `[a, b, c]`: `v`'s walk from
    /// `a` skips `b` and closes `[a, c]` at `v`, and `b`'s walk runs into
    /// that cycle and never returns to `b`. A static witness: the walk
    /// from `a` passes the start proof, and is not `v`'s orbit.
    fn cube_with_a_walk_run_into_a_corner() -> (Body<f64>, [HalfEdgeKey; 3]) {
        let tol = Tol::witness();
        let cube = crate::test_support_fixtures::declined_cube::<f64>(tol);
        let mut body = cube.body;
        let v = cube.seed.vertex;
        let a = body.get_vertex(v).unwrap().emanating.unwrap();
        let &[_, b, c] = body.vertex_orbit(a).unwrap().as_slice() else {
            unreachable!("a cube corner meets three edges")
        };
        let torn = body.mate(a).unwrap();
        assert_ne!(
            body.get_half_edge(torn).unwrap().start,
            v,
            "torn at another vertex"
        );
        body.get_half_edge_mut(torn).unwrap().next = c;
        assert_eq!(body.vertex_orbit(a), Some(vec![a, c]), "closes at v past b");
        assert_eq!(body.vertex_orbit(b), None, "b's walk runs into [a, c]");
        (body, [a, b, c])
    }

    #[test]
    fn a_fan_split_panics_on_a_walk_another_walk_runs_into() {
        // Every fan site on the cycle the walk from `a` closes, struts
        // included: a split there would re-base part of `v`'s orbit and
        // strand `b` on the walk that runs into it, and the plan panics
        // before any write.
        let (mut body, [a, _, c]) = cube_with_a_walk_run_into_a_corner();
        for (he1, he2) in [(a, c), (c, a), (a, a), (c, c)] {
            every_fan_door_panics_on_the_torn_walk(&mut body, he1, he2);
        }
    }

    #[test]
    fn a_vertex_keyed_read_refuses_a_walk_another_walk_runs_into() {
        // `v`'s emanating `a` walks `[a, c]`, which meets two of the
        // three edges at `v`; every vertex-keyed read refuses rather than
        // answer part of the orbit.
        let (body, [a, ..]) = cube_with_a_walk_run_into_a_corner();
        let v = body.get_half_edge(a).unwrap().start;
        assert_eq!(body.get_vertex(v).unwrap().emanating, Some(a));
        assert_eq!(body.vertex_orbit_of(v), None, "vertex_orbit_of");
        assert_eq!(body.edges_of_vertex(v), None, "edges_of_vertex");
        assert_eq!(body.faces_of_vertex(v), None, "faces_of_vertex");
    }

    #[test]
    fn a_fan_split_past_a_paired_tear_leaves_no_minted_key_in_an_orbit_error() {
        // The stated limit of the inversion proof: the witness's `next`
        // tear paired with `prev(c) = mate(a)` makes the walk `[a, c]`
        // invert, so every vertex-keyed read answers it and every fan
        // site splits, stranding `b`. The validator reports the split at
        // `v`, and no minted key lands in an orbit error.
        let (mut body, [a, _, c]) = cube_with_a_walk_run_into_a_corner();
        let v = body.get_half_edge(a).unwrap().start;
        body.get_half_edge_mut(c).unwrap().prev = body.mate(a).unwrap();
        assert!(body.orbit_inverts(&[a, c]), "the walk inverts");
        assert_eq!(body.vertex_orbit_of(v), Some(vec![a, c]), "b is stranded");
        for (he1, he2) in [(a, c), (c, a), (a, a), (c, c)] {
            let mut trial = body.clone();
            let mut scope = trial.begin_surgery_on_a_torn_body();
            let site = MevSite::Fan { he1, he2 };
            let created = scope
                .mev_null(site, crate::construction::NewVertexSide::Above)
                .unwrap_or_else(|err| panic!("{site:?} refused {err:?}"));
            drop(scope);
            let errors = validate(&trial).unwrap_err();
            assert!(
                errors.iter().any(|e| matches!(
                    e,
                    crate::ValidationError::SplitVertexOrbit { vertex, .. } if *vertex == v
                )),
                "{site:?}: the split at v is reported: {errors:?}"
            );
            let minted = |he: &HalfEdgeKey| [created.he_plus, created.he_minus].contains(he);
            for error in &errors {
                let names_a_minted_key = match error {
                    crate::ValidationError::OrbitForeignMember { vertex, half_edge } => {
                        *vertex == created.vertex || minted(half_edge)
                    }
                    crate::ValidationError::SplitVertexOrbit { vertex, .. }
                    | crate::ValidationError::VertexOrbitOverrun { vertex } => {
                        *vertex == created.vertex
                    }
                    _ => false,
                };
                assert!(
                    !names_a_minted_key,
                    "{site:?}: {error:?} names a minted key"
                );
            }
        }
    }

    #[test]
    fn a_torn_walk_panics_ahead_of_a_dangling_prev_link() {
        // The orbit proof precedes the `prev` links in the documented
        // order, so a torn walk with a dangling `prev(he1)` or
        // `prev(he2)` names the torn walk, not the stale link.
        let (body, seg, strut) = torn_strutted_segment();
        for (he1, he2) in [(strut.he_plus, seg.he_minus), (seg.he_minus, strut.he_plus)] {
            for dangling in [he1, he2] {
                let mut body = body.clone();
                body.get_half_edge_mut(dangling).unwrap().prev = HalfEdgeKey::default();
                every_fan_door_panics_on_the_torn_walk(&mut body, he1, he2);
            }
        }
    }

    #[test]
    fn a_fan_split_on_the_untorn_cube_moves_exactly_its_orbit_slice() {
        // The control: the counterexample's sites on the cube before
        // the tears. Every door that moves nothing splits, the run
        // `[he1 .. he2)` of the vertex's orbit moves to the new vertex
        // and nothing else changes its start.
        let tol = Tol::witness();
        let cube = crate::test_support_fixtures::declined_cube::<f64>(tol).body;
        let halves: Vec<HalfEdgeKey> = cube.half_edges().map(|(k, _)| k).collect();
        let (a, b) = (halves[5], halves[6]);
        for (he1, he2) in [(a, b), (b, a)] {
            let site = MevSite::Fan { he1, he2 };
            let v = cube.get_half_edge(he1).unwrap().start;
            let at = *cube.get_point(cube.get_vertex(v).unwrap().point).unwrap();
            let orbit = cube.vertex_orbit(he1).unwrap();
            let run = &orbit[..orbit.iter().position(|&h| h == he2).unwrap()];
            assert!(!run.is_empty());
            for door in ["mev_null", "mev"] {
                let mut body = cube.clone();
                let created = if door == "mev_null" {
                    body.mev_null(site, crate::construction::NewVertexSide::Above)
                        .unwrap()
                } else {
                    body.mev(
                        site,
                        at,
                        crate::test_support_fixtures::unit_circle_from(at),
                        tol,
                    )
                    .unwrap()
                };
                assert_eq!(validate(&body), Ok(()), "{door}");
                for &h in &halves {
                    let start = body.get_half_edge(h).unwrap().start;
                    let expected = if run.contains(&h) {
                        created.vertex
                    } else {
                        cube.get_half_edge(h).unwrap().start
                    };
                    assert_eq!(start, expected, "{door}: {h:?}");
                }
            }
        }
    }

    #[test]
    fn chords_in_different_loops_are_rejected() {
        let mut t = pillow(Tol::witness());
        let expected = EulerOpError::NotSameLoop {
            he1: t.hes_a[0],
            he2: t.hes_b[0],
        };
        assert_err_deep_unchanged(&mut t.body, &expected, |body| {
            body.mef_chord(
                MefSite::Chords {
                    he1: t.hes_a[0],
                    he2: t.hes_b[0],
                },
                Tol::witness(),
            )
            .unwrap_err()
        });
    }

    #[test]
    fn broken_loop_cycle_panics() {
        let mut t = pillow(Tol::witness());
        // Tear a0's next into loop B: the cycle walk from a0 can never
        // reach a1 (nor return to a0).
        t.body.get_half_edge_mut(t.hes_a[0]).unwrap().next = t.hes_b[0];
        let walk = format!("the loop walk from {:?} does not close", t.hes_a[0]);
        assert_torn_op_panics("mef chords", &mut t.body, &[&walk, ROW_FOUR], |body| {
            body.mef_chord(
                MefSite::Chords {
                    he1: t.hes_a[0],
                    he2: t.hes_a[1],
                },
                Tol::witness(),
            )
        });
    }

    #[test]
    fn non_empty_loop_is_rejected_by_lone_sites() {
        let mut t = pillow(Tol::witness());
        let expected = EulerOpError::LoopNotEmpty { r#loop: t.loop_a };
        assert_err_deep_unchanged(&mut t.body, &expected, |body| {
            body.mev_line(MevSite::Lone { r#loop: t.loop_a }, p(9.0), Tol::witness())
                .unwrap_err()
        });
        assert_err_deep_unchanged(&mut t.body, &expected, |body| {
            body.mef_chord(MefSite::Lone { r#loop: t.loop_a }, Tol::witness())
                .unwrap_err()
        });
    }

    #[test]
    fn chords_claiming_an_empty_parent_loop_panic() {
        let mut t = pillow(Tol::witness());
        // Torn: a fresh empty loop, and a0/a1 claim it as parent.
        let p2 = t.body.add_point(p(9.0));
        let v2 = t.body.add_vertex(
            Vertex {
                point: p2,
                emanating: None,
            },
            prov(),
        );
        let empty = t.body.add_loop(
            Loop {
                boundary: LoopBoundary::Empty { vertex: v2 },
                face: t.face_a,
            },
            prov(),
        );
        t.body.get_half_edge_mut(t.hes_a[0]).unwrap().parent_loop = empty;
        t.body.get_half_edge_mut(t.hes_a[1]).unwrap().parent_loop = empty;
        let premise = format!("{:?} claims loop {empty:?}, which is empty", t.hes_a[0]);
        assert_torn_op_panics("mef chords", &mut t.body, &[&premise, ROW_FOUR], |body| {
            body.mef_chord(
                MefSite::Chords {
                    he1: t.hes_a[0],
                    he2: t.hes_a[1],
                },
                Tol::witness(),
            )
        });
    }

    #[test]
    fn chords_with_dangling_second_start_vertex_panic() {
        let mut t = pillow(Tol::witness());
        // Torn: a1's start vertex (v1) is removed; every earlier
        // precondition (resolution, same loop, cycle walk, prevs, face,
        // shell, anchor at v0) passes, so the start(he2) lookup is what
        // fires.
        t.body.vertices.remove(t.vertices[1]);
        let premise = format!(
            "{}'s start names {}, which does not resolve",
            EntityId::HalfEdge(t.hes_a[1]),
            EntityId::Vertex(t.vertices[1])
        );
        assert_torn_op_panics("mef chords", &mut t.body, &[&premise, ROW_FOUR], |body| {
            body.mef_chord(
                MefSite::Chords {
                    he1: t.hes_a[0],
                    he2: t.hes_a[1],
                },
                Tol::witness(),
            )
        });
    }

    /// One construction: digon pillow + strut + self-loop face. With
    /// `with_failures`, four failing calls (each a different
    /// precondition) are interleaved between the successful ones.
    fn build_with_optional_failures(
        body: &mut Body<f64>,
        with_failures: bool,
    ) -> (MvfsCreated, MevCreated, MefCreated, MevCreated, MefCreated) {
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        if with_failures {
            // Stale loop key.
            let err = body
                .mev_line(
                    MevSite::Lone {
                        r#loop: LoopKey::default(),
                    },
                    p(9.0),
                    Tol::witness(),
                )
                .unwrap_err();
            assert_eq!(
                err,
                EulerOpError::Argument(BadArgument::Stale {
                    role: "loop",
                    key: EntityId::Loop(LoopKey::default()),
                })
            );
        }
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p(1.0),
                Tol::witness(),
            )
            .unwrap();
        if with_failures {
            // Fan halves starting at different vertices.
            let err = body
                .mev_line(
                    MevSite::Fan {
                        he1: seg.he_plus,
                        he2: seg.he_minus,
                    },
                    p(9.0),
                    Tol::witness(),
                )
                .unwrap_err();
            assert!(matches!(err, EulerOpError::FanStartMismatch { .. }));
        }
        let split = body
            .mef_chord(
                MefSite::Chords {
                    he1: seg.he_plus,
                    he2: seg.he_minus,
                },
                Tol::witness(),
            )
            .unwrap();
        if with_failures {
            // Lone site on a loop that is a cycle now.
            let err = body
                .mef_chord(
                    MefSite::Lone {
                        r#loop: seed.r#loop,
                    },
                    Tol::witness(),
                )
                .unwrap_err();
            assert!(matches!(err, EulerOpError::LoopNotEmpty { .. }));
        }
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: seg.he_minus,
                    he2: seg.he_minus,
                },
                p(2.0),
                Tol::witness(),
            )
            .unwrap();
        if with_failures {
            // Chords across the two digon loops.
            let err = body
                .mef_chord(
                    MefSite::Chords {
                        he1: seg.he_plus,
                        he2: split.he_plus,
                    },
                    Tol::witness(),
                )
                .unwrap_err();
            assert!(matches!(err, EulerOpError::NotSameLoop { .. }));
        }
        let circ = body
            .mef_chord(
                MefSite::Chords {
                    he1: strut.he_minus,
                    he2: strut.he_minus,
                },
                Tol::witness(),
            )
            .unwrap();
        assert_eq!(validate(body), Ok(()));
        (seed, seg, split, strut, circ)
    }

    #[test]
    fn failed_ops_leave_the_key_sequence_pure() {
        // The error half of D9's lineage-replay contract: a failing
        // operator consumes NO key slots, so a construction interleaved
        // with failing calls mints the exact key sequence of the same
        // construction without them — and the final bodies are deeply
        // identical (every arena entry, every payload, every provenance
        // record), not merely equal in counts.
        let mut with_errs = Body::<f64>::new();
        let mut without_errs = Body::<f64>::new();
        let created_a = build_with_optional_failures(&mut with_errs, true);
        let created_b = build_with_optional_failures(&mut without_errs, false);
        assert_eq!(created_a, created_b);
        assert_eq!(deep_snapshot(&with_errs), deep_snapshot(&without_errs));
    }

    /// Display smoke test, one sample per [`EulerOpError`] variant,
    /// over the crate's shared sample array
    /// ([`every_euler_op_error_once`], which carries the coverage and
    /// discriminant-order assertions this row used to keep).
    #[test]
    fn every_error_displays() {
        for error in every_euler_op_error_once() {
            assert!(
                !error.render(geom_brep::recourse::Reading::Build).is_empty(),
                "{error:?}"
            );
        }
    }

    /// **No refusal names a defect** (D2 row 4): a torn body panics
    /// rather than refuse, so no variant claims a kernel defect, but for
    /// a stored row's definite incidence miss read at a build, which D3
    /// makes the kernel's (pinned last); and a
    /// caller's bad [`EulerOpError::Argument`] states the fact and
    /// claims neither a recourse nor a defect. `PcurveMint` answers by
    /// its payload and `Argument` by its [`BadArgument`], so each side
    /// the shared array does not hold is sampled beside it.
    #[test]
    fn no_refusal_names_a_defect() {
        use crate::pcurves::SiteRowRefusal;
        let pcurve_mint = |refusal| EulerOpError::PcurveMint {
            face: FaceKey::default(),
            refusal,
        };
        let mut arguments = 0;
        for error in every_euler_op_error_once().into_iter().chain([
            pcurve_mint(SiteRowRefusal::KeysOnly),
            EulerOpError::Argument(BadArgument::StaleGeometry {
                role: "surface",
                key: GeomRef::Point(PointKey::default()),
            }),
            EulerOpError::Argument(BadArgument::NotMates {
                he1: HalfEdgeKey::default(),
                he2: HalfEdgeKey::default(),
            }),
        ]) {
            let text = error.render(geom_brep::recourse::Reading::Build);
            assert!(
                !text.contains("kernel defect") && !text.contains("malformed"),
                "{text}"
            );
            if let EulerOpError::Argument(_) = error {
                arguments += 1;
                assert!(!text.contains("torn"), "{text}");
                assert_eq!(test_utils::refusal::recourse_markers(&text), 0, "{text}");
            }
        }
        assert_eq!(arguments, 3, "the argument samples this row reads");
        // The one exception (D3, D4 ¶1 (iv)): a definite incidence miss
        // read at a build is a contradiction the kernel built, so its
        // split names the defect, where the in-band twin in the array ends
        // in the geometry's lever.
        let split = EulerOpError::PcurveSplit {
            edge: EdgeKey::default(),
            half_edge: HalfEdgeKey::default(),
            error: geom_brep::PcurveCertifyError::Incidence(
                geom_brep::IncidenceRefusal::off_chart(
                    geom::SurfaceKind::Torus,
                    geom::CurveKind::Spiric,
                    "the spiric lies on neither its own torus nor that torus's mirror",
                    None,
                ),
            ),
        };
        assert!(
            split
                .render(geom_brep::recourse::Reading::Build)
                .contains("kernel defect"),
            "{split_at}",
            split_at = split.render(geom_brep::recourse::Reading::Build)
        );
    }

    /// **`split_edge`'s interiority arms tell one story** (D4 ¶1 (iv)),
    /// each on a real raise: the crossing within the zero band of an
    /// end, the one outside the edge, and the one in the band. All three
    /// end in the one lever every splitting door has, and none offers a
    /// declaration. The band-decided arms (the zero one and the
    /// undecided one) of this decision, which passes on a positive
    /// margin, offer the tolerance their margin gives; the sign-certain
    /// arm offers none.
    #[test]
    fn split_param_arms_tell_one_story() {
        use geom_brep::recourse::{Classified, Refused};
        const LEVER: &str =
            "Recourse: move the geometry so the crossing lands clearly away from the edge's ends";
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).unwrap();
        let raise = |t: f64| {
            let cube = crate::test_support_fixtures::declined_cube::<f64>(tol);
            let mut body = cube.body;
            body.split_edge(cube.mevs[0].edge, t, tol).unwrap_err()
        };
        let offered = |text: &str| {
            text.split_once(
                ", or, if this distance from the edge's end is intended, tighten \
                             the tolerance below ",
            )
            .map(|(_, v)| v.strip_suffix(" m").unwrap().parse::<f64>().unwrap())
        };
        let value = |m: geom_core::MarginDiag| {
            m.diagnostic_f64_for_error_text()
                .value()
                .expect("a point margin")
        };
        let zero = raise(0.5 * band.zero());
        let outside = raise(1.5);
        let undecided = raise((band.zero() + band.escalate()) * 0.5);
        let want = match (&zero, &outside, &undecided) {
            (
                EulerOpError::SplitParamNotInterior {
                    verdict: Refused::Zero(Classified { margin: z, .. }),
                    ..
                },
                EulerOpError::SplitParamNotInterior {
                    verdict: Refused::Negative { .. },
                    ..
                },
                EulerOpError::SplitParamEscalated { diag, .. },
            ) => [
                band.offer_deciding(value(*z)),
                None,
                band.offer_deciding(value(diag.margin)),
            ],
            other => panic!("a zero-band, an outside and an in-band split: {other:?}"),
        };
        let zero_text = zero.render(geom_brep::recourse::Reading::Build);
        let printed = zero_text
            .split_once("not shown strictly inside its edge (margin ")
            .and_then(|(_, rest)| rest.split_once(" m from an end)"))
            .map(|(v, _)| v.parse::<f64>().unwrap());
        let EulerOpError::SplitParamNotInterior { verdict, .. } = &zero else {
            panic!("the zero-band split: {zero:?}");
        };
        assert_eq!(
            printed,
            Some(value(verdict.margin())),
            "the zero arm states its margin and claims no size: {zero_text}"
        );
        for (err, want) in [zero, outside, undecided].iter().zip(want) {
            let text = err.render(geom_brep::recourse::Reading::Build);
            assert!(
                text.contains(LEVER) && !text.contains("declare"),
                "the one lever, and no declaration: {text}"
            );
            assert_eq!(
                offered(&text),
                want,
                "the tolerance its arm gives, above EPS_MIN: {text}"
            );
        }
    }

    #[test]
    fn mef_panics_on_a_run_walked_through_another_loop() {
        // The anchor probe's first `mef` counterexample
        // (`review_d18::kill_anchors_on_torn_bodies`: the strut cube,
        // seed 26, two `next` tears): the walk from `he1` is diverted
        // through another loop and back, so the run `[he1 .. he2)`
        // carries that loop's anchor into the new loop. Unchecked, that
        // loop is left anchored in another, and the split returns `Ok`.
        let mut body = crate::fixtures::ops_strut_cube(Tol::witness()).body;
        let halves: Vec<HalfEdgeKey> = body.half_edges().map(|(k, _)| k).collect();
        body.get_half_edge_mut(halves[14]).unwrap().next = halves[25];
        body.get_half_edge_mut(halves[24]).unwrap().next = halves[13];
        let (he1, he2) = (halves[4], halves[13]);
        let loop_key = body.get_half_edge(he1).unwrap().parent_loop;
        let walk = body.loop_cycle(he1).unwrap();
        let run = &walk[..walk.iter().position(|&x| x == he2).unwrap()];
        assert!(
            body.loops().any(|(l, data)| {
                l != loop_key
                    && matches!(data.boundary, LoopBoundary::Cycle { first } if run.contains(&first))
            }),
            "the run takes another loop's anchor"
        );
        let member = format!("walked as a member of loop {loop_key:?}'s cycle, does not claim it");
        assert_torn_op_panics("mef chords", &mut body, &[&member, ROW_FOUR], |b| {
            b.mef_chord(MefSite::Chords { he1, he2 }, Tol::witness())
        });
    }

    #[test]
    fn mef_chord_panics_in_mefs_own_order() {
        // Two faults at once, after the review's two-fault probe: the
        // diverted run above, and `start(he1)` removed, which `mef`
        // reads after the walk. The sugar derives its chord inside
        // `mef`'s plan, so it panics where `mef` does.
        let mut body = crate::fixtures::ops_strut_cube(Tol::witness()).body;
        let halves: Vec<HalfEdgeKey> = body.half_edges().map(|(k, _)| k).collect();
        body.get_half_edge_mut(halves[14]).unwrap().next = halves[25];
        body.get_half_edge_mut(halves[24]).unwrap().next = halves[13];
        let (he1, he2) = (halves[4], halves[13]);
        let loop_key = body.get_half_edge(he1).unwrap().parent_loop;
        let start = body.get_half_edge(he1).unwrap().start;
        let mut body = body
            .with_entity_removed_for_tests(EntityId::Vertex(start))
            .unwrap();
        let site = MefSite::Chords { he1, he2 };
        let member = format!("walked as a member of loop {loop_key:?}'s cycle, does not claim it");
        let premise = &[member.as_str(), ROW_FOUR];
        let spec = EdgeCurveSpec::line_between(p(0.0), p(1.0));
        assert_torn_op_panics("mef", &mut body.clone(), premise, |b| {
            b.mef(site, spec, FaceSurface::Inherit, Tol::witness())
        });
        assert_torn_op_panics("mef_chord", &mut body, premise, |b| {
            b.mef_chord(site, Tol::witness())
        });
    }
}

/// **Every naming relation the validator's tier-1 reference passes
/// check, and what a kill that removes the named record does about it.**
///
/// The relations are DERIVED from `validate.rs`: every
/// `ValidationError::Dangling*` or `ValidationError::Stale*` that
/// `tier1` constructs is one relation, keyed by the variant and the
/// kinds its fields wrap (`EntityId::Face(..)` reads `Face`), or by its
/// field names where it wraps none. `RELATIONS` gives each one a
/// disposition: the helper whose scan reads the naming field when a
/// kill removes the record it names, checked against that helper's
/// body — a proof that refuses before the kill, or, for the null-face
/// records a kill, or a move of a loop off its face, maintains rather
/// than refuses over, the drop in its mutation phase. A relation
/// `tier1` gains, or a variant of either
/// prefix the enum gains that `tier1` does not construct and
/// `NOT_BODY_RELATIONS` does not place, reds here until it is given
/// one.
///
/// What this cannot see: a relation the validator checks without a
/// `Dangling*` or `Stale*` variant, and a second field of one kind pair
/// checked at a site the key already names (a face's `outer` and
/// `rings` are one site, so one key; its reads name both fields).
/// Whether each kill calls the helper is the operators' rows' to show,
/// not this one's.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod removal_census {
    use std::collections::BTreeSet;
    use test_utils::source::{
        ItemBody, balanced_end, code_only, ident, item_body, top_level_split,
    };

    const VALIDATE: &str = include_str!("validate.rs");
    const HELPER_SOURCES: [&str; 2] = [include_str!("euler.rs"), include_str!("body.rs")];

    /// What a kill does about a relation's naming field.
    enum Disposition {
        /// The helper whose scan reads the field, and the code
        /// fragments its body reads it through.
        Read(&'static str, &'static [&'static str]),
    }
    use Disposition::Read;

    /// One disposition per relation `tier1` checks, in its pass order.
    const RELATIONS: [(&str, Disposition); 20] = [
        (
            "DanglingTopology: Solid -> Shell",
            Read("require_shell_unnamed", &["data.shells.contains"]),
        ),
        (
            "DanglingTopology: Shell -> Face",
            Read("require_face_unnamed", &["data.faces.contains"]),
        ),
        (
            "DanglingTopology: Shell -> Solid",
            Read("require_solid_unnamed", &["data.solid =="]),
        ),
        (
            "DanglingGeometry: Face -> Surface",
            Read("remove_surface_if_orphaned", &["face.surface =="]),
        ),
        (
            "DanglingTopology: Face -> Loop",
            Read("require_loop_unlisted", &["data.holds_loop("]),
        ),
        (
            "DanglingTopology: Face -> Shell",
            Read("require_shell_unnamed", &["data.shell =="]),
        ),
        (
            "DanglingTopology: Loop -> Vertex",
            Read("empty_at_besides", &["data.boundary =="]),
        ),
        (
            "DanglingTopology: Loop -> HalfEdge",
            Read(
                "require_killed_halves_unnamed",
                &["LoopBoundary::Cycle { first } if killed(first)"],
            ),
        ),
        (
            "DanglingTopology: Loop -> Face",
            Read("require_face_unnamed", &["data.face =="]),
        ),
        (
            "DanglingTopology: HalfEdge -> Edge",
            Read("require_edge_unnamed", &["data.edge =="]),
        ),
        (
            "DanglingTopology: HalfEdge -> Vertex",
            Read("starts_at_besides", &["data.start =="]),
        ),
        (
            "DanglingTopology: HalfEdge -> Loop",
            Read("require_run_of", &["data.parent_loop =="]),
        ),
        (
            "DanglingTopology: HalfEdge -> HalfEdge",
            Read("require_killed_halves_unnamed", &[".links_of(h, data)"]),
        ),
        (
            "DanglingTopology: Edge -> HalfEdge",
            Read(
                "require_killed_halves_unnamed",
                &["data.he_plus, data.he_minus"],
            ),
        ),
        (
            "DanglingGeometry: Edge -> Curve",
            Read("remove_curve_if_orphaned", &["edge.curve =="]),
        ),
        (
            "DanglingDescription: Curve -> Surface",
            Read("remove_surface_if_orphaned", &["Named::of(curve).keys()"]),
        ),
        (
            "DanglingGeometry: Vertex -> Point",
            Read("remove_point_if_orphaned", &["vertex.point =="]),
        ),
        (
            "DanglingTopology: Vertex -> HalfEdge",
            Read("require_killed_halves_unnamed", &["data.emanating"]),
        ),
        (
            "StaleNullFaceLoop: face, named_loop",
            Read("drop_null_face_records_naming", &["pair.loops().contains"]),
        ),
        (
            "StaleNullFaceOwnership: face, named_loop",
            Read("drop_null_face_records_naming", &["pair.loops().contains"]),
        ),
    ];

    /// Variants of either prefix that name no record of a `Body`, so no
    /// kill can leave one naming a record it removes.
    const NOT_BODY_RELATIONS: [(&str, &str); 1] = [(
        "StaleContactDeclaration",
        "tier 3': a contact declaration is the caller's, not the body's",
    )];

    fn is_reference_variant(name: &str) -> bool {
        name.starts_with("Dangling") || name.starts_with("Stale")
    }

    /// The body of the one item whose head `head` names, in `code`.
    fn body_of<'a>(code: &'a str, head: &str) -> &'a str {
        let mut found = code
            .match_indices(head)
            .map(|(at, _)| match item_body(code, at) {
                ItemBody::Body(range) => &code[range],
                other => panic!("`{head}` has a body, not {other:?}"),
            });
        let body = found
            .next()
            .unwrap_or_else(|| panic!("`{head}` is in the source"));
        assert!(found.next().is_none(), "`{head}` is one item");
        body
    }

    /// Every `Dangling*` / `Stale*` construction in `tier1`: its
    /// variant, and its key.
    fn tier1_relations() -> Vec<(String, String)> {
        let code = code_only(VALIDATE);
        let tier1 = body_of(&code, "fn tier1<");
        let mut out = Vec::new();
        for (at, needle) in tier1.match_indices("ValidationError::") {
            let name = ident(tier1, at + needle.len());
            if !is_reference_variant(name) {
                continue;
            }
            let after = at + needle.len() + name.len();
            let open = after + tier1[after..].find('{').expect("a struct variant");
            assert!(
                tier1[after..open].trim().is_empty(),
                "`{name}` is constructed with its fields"
            );
            let close = balanced_end(tier1, open).expect("the fields close");
            let fields = &tier1[open + 1..close];
            let mut kinds: Vec<(usize, &str)> = ["EntityId::", "GeomRef::"]
                .iter()
                .flat_map(|wrap| {
                    fields
                        .match_indices(wrap)
                        .map(move |(k, _)| (k, ident(fields, k + wrap.len())))
                })
                .collect();
            kinds.sort_unstable();
            let key = if kinds.is_empty() {
                top_level_split(fields, ',')
                    .into_iter()
                    .map(|range| fields[range].trim())
                    .filter(|field| !field.is_empty())
                    .map(|field| ident(field, 0))
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                kinds
                    .iter()
                    .map(|&(_, kind)| kind)
                    .collect::<Vec<_>>()
                    .join(" -> ")
            };
            out.push((name.to_string(), format!("{name}: {key}")));
        }
        out
    }

    /// The enum's `Dangling*` / `Stale*` variants.
    fn reference_variants() -> BTreeSet<String> {
        let code = code_only(VALIDATE);
        let body = body_of(&code, "pub enum ValidationError ");
        let inner = &body[1..body.len() - 1];
        top_level_split(inner, ',')
            .into_iter()
            .map(|range| {
                let mut item = inner[range].trim_start();
                while item.starts_with("#[") {
                    let end = balanced_end(item, 1).expect("an attribute closes");
                    item = item[end + 1..].trim_start();
                }
                ident(item, 0).to_string()
            })
            .filter(|name| is_reference_variant(name))
            .collect()
    }

    #[test]
    fn every_relation_validate_checks_is_read_by_a_kill_helper() {
        let found = tier1_relations();
        let keys: Vec<&str> = found.iter().map(|(_, key)| key.as_str()).collect();
        let listed: Vec<&str> = RELATIONS.iter().map(|&(key, _)| key).collect();
        assert_eq!(
            keys, listed,
            "the relations `tier1` checks, in pass order, against `RELATIONS`: a relation \
             it gained is owed a disposition here"
        );
        let constructed: BTreeSet<String> = found.into_iter().map(|(name, _)| name).collect();
        let placed: BTreeSet<String> = NOT_BODY_RELATIONS
            .iter()
            .map(|&(name, _)| name.to_string())
            .collect();
        assert!(
            constructed.is_disjoint(&placed),
            "a variant `tier1` constructs is a body relation: {constructed:?} / {placed:?}"
        );
        assert_eq!(
            reference_variants(),
            &constructed | &placed,
            "every `Dangling*` / `Stale*` variant is a relation `tier1` checks or is placed \
             in `NOT_BODY_RELATIONS`"
        );
        let helpers: Vec<String> = HELPER_SOURCES.iter().map(|s| code_only(s)).collect();
        for (key, Read(helper, reads)) in &RELATIONS {
            let head = format!("fn {helper}(");
            let sources: Vec<&String> =
                helpers.iter().filter(|code| code.contains(&head)).collect();
            let [source] = sources[..] else {
                panic!("`{key}`: `{helper}` is defined once among the helper sources");
            };
            let body = body_of(source, &head);
            for read in *reads {
                assert!(body.contains(read), "`{key}`: `{helper}` reads `{read}`");
            }
        }
    }
}

/// A [`FaceSurface::New`] surface's slot, after the plan phase refused
/// an approximating one ([`Body::resolve_face_surface`]).
pub(crate) fn plain_resolved<T: Real>(surface: Surface<T>) -> SurfaceSlot<T> {
    match SurfaceSlot::plain(surface) {
        Ok(slot) => slot,
        Err(crate::UncertifiedApprox) => {
            unreachable!("the plan phase refuses an approximating `FaceSurface::New`")
        }
    }
}
