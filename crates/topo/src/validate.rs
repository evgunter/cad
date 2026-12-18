//! The validation harness: [`validate`] (tier 1), [`validate_closed`]
//! (tier 2), [`validate_geometric`] (tier 3 — M2 PR 3),
//! [`validate_pseudomanifold`] (tier 3′ — tier 3 plus the coincidence
//! census over a body's resolved contact records, the door a boolean
//! result and a STEP import are gated through), and [`ValidationError`].
//!
//! Each certifying tier has a **certificate form** beside it —
//! [`validate_geometric_certificate`] and
//! [`validate_pseudomanifold_certificate`], each with its `_structural`
//! twin (the door roster below counts them) — which runs the same pass
//! and returns the [`crate::SignCertificate`] check 7 decided on instead
//! of dropping it; a `_structural` form holds no quadrature lane, and its
//! check 7 is the closed form's. Every tier-3 door makes check 7 the same way
//! (`plus_v_by_sign`, measured through the lane it holds and certified
//! through the scalar's own): one walk per SOLID, check
//! 7's subject, each stopped at the round where that solid's sign is
//! certain, assembled into one body certificate over the face arena —
//! one read of each face, whatever the solid count. A caller that wants
//! the number continues the certificate
//! ([`crate::SignCertificate::measure`]) and pays only the
//! rounds the check did not. The `()`-returning doors above ARE those
//! calls with the value mapped away.
//!
//! # The two validity tiers (ratified via the M1-PLAN conversation)
//!
//! **Tier 1 — "euler-valid"** ([`validate`]): the referential and
//! combinatorial soundness of the arena store, checkable without any
//! geometry evaluation. Tier 1 accepts every Euler-reachable state,
//! construction scaffolding included (empty loops, struts, self-loop
//! edges, laminae): those are mandatory intermediates, and each Euler
//! operator debug-asserts tier 1 as its postcondition (D1).
//! Watertightness in the half-edge representation is *structural* and
//! therefore tier 1: every edge has exactly two antiparallel half-edges
//! (passes 3–4) and every vertex orbit is a single cycle (pass 6).
//!
//! **Tier 2 — "closed solid"** ([`validate_closed`]): tier 1 plus the
//! at-rest bans on construction scaffolding — no empty loops
//! ([`ValidationError::ScaffoldingEmptyLoop`]), no valence-1 vertices
//! (struts, [`ValidationError::ScaffoldingStrutVertex`]) but a wrap
//! edge's tip ([`wrap_tips`]), every
//! shell's incidence complex connected (c = 1,
//! [`ValidationError::ShellDisconnected`]), and — since M3 PR 1 — no
//! null entities ([`ValidationError::NullEdgeAtRest`] /
//! [`ValidationError::NullFaceAtRest`]; see `crate::null`). A solid
//! may hold **multiple shells** (M3 multi-shell results — voids,
//! disjoint unions); tier 2 constrains each shell, never the count.
//! Finished bodies must pass
//! tier 2; tier-1-only states are visible solely inside operation
//! sequences. Two deliberate boundaries of the tier:
//!
//! - **Laminae are NOT banned.** Two faces glued along their entire
//!   shared boundary is exactly the incidence structure of a legitimate
//!   two-hemisphere ball, so a zero-volume lamina is a *geometric*
//!   defect — killed at the M2+ geometric tier by the material
//!   wedge-angle predicate (D4 ¶3), never by a topological rule here.
//! - **c = 1 is not implied by the other two bans.** Promoting a
//!   detached cycle ring (`mfkrh` on a ring that never plugged a
//!   handle) disconnects the shell's surface with no empty loops and no
//!   struts anywhere — the PR 4 finding — so the connectivity ban is
//!   its own rule.
//!
//! # The tier-1 check set (each check names its error variants):
//!
//! 1. **Reference resolution.** Every topology key held by an entity
//!    resolves in its arena ([`ValidationError::DanglingTopology`]), and
//!    every geometry key resolves — a face's surface, an edge's curve, a
//!    vertex's point ([`ValidationError::DanglingGeometry`]).
//! 2. **Half-edge chain coherence.** `next`/`prev` are mutual inverses
//!    ([`ValidationError::NextPrevMismatch`]); every
//!    [`LoopBoundary::Cycle`] closes within the arena bound
//!    ([`ValidationError::LoopCycleOverrun`]); every half-edge reached
//!    by a loop's cycle points back to that loop
//!    ([`ValidationError::ParentLoopMismatch`]); every half-edge is
//!    reached by its own parent's cycle
//!    ([`ValidationError::UnreachableHalfEdge`] — also fired when the
//!    claimed parent is an `Empty` loop, which reaches nothing).
//! 3. **Edge ↔ half-edge bijection.** An edge's halves are distinct
//!    ([`ValidationError::EdgeHalvesIdentical`]), both point back via
//!    `.edge` ([`ValidationError::EdgeSlotBackpointerMismatch`]), and
//!    every half-edge is claimed by exactly one edge slot overall
//!    ([`ValidationError::HalfEdgeUnclaimed`] /
//!    [`ValidationError::HalfEdgeMultiplyClaimed`]).
//! 4. **Antiparallelism.** The two halves traverse the edge in opposite
//!    directions: `end(he_plus) = start(he_minus)` and vice versa
//!    ([`ValidationError::EdgeNotAntiparallel`]).
//! 5. **Vertex anchoring.** `emanating = Some(he)` ⇒ `he` starts at the
//!    vertex ([`ValidationError::EmanatingStartMismatch`]) and the
//!    vertex is no empty loop's lone vertex
//!    ([`ValidationError::EmptyLoopVertexWithEmanating`]);
//!    `emanating = None` ⇒ no half-edge starts at the vertex
//!    ([`ValidationError::LoneVertexWithIncidence`]) and the vertex is
//!    the lone vertex of *exactly one* empty loop — zero is
//!    [`ValidationError::OrphanEntity`], two or more is
//!    [`ValidationError::MultiplyOwned`]. (This restates M0's
//!    orphan-vertex rule in half-edge terms: every vertex is anchored by
//!    incident half-edges XOR by one empty loop.)
//! 6. **Vertex-orbit closure (manifoldness).** The bounded orbit walk
//!    from `emanating` returns to its start
//!    ([`ValidationError::VertexOrbitOverrun`] on non-closure) and
//!    visits exactly the half-edges starting at the vertex — no foreign
//!    members ([`ValidationError::OrbitForeignMember`]), no split orbits
//!    ([`ValidationError::SplitVertexOrbit`], the classic non-manifold
//!    "bowtie" catch).
//! 7. **Ownership and back-pointers.** `outer ∉ rings`
//!    ([`ValidationError::OuterListedAsRing`]); every shell, face, and
//!    loop is owned exactly once by its parent kind, counting
//!    multiplicity (zero is [`ValidationError::OrphanEntity`], two or
//!    more [`ValidationError::MultiplyOwned`] — duplicate rings surface
//!    here); the upward back-pointers `loop.face`, `face.shell`,
//!    `shell.solid` match the actual owner
//!    ([`ValidationError::BackPointerMismatch`]).
//! 8. **Orphan geometry.** Every point, curve, and surface is referenced
//!    by at least one entity ([`ValidationError::OrphanGeometry`]) — an
//!    **error**, not a warning: bodies are values built by operators,
//!    and nothing should leak.
//! 9. **Arity floors.** Every solid has at least one shell
//!    ([`ValidationError::SolidWithoutShells`]) and every shell at least
//!    one face ([`ValidationError::ShellWithoutFaces`]). These are
//!    defined by the operator set (the M0 deferral, now discharged):
//!    `mvfs` births solid + shell + face together and `kvfs` retires
//!    them together — no operator ever strands a bare solid or shell.
//!    (Face ≥ 1 loop and the loop shapes are already structural:
//!    `Face::outer` is non-optional and [`LoopBoundary`] is total.)
//! 10. **Shell-partition/edge-adjacency coherence.** For every edge, the
//!     faces of its two halves' loops belong to the same shell
//!     ([`ValidationError::EdgeAcrossShells`]). No Euler operator crosses
//!     shells, so a violation is operator-unreachable — a tier-1
//!     invariant (the gap named by the PR 1 review: the ownership tree
//!     alone never compares an edge's two shells).
//! 11. **Per-shell component count** — it reports nothing of its own.
//!     Per shell, the incidence complex is partitioned into connected
//!     components: a face glues all its loops (outer and rings), and a
//!     cycle loop glues across each edge via mate. Tier 2 reads the
//!     count (c = 1 per shell). Checks 1–7 and 10 make every component
//!     a closed, connected, orientable surface, so the component-aware
//!     Euler–Poincaré identity `v − e + f − r = 2(1 − g)` with `g ≥ 0`
//!     holds per component as a theorem of the checklist, and no check
//!     repeats it (`[topology.tiers]`). The validator keeps this walk
//!     of its own on purpose — a shipped re-derivation (D2) of the
//!     partition `movefac` and the operators compute — rather than
//!     reading theirs.
//! 12. **Bidirectional D5 provenance.** Every live entity in all seven
//!     topology arenas has a provenance record
//!     ([`ValidationError::MissingProvenance`]), and every provenance
//!     entry's key resolves to a live entity
//!     ([`ValidationError::LeakedProvenance`] — the `SecondaryMap` leak
//!     a kill-side operator would cause by removing an entity without
//!     its record).
//! 13. **Null-entity referential coherence (M3 PR 1).** A null-scaffold
//!     curve entry is referenced by at most one edge
//!     ([`ValidationError::NullScaffoldShared`]), a null-face record
//!     never outlives its face
//!     ([`ValidationError::LeakedNullFaceRecord`]), and every loop key
//!     a record names resolves
//!     ([`ValidationError::StaleNullFaceLoop`]) and is its face's
//!     outer loop or one of its rings
//!     ([`ValidationError::StaleNullFaceOwnership`]). Deliberately
//!     minimal — which role each loop plays is the surgery ops'
//!     contract, and tier 2 bans null entities at rest outright (see
//!     `crate::null`).
//!
//! The harness is deliberately a plain function plus an error enum,
//! **not a trait**: there is exactly one notion of body validity per
//! milestone, and speculative abstraction would only blur it.
//!
//! # Tier 3 — "geometric" ([`validate_geometric`], M2 PR 3)
//!
//! Tier 2 plus the geometric re-checks at rest: D4 ¶2 residual
//! certification (every edge carrier re-certified against its
//! intensional description and endpoints), planar-face plane-equation
//! residuals, description-adjacency coherence, the dihedral
//! classification pass (the material wedge-angle predicate's first
//! arrival: every edge classifies definitely — corner or smooth seam,
//! never sliver) with its prefer-intrinsic enforcement
//! (definitely-transverse edges must carry `Intersection` — D2,
//! ratified 2026-07-19), and planar-boundary containment (edge carrier
//! samples against adjacent planar faces' planes — M2 PR 3 fix
//! pass). The full
//! check list, gate, and the honest not-yet-checked list live on
//! [`validate_geometric`].
//!
//! **The tier is two functions.** Ten of its twelve checks are answerable
//! by any deciding scalar; the +V global orientation invariant (check 7)
//! reads a volume enclosure, and shell winding (check 10) reads each
//! shell's role off the same kind of sign — deciding either through the
//! certified quadrature is an act of certification rather than a
//! measurement. So [`validate_geometric`] is a private structural phase
//! (checks 1–6, 8, 9, 11 and 12) followed by the certified checks 7 and 10,
//! carrying the union of their bounds — a scalar without certification rights cannot
//! write the composed call at all.
//!
//! **Its `_structural` twin holds no quadrature lane, and still makes
//! check 7.** [`validate_geometric_structural`] runs the whole battery at
//! every scalar with a bracket and makes check 7 where every door makes
//! it (`plus_v_by_sign`), measured with no lane — the closed form, which
//! computes a signed volume at any scalar with a zero pad and refuses
//! typed ([`ValidationError::VolumeUncomputable`]) on a face that needed
//! the quadrature — and its sign certified through the scalar's own
//! interval re-derivation, as at every door. So an inverted planar body is refused `NegativeVolume` by
//! both doors, at `f64` and at a dual alike; what the twin gives up is
//! the quadrature's REACH, never the verdict on a body the closed form
//! computes. That is what `_structural` means at every door that carries
//! it — the door holding no quadrature lane, check 7 measured through
//! the closed form — and the roster below is where the doors are counted.
//!
//! # The door roster
//!
//! Every public at-rest door is one of three passes × a set of forms.
//! A form is a suffix, and the suffixes compose in one order —
//! `_certificate`, then `_structural`:
//!
//! - **`_certificate`** returns the [`crate::SignCertificate`] check 7
//!   decided on instead of `()`.
//! - **`_structural`** holds no quadrature lane (H5 ruling 3): check 7
//!   measured through the closed form, and at tier 3′ no chart-region door in the
//!   census. Check 2 is the scalar's at every door: each edge certified
//!   again through [`geom_brep::EdgeCurve::reattach`], every check at
//!   a certifying scalar (its locus read by its support) and nothing at
//!   a dual. Every door without it
//!   has a twin with it. At tier 3 the twin also GATES check 7
//!   differently: it runs the battery in one call, so check 7 waits on
//!   checks 1–6 only, where the composed door's `?` makes it wait on the
//!   whole structural phase, checks 8 and 9 included — the gate the
//!   tier-3′ and marks passes have always had.
//!
//! The table between the `door-roster` markers IS the roster — the one
//! spelling of it. The census `door_roster_is_the_exported_set` derives
//! the door set from its cells (a cell `✓ + _structural` is the column's
//! door and its twin, `—` is a hole with its reason below) and holds it
//! against the file's `pub fn`s and the crate root's re-exports, failing
//! on a door either side lacks.
//!
//! <!-- door-roster:begin -->
//! | pass | plain | `_certificate` |
//! |---|---|---|
//! | `validate_geometric` | ✓ + `_structural` | ✓ + `_structural` |
//! | `validate_pseudomanifold` | ✓ + `_structural` | ✓ + `_structural` |
//! | `contact_marks` | ✓ + `_structural` | — (a) |
//! <!-- door-roster:end -->
//!
//! (a) The marks pass's product is the marks channel; the certificate
//! its check 7 decides on has no consumer there, and the two passes
//! that return one are the doors a caller wanting it takes. No
//! `contact_marks*` door has a production caller at all today — its
//! callers are this crate's tests and probes.
//!
//! **Two doors sit beside the table rather than in it**, the pair
//! [`AtRestBody`] carries: its construction at the certifying scalars'
//! finish ([`crate::finish`](fn@crate::finish)), which is [`validate_geometric`] keeping
//! its verdict with the body, and
//! [`AtRestBody::validate_pseudomanifold`], the tier-3′ pass over that
//! body, which runs the census and reads the battery's half off the
//! kept verdict. They are methods of the verdict and not forms of a
//! pass, since the verdict is their subject. Neither has a `_structural`
//! twin: both are bounded on the certification right, the verdict is
//! only minted by the composed certified door, and a scalar without the
//! right keeps no verdict to read.
//!
//! [`validate`] and [`validate_closed`] (tiers 1 and 2) take no form:
//! they certify nothing and read no declaration. Neither does
//! [`geometric`], which is no pass: it is tier 3's local battery with
//! check 7 not made, handing back what the battery decided per entity
//! ([`crate::Geometric`]) on a body that is not finished. It decides no
//! sign, so it has no certificate, and it holds no certified lane, so
//! there is no second form of it to twin. The measurement doors
//! with the same `_structural` meaning ([`crate::mass_properties_structural`],
//! [`crate::classify_shells_structural`]) live in `props`, outside this
//! roster.
//!
//! **What check 7 costs, and what it cannot refuse.** Deciding a sign
//! is cheaper than measuring a volume, and the tier pays only the
//! former: the certified quadrature is refined round by round until
//! the body's volume ENCLOSURE excludes zero, and stops there. So a
//! valid solid cannot fail check 7 on quadrature budget while its
//! sign is definite — the refusal that used to arrive when a fitted
//! rational wall could not reach the REPORTING target `1024·ε` is a
//! refusal of the caller who asks for the number, not of the body.
//! Check 7 still refuses `VolumeUncomputable` where the quadrature
//! produces no enclosure at all (an unsupported chart, a poisoned
//! bracket, a degenerate face, an escalated funnel decision) and where
//! the sign is still indefinite when the schedule runs out. The
//! number, when a caller wants it, is
//! [`validate_geometric_certificate`]'s continuation.
//!
//! **What it costs is not "less", and here is the bound.** The check
//! reads EVERY face at every round until the sign settles, because a
//! sum needs every term; the measurement door reads faces in arena
//! order and stops at the first one whose lane refuses. So on a body
//! whose sign settles early the check pays a fraction of the
//! measurement, and on a body with a refusing face it can pay MORE:
//! the measurement stops at the first refusing face, and the check
//! reads every face until its sign settles. The honest bound is the
//! lanes' own: at worst every face's rounds to its floor or its
//! question's budget.
//!
//! **Gating and then measuring costs more than measuring**, and that
//! is worth knowing before a caller reaches for the continuation as a
//! saving. The continuation runs no round twice: it resumes only the
//! faces still short of the target, each from the round after its last.
//! The pair is not the measurement, though. The sign walk refines every
//! face its lane can refine while the sign straddles, a face that has
//! already met the target included, so the gate can run rounds the
//! measurement never does, and the continued number then keeps those
//! faces' narrower enclosures: never wider than the measurement's, face
//! by face, and in its bits only where no face was taken past the
//! target. And each entry into
//! a face's lane re-derives that face's per-round-independent SETUP
//! (the derivative grids, the block hulls), so the pair runs 1.3–1.8× one
//! measurement's wall time on the bodies measured. Reusing a face's
//! setup across windows is `work/perf/`'s
//! `quadrature-setup-is-re-derived-per-round-window`.
//!
//! **Tier 3′ pays the same**: [`validate_pseudomanifold`] and
//! [`contact_marks`] make check 7 through `plus_v_by_sign` too, with the
//! certified quadrature at SIGN level (their `_structural` twins through
//! the closed form alone), so a body one tier admits on a definite sign
//! the other does not refuse on quadrature budget at the same lane.
//!
//! # All failures, not the first
//!
//! [`validate`] collects **every** failure before returning: a validator
//! that stops at the first defect is a bad debugging tool, and fail-loud
//! (D4) means report everything. The `Err` vector is never empty.
//!
//! # Cascade discipline
//!
//! One defect must not drown the report in echoes, so downstream checks
//! are *gated* on their prerequisites, and every gate is chosen so that
//! skipping is only possible when an earlier pass already reported the
//! cause: a walk that hits a stale link or a broken mate stays silent
//! (pass 1/3 reported it); reachability is only judged against loops
//! whose cycle closed; antiparallelism needs both halves distinct and
//! both ends derivable; orbit checks need a resolving `emanating` that
//! starts at its vertex; back-pointer comparisons need an unambiguous
//! (exactly-one) owner and a resolving stored key; the edge-adjacency
//! comparison (pass 10) derives each half's shell through the
//! *ownership partition* — never the stored back-pointers, whose
//! defects are pass 7's report — and needs both ownership steps
//! unambiguous. Pass 11 (the component count) reads a structurally
//! coherent complex, so it has one coarse gate: it runs only when passes
//! 1–7 reported nothing — any earlier structural defect voids the count
//! and already carries its own report (passes 8–10 do not gate it:
//! orphan geometry and arity floors cannot move the count, and a
//! cross-shell edge is exactly what the per-shell count must still be
//! computed *through* — the walk keeps to the shell, so a shell left in
//! pieces beside a cross-shell edge is still reported disconnected).
//! Tier 2's connectivity check reads pass 11's count, so it shares
//! that gate. Its other
//! two scans are ungated — the empty-loop scan reads single loops, but
//! the strut scan is an AGGREGATE (it counts resolving `start`
//! references over the half-edge arena), so on a corrupt in-crate body
//! a pass-1 dangling `start` deflates its true vertex's derived valence
//! and can echo as a spurious `ScaffoldingStrutVertex` alongside the
//! pass-1 report. Accepted and pinned (see the promoted PR 5 review
//! probe): such bodies are unreachable through the public API, whose
//! every product is tier-1-valid, and gating the aggregate would cost
//! genuine strut reports on bodies with unrelated defects. Genuinely
//! independent facts still report independently — a corruption that
//! breaks two invariants yields two errors.
//!
//! # Deterministic report order (D9)
//!
//! Errors arrive in a fixed, documented order — twelve tier-1 passes,
//! each walking its arenas in slot-index order, checking an entity's
//! references in field-declaration order:
//!
//! 1. reference resolution, walking solids → shells → faces → loops →
//!    half-edges → edges → vertices;
//! 2. chain coherence: next/prev inverses (half-edges), then cycle walks
//!    (loops; members in walk order), then unreachable half-edges
//!    (half-edges);
//! 3. bijection: per-edge checks (halves identical, then plus/minus
//!    back-pointers), then per-half-edge claim counts;
//! 4. antiparallelism, sweeping edges;
//! 5. vertex anchoring, sweeping vertices;
//! 6. orbit closure, sweeping vertices (foreign members in walk order);
//! 7. ownership/back-pointers: outer-vs-rings (faces), then shells,
//!    faces, loops;
//! 8. orphan geometry, sweeping points → curves → surfaces;
//! 9. arity floors, sweeping solids then shells;
//! 10. edge-adjacency shell coherence, sweeping edges;
//! 11. the component count, which reports nothing (tier 2 reads it in
//!     shell-arena order);
//! 12. provenance: missing records (entities in arena order, kinds in
//!     the pass-1 order solids → … → vertices), then leaked records
//!     (`SecondaryMap` entries in slot order, same kind order).
//!
//! [`validate_closed`] appends the tier-2 failures after all tier-1
//! errors, in this order: empty loops (loop-arena order), valence-1
//! vertices (vertex-arena order), disconnected shells (shell-arena
//! order), null edges at rest (edge-arena order), null-face records at
//! rest (record slot order) — the last two added at M3 PR 1 (null
//! entities are surgery transients, banned at rest by name like the
//! other scaffolding shapes).

pub(crate) use crate::rows::WedgeNames;
use core::fmt;
use geom_core::UnitVec3;
use std::borrow::Cow;

use geom::Surface;

use geom_brep::recourse::{
    Reading, Refused, RefusedArm, RefusedSide, SizedDecision, SizedPass, Standing,
};
use geom_brep::{CertCheck, CertifyError, SideLength};
use geom_core::ladder::{Aborts, Refusal};
use geom_core::one_line::on_one_line;
use geom_core::tolerance::SESSION_BOX_EXTENT;
use geom_core::{Band, BandError, Decide, Indeterminate, Margin, NOT_YET_ENDING, Real, Sign, Tol};
use slotmap::{Key, SecondaryMap};

use crate::attach::Named;
use crate::body::{Body, Walk};
use crate::chart_region::ChartRegionError;
use crate::contact::{ContactPair, ContactRefusal};
use crate::contain::ContainError;
use crate::face_normal::plane_outward_normal;
use crate::geometry::CurveKey;
use crate::null::CurveGeom;

use crate::entity::{
    EdgeKey, EntityId, FaceKey, GeomRef, HalfEdgeKey, LoopBoundary, LoopKey, ShellKey, SolidKey,
    VertexKey,
};

/// The key to [`Body::orbit_walk_reading_no_start`]. Its field is
/// private to this module, so only the validator (and this module's
/// tests) can take the walk that does not prove its members' start.
#[derive(Clone, Copy)]
pub(crate) struct ValidatorSeal(());

/// [`Body::vertex_orbit`] over [`Body::orbit_walk_reading_no_start`]:
/// for a torn fixture that shows the walk its tear closes.
#[cfg(test)]
pub(crate) fn vertex_orbit_reading_no_start<T: Real>(
    body: &Body<T>,
    he: HalfEdgeKey,
) -> Option<Vec<HalfEdgeKey>> {
    match body.orbit_walk_reading_no_start(he, ValidatorSeal(())) {
        Walk::Closed(members) => Some(members),
        Walk::Broken { .. } | Walk::Overrun => None,
    }
}

/// Whether an undecided reading lies inside the band: a point margin,
/// or an enclosure wholly inside one sliver band.
/// One home: [`geom_core::ladder::in_band`].
pub(crate) fn in_band(diag: &geom_core::Indeterminate) -> bool {
    geom_core::ladder::in_band(diag)
}

/// The crate's plain classification door (the `geom-brep` pattern):
/// delegates to the unified recorder funnel
/// [`geom_core::k_stats::decide`] (M2 PR 7), which names the predicate
/// for the margin-telemetry recorder, classifies through the
/// sanctioned [`Decide`] door, and tags any escalation. A decision
/// whose margin is kept (a contact's, recorded as a coincidence) goes
/// to the same funnel's `decide_reported` or `decide_magnitude_reported`,
/// which classify and record exactly as this does.
pub(crate) fn decide<T: Decide, A: geom_core::MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Sign, Indeterminate> {
    geom_core::k_stats::decide(name, margin, band)
}

/// Whether `margin` (metres) is definitely positive on `name` — a
/// [`decide`] whose every other outcome, an escalation included, is
/// read as "not definitely positive" by a caller with a fallback.
pub(crate) fn definitely_positive<T: Decide>(name: &'static str, margin: T, band: Band) -> bool {
    matches!(decide(name, Margin::of(margin), band), Ok(Sign::Positive))
}

/// [`decide`] gated on a definitely positive margin
/// ([`geom_core::k_stats::decide_positive`]): the rejection is the
/// funnel's escalation, on the frame's log.
pub(crate) fn decide_positive<T: Decide, A: geom_core::MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(), Indeterminate> {
    geom_core::k_stats::decide_positive(name, margin, band)
}

/// **Whether a reading's own rounding leaves an in-band reading the
/// input's**: the rounding decided Zero under `name` in the band one
/// K-step finer ([`Band::a_step_finer`]), so it lies within an `ε/K`
/// share of the band. This is an amplification
/// share, kept until `work/oneround/site-rounding-charges-owed-a-re-posing.md`
/// re-poses the readings that need it: a reading whose chain amplifies
/// its rounding past the run's admission rule (a section carrier stored
/// far from its arc) is typed as the
/// input's, with its lever, only where this admits it; past it, no lever
/// is offered. A reading whose rounding is a short chain on in-box
/// coordinates (a line chord's residual,
/// `merge_faces::edge_on_faces_reading`) is covered by the admission rule
/// (`geom_core::tolerance::admissible`), and asks nothing here.
///
/// # Errors
///
/// The rounding, as the finer band read it, where it is past that share.
pub(crate) fn resolved_as<T: Decide>(
    name: &'static str,
    rounding: T,
    band: Band,
) -> Result<(), geom_core::MarginDiag> {
    match decide_reported(name, Margin::of(rounding), band.a_step_finer()) {
        Ok(geom_core::Decided {
            sign: Sign::Zero, ..
        }) => Ok(()),
        Ok(geom_core::Decided { margin, .. }) | Err(Indeterminate { margin, .. }) => Err(margin),
    }
}

/// [`decide`], keeping the reporting margin for a sized decision's
/// refusal ([`geom_core::k_stats::decide_reported`]).
pub(crate) fn decide_reported<T: Decide>(
    name: &'static str,
    margin: Margin<T>,
    band: Band,
) -> Result<geom_core::Decided, Indeterminate> {
    geom_core::k_stats::decide_reported(name, margin, band)
}

/// `x`, a dimensionless reading, levered at `lever`: decided through the
/// both-bounds door ([`geom_brep::decide_at_lever`]), once where the
/// lever is exact, else at both its bounds.
///
/// # Errors
///
/// As [`geom_brep::decide_at_lever`].
pub(crate) fn decide_levered<T: Decide>(
    names: (&'static str, &'static str),
    x: T,
    lever: geom_brep::LeverBounds<T>,
    band: Band,
) -> Result<Sign, Indeterminate> {
    geom_brep::decide_at_lever(names, lever, |arm| Margin::levered(x, arm), band).map(|d| d.sign)
}

/// [`decide`] gated on a nonzero margin, for a side read off a sign
/// that has no side at zero
/// ([`geom_core::k_stats::decide_nonzero`]): the refusal is on the
/// frame's escalation log beside the verdict.
pub(crate) fn decide_nonzero<T: Decide>(
    name: &'static str,
    margin: Margin<T>,
    band: Band,
) -> Result<geom_core::NonzeroSign, Indeterminate> {
    geom_core::k_stats::decide_nonzero(name, margin, band)
}

/// **What a [`ValidationError::CensusUndecidable`] leaves open**: whether
/// the two solids it names may interpenetrate, or only one face pair's
/// own reading in band. `census_uncleared_solids` reads it: the first leaves
/// the two solids uncleared, the second does not.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph as its home). A Rust
/// caller can already name and match this type — `pncad` re-exports
/// `topo` whole — and the Python door already says the arm
/// (`census_undecidable`) and carries the sentence, which says whether
/// the pair read in band. Publishing the name owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell a pair hiding no
/// overlap (move one face clear of the band) from a pair the census
/// cannot clear (the solids may overlap)** without reading the sentence.
/// When the façade carries the reason, delete this paragraph and the
/// disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undecidable {
    /// The census cannot clear the two of interpenetrating past the
    /// band: a pair it cannot examine, a crossing or a touch it could
    /// not read, a containment its material test could not answer.
    MayOverlap,
    /// Two planar faces of different solids whose carriers, or whose
    /// lying flush, read within the band, and which hide no overlap
    /// thicker than the band: the pair's one could-not-look finding
    /// (`[assertions]`). An opposed pair: its two materials lie on
    /// either side, so any overlap it hides is thinner than the band,
    /// which the representation cannot tell from contact. An aligned
    /// pair has both materials behind both faces, so it is this only
    /// where the two share no area thicker than the band. It is no
    /// evidence the two solids interpenetrate.
    ThinInBand,
}

/// **What a census refusal is ABOUT** — the whole of the subject the
/// refusing arm was examining.
///
/// INVARIANT: an arm whose subject is a candidate CONTACT names both
/// faces. The census decides a face PAIR, never a face, so a refusal
/// that named one half of a pair would let a consumer resolve it
/// against a declaration the census never examined, and which half it
/// named would be the arena's ordering rather than the arm's
/// question. A consumer therefore matches the pair, and the answer is
/// the same in either order.
#[derive(Clone, Copy, Debug, Eq)]
pub enum CensusSubject {
    /// One entity, and the arm's subject is that entity alone.
    Entity(EntityId),
    /// The candidate face pair, in the arm's own order. Unordered as
    /// a subject: `(a, b)` and `(b, a)` name one candidate, and
    /// [`PartialEq`] below is what makes that true rather than
    /// aspirational.
    FacePair(FaceKey, FaceKey),
}

// The unordered-pair invariant, WRITTEN rather than derived. A derived
// `PartialEq` is structural, so `FacePair(a, b) != FacePair(b, a)` —
// which is the arena's ordering deciding an equality question the
// subject does not have, exactly the defect the variant exists to
// close. The order is kept in the value (the arm's own, and what
// `Debug` prints) and dropped from the comparison; every equivalence
// law holds, since unordered-pair equality is the quotient of a
// structural one.
impl PartialEq for CensusSubject {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Entity(x), Self::Entity(y)) => x == y,
            (Self::FacePair(a, b), Self::FacePair(c, d)) => (a, b) == (c, d) || (a, b) == (d, c),
            // The mismatches spelled over the whole vocabulary rather
            // than swept up by a catch-all, so a variant added above
            // must be given its own arm (E0004) instead of silently
            // comparing unequal to itself, which would break the
            // reflexivity `Eq` below promises.
            (Self::Entity(_), Self::FacePair(..)) | (Self::FacePair(..), Self::Entity(_)) => false,
        }
    }
}

// One register, as the message had before the subject was widened, and
// as `CensusUndecidable`'s pair message already reads: every entity
// through [`EntityId`]'s own `Display`, never a `Debug` key beside a
// rendered one.
impl core::fmt::Display for CensusSubject {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Entity(e) => write!(f, "{e}"),
            Self::FacePair(a, b) => {
                write!(
                    f,
                    "the pair {} / {}",
                    EntityId::Face(*a),
                    EntityId::Face(*b)
                )
            }
        }
    }
}

/// **Why the census did not read a curved edge**, typed: the reason
/// [`CensusUnsupportedCause::CurvedEdge`] carries, and an edge tangent's
/// at a touch ([`crate::link::TouchUnread::EdgeTangent`]). Its sentence,
/// recourse and standing are its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EdgeTangentUnread {
    /// The edge carries no certified curve. A limit.
    #[default]
    NoCurve,
    /// The edge's speed bound meters no reach over its span. A limit.
    NoReach,
    /// The edge's least speed meters no length over its span. A limit.
    NoLength,
    /// A spline edge's piece walk could not run, standing as the walk's
    /// refusal does ([`geom::PieceWalkRefusal::refusal`]).
    Unwalked(geom::PieceWalkRefusal),
}

use geom_core::ladder::Ending;

impl EdgeTangentUnread {
    /// What this reason is to a ladder, as each variant's docs state it.
    /// It never refuses the whole query.
    #[must_use]
    pub const fn refusal(self) -> geom_core::ladder::Refusal {
        match self {
            Self::NoCurve | Self::NoReach | Self::NoLength => geom_core::ladder::Refusal::Limit,
            Self::Unwalked(why) => why.refusal(),
        }
    }

    /// The one sentence this reason is rendered by.
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::NoCurve => "a curved edge with no certified curve",
            Self::NoReach => "a curved edge whose speed bound meters no reach over its span",
            Self::NoLength => "a curved edge whose least speed meters no length over its span",
            Self::Unwalked(why) => why.sentence(),
        }
    }

    /// **A touch point's sentence for this reason**
    /// ([`crate::link::TouchUnread::EdgeTangent`]): the touch, and its
    /// standing's ending ([`Self::recourse`]), "for this shape" after a
    /// reading not built yet.
    pub(crate) fn touch_sentence(self) -> &'static str {
        macro_rules! touch {
            ($ending:expr) => {
                concat!(
                    "a curved edge meets the point, and the check could not read its \
                     direction there. ",
                    $ending
                )
            };
        }
        match self.recourse() {
            Ending::NotYet => touch!(concat!(geom_core::not_yet_ending!(), " for this shape")),
            Ending::KernelLimit => touch!(geom_core::kernel_limit_recourse!()),
            Ending::Move => touch!(geom_core::move_recourse!()),
            Ending::Sized(_) => unreachable!("a curved edge's reason carries no margin to size"),
        }
    }

    /// **The cross-solid backstop's sentence for this reason**: the
    /// touch, its standing's ending ([`Self::recourse`], "for this shape"
    /// after a reading not built yet), then the distance that clears the
    /// pair.
    pub(crate) fn backstop_sentence(self) -> &'static str {
        macro_rules! backstop {
            ($ending:expr) => {
                concat!(
                    "they touch on a curved edge whose direction there the check could not \
                     read, so it cannot tell whether they overlap. ",
                    $ending,
                    "; otherwise ",
                    crate::census::until_apart!()
                )
            };
        }
        match self.recourse() {
            Ending::NotYet => backstop!(concat!(geom_core::not_yet_ending!(), " for this shape")),
            Ending::KernelLimit => backstop!(geom_core::kernel_limit_recourse!()),
            Ending::Move => backstop!(geom_core::move_recourse!()),
            Ending::Sized(_) => unreachable!("a curved edge's reason carries no margin to size"),
        }
    }

    /// The recourse its rendering ends with: its standing's
    /// ([`geom_core::ladder::Refusal::recourse`]).
    #[must_use]
    pub const fn recourse(self) -> geom_core::ladder::Ending {
        self.refusal().recourse()
    }
}

/// **WHY a census decline declined** — the refusing lane's own typed
/// refusal, carried instead of discarded.
///
/// [`ValidationError::CensusUnsupported`] is raised by several
/// lanes, one arm each, and until this was carried they all arrived at
/// a consumer as one sentence about an uncertifiable inventory. That
/// sentence is not always the true cause: a chart-region
/// [`WitnessSegmentCapExceeded`](ChartRegionError::WitnessSegmentCapExceeded)
/// or [`WitnessCellCapExceeded`](ChartRegionError::WitnessCellCapExceeded)
/// decline means the interior-witness SEARCH STOPPED on a pair whose
/// overlap may be fat and perfectly decidable, and its recourse is to
/// simplify the trims — not to declare the geometry or separate it.
/// A refusal whose stated cause is not its real one sends the reader
/// to the wrong repair.
///
/// **This is a cause, not a classification.** It does not partition
/// the refusals into "the geometry cannot be decided" and "the
/// schedule stopped", because that partition is not clean:
/// [`MissingCache`](ChartRegionError::MissingCache) is a fact about
/// the BODY (complete its rows: finish it),
/// [`Corrupt`](ChartRegionError::Corrupt) is a kernel-invariant
/// violation, and [`RayExhausted`](ChartRegionError::RayExhausted) is
/// named for exhaustion and is not one.
///
/// **That last reading is the load-bearing one, so it is argued from
/// the BAND and not from the schedule's length.** It would prove
/// nothing to say the ray schedule is fixed while the witness budget
/// is a cap: a seventeenth direction is available in exactly the
/// sense a larger budget is. What separates them is what the spent
/// work MEASURED. `RayExhausted` fires when every direction tried
/// grazed — a vertex within the band's zero of its ray line, or a
/// crossing at the point — for a point the pre-pass placed off the
/// boundary: sixteen spread directions each grazing is a fact about
/// where the point sits among the boundary's vertices, not about the
/// directions that read it (a direction read IN band sets that ray
/// aside, and is the refusal, [`Escalated`](ChartRegionError::Escalated),
/// only where no direction answers). A graze carries no margin to size
/// a tolerance by; moving the point changes the answer.
/// The witness caps are the opposite. The segment cap
/// ([`WitnessSegmentCapExceeded`](ChartRegionError::WitnessSegmentCapExceeded))
/// stops the arrangement being BUILT, so nothing was measured at all;
/// the cell cap
/// ([`WitnessCellCapExceeded`](ChartRegionError::WitnessCellCapExceeded))
/// stops the walk with cells unprobed, and a probe that failed to
/// certify measured nothing against the overlap. Either way the work
/// declined would have returned a definite answer on a fat overlap.
/// One says the geometry is undecidable here; the other says nobody
/// finished looking.
///
/// Carrying the arm itself says all of that and pre-judges none of
/// it.
///
/// **NOT carried to the façade's curated list, and that is a
/// decision rather than an omission** (`scripts/payload-rung-sweep.py`
/// names this rung; the disposition table cites this paragraph as its
/// home). A Rust caller can already name and match this type —
/// `pncad` re-exports `topo` whole — so what the prelude list would
/// add is two things it does not yet have: the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude`
/// extended to cover a new published payload, and a Python word
/// beside `subject_kind` so the binding's callers branch on the cause
/// instead of reading it out of a sentence. Both are the façade
/// crate's to write, and publishing the name without them is what a
/// review refused: it would add two subjects to the rule that makes
/// prelude payloads matchable and no row to check them.
///
/// **The falsifier is a Python caller who must tell a stopped search
/// from a thin overlap.** Today that caller gets the whole of the
/// lane's sentence on the message and no word to match — strictly
/// more than it had, and less than a Rust caller gets. When the
/// façade carries the cause, delete this paragraph and the
/// disposition row with it.
///
/// It carries no bearing on what the editor's at-rest check reports: a
/// decline is the census neither certifying nor contradicting a
/// declaration whichever lane declined, so this widens what the refusal
/// SAYS and moves no finding.
#[derive(Clone, Debug, PartialEq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(
        name(CensusUnsupportedCauseKind),
        vis(pub(crate)),
        derive(strum::EnumIter)
    )
)]
pub enum CensusUnsupportedCause {
    /// The chart-region overlap lane refused typed: its own arm,
    /// whole, with the quantities it metred.
    ///
    /// [`ChartRegionError::Escalated`] does not reach here: both
    /// census matches route an escalation to
    /// [`ValidationError::CensusEscalated`], a different refusal with
    /// a different recourse. The type admits it anyway, because
    /// excluding it costs a second chart-region enum whose only
    /// content is that routing — a type to carry one fact the
    /// matches already carry.
    ChartRegion(ChartRegionError),
    /// The contact-pair certifier refused typed, whole.
    ///
    /// The refusal is carried rather than reduced to its `what`, for
    /// the reason the chart arm is carried rather than reduced: an
    /// enum that exists to stop refusals being flattened must not
    /// itself be where one lane's refusal is flattened. Its `Display`
    /// is what renders here, so `contact.rs`'s composition holds —
    /// including the part that matters most,
    /// [`ContactRefusal::NotCertifiable`] carrying NO recourse on
    /// purpose: a declaration cannot move a configuration inside the
    /// certifiable set, so the declare-or-separate menu is a false
    /// lead there and the `what` is the only honest steering.
    ///
    /// Only `NotCertifiable` reaches this arm today — the census
    /// sends `Escalated` to [`ValidationError::CensusEscalated`] — and
    /// the type is not
    /// narrowed to say so, for the same reason [`Self::ChartRegion`]
    /// admits `Escalated`.
    ContactLane(ContactRefusal),
    /// A curved edge the census reads did not read, for its typed reason,
    /// whole: it renders by the reason's sentence and recourse.
    CurvedEdge(EdgeTangentUnread),
    /// The meeting reading of two edges the census reads did not run to
    /// an answer, for its typed reason, whole
    /// ([`geom_brep::curve_pair::MeetUnread`]): it renders by the
    /// reason's sentence and recourse.
    Meeting(geom_brep::curve_pair::MeetUnread),
    /// The census's face-bounding sweep could not bound the face at
    /// all: it has no boundary vertex, because its outer loop is
    /// empty or its boundary does not resolve. Nothing about the
    /// face's CARRIER refused here, so the inventory sentence the
    /// other two arms compose would name the wrong thing entirely.
    FaceUnboundable,
    /// The point-in-face door refused typed: its own arm, whole.
    ///
    /// **Carried because the alternative was a FABRICATED margin.**
    /// The census asks [`contfp`](crate::contain::contfp) whether a
    /// vertex, an edge midpoint or a crossing point lies inside a
    /// planar face. Three of that door's arms carry no measured
    /// quantity at all — an edge the walk could not cross within the
    /// point's reach, an exhausted parity schedule, unwalkable topology — and
    /// the census used to answer all three with
    /// [`ValidationError::CensusEscalated`] over an
    /// [`Indeterminate`] it MINTED: predicate `pm_census_containment`,
    /// margin [`MarginKind::Invalid`](geom_core::MarginKind::Invalid).
    /// That reads as "a named predicate was posed and came back
    /// poisoned", which is a claim about a measurement that never
    /// happened, in the one field a reader uses to judge how close the
    /// call was. No predicate of that name decides anything (the
    /// dimension audit lists it among the names that never reach the
    /// funnel); it was a tag standing in for a cause.
    ///
    /// [`ContainError::Escalated`] does not reach here, for the reason
    /// [`Self::ChartRegion`] gives: that arm carries a margin a
    /// predicate really metred, so it routes to
    /// [`ValidationError::CensusEscalated`] with its own diagnostic
    /// and nothing is invented. The type admits it anyway rather than
    /// buying a second containment enum to say so.
    ///
    /// **The three are not one class and are not made one here.** An
    /// unexpressible arc loop is an inventory fact about the MODEL, an
    /// exhausted schedule is a verdict that the point sits within ε of
    /// the boundary, and unwalkable topology is a kernel-invariant
    /// violation; they want three different repairs and each says so
    /// in its own `Display`. What is true of all three — and false of
    /// `Escalated` — is only that nothing metred a margin, which is
    /// exactly why none of them may carry one.
    Containment(ContainError),
}

// Each arm renders the refusing LANE's own sentence, through
// `Display` and never `Debug` — the S6 bug one variant over was a
// `{:?}` that dropped a carrier's recourse entirely.
//
// The carrier owns the recourse, and two of the three say so
// differently. `ChartRegionError` claims every arm names one, and
// `chart_region.rs`'s `every_chart_region_arm_names_a_recourse` is
// what makes that claim hold rather than aspire — eight arms had none
// until this variant stopped the census papering over it.
// `ContactRefusal::NotCertifiable` carries none ON PURPOSE, ratified
// in `contact.rs`: a declaration cannot move a configuration inside
// the certifiable set, so the declare-or-separate menu is a false
// lead and `what` is the only honest steering. The arm that used to
// append that menu to every decline appended it there too.
impl CensusUnsupportedCause {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::ChartRegion(e) => write!(f, "{}", geom_brep::recourse::read_at(e, at)),
            Self::ContactLane(refusal) => write!(f, "{refusal}"),
            Self::CurvedEdge(why) => f.write_str(why.sentence()),
            Self::Meeting(why) => f.write_str(&meeting_words(*why)),
            // The containment door's reading, at a build, whichever door
            // reads the census.
            Self::Containment(e) => write!(
                f,
                "{}",
                // reads-at: build — the containment census's refusal, at the build that ran it
                geom_brep::recourse::read_at(e, geom_brep::recourse::at_build(at))
            ),
            Self::FaceUnboundable => write!(
                f,
                "the face has no boundary vertex (an empty outer loop, or a boundary \
                 reference that does not resolve), so its extent could not be read; \
                 repair the face's loop, then check again"
            ),
        }
    }
}

geom_brep::ended_by_write!(CensusUnsupportedCause);

/// **What check 7's readings found where none decided a solid's
/// orientation** ([`ValidationError::OrientationUndecided`]).
///
/// **NOT carried to the façade's curated list, and that is a
/// decision rather than an omission** (`scripts/payload-rung-sweep.py`
/// names this rung; the disposition table cites this paragraph as its
/// home). A Rust caller can already name and match this type —
/// `pncad` re-exports `topo` whole — and the Python door already says
/// which check refused (`orientation_undecided`) and carries the
/// reading's sentence, which names the pair, the volume's band or the
/// ray's fault. Publishing the name owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell an in-band pair
/// (move a face) from an undecided volume (remove the degenerate
/// geometry)** without reading the sentence. When the façade carries
/// the reading, delete this paragraph and the disposition row with it.
#[derive(Clone, Debug, PartialEq)]
pub enum OrientationUnread {
    /// A ray aimed at one of the solid's faces met two of them in band
    /// of each other, and no other aimed ray read the side.
    Pair(Box<crate::boolean::AimedPair>),
    /// No aimed ray read the side, and the certified enclosure of the
    /// solid's volume, taken about the solid, holds zero: its sign is
    /// read off that enclosure alone (D10), so this is the kernel's or
    /// the file's.
    Volume {
        /// The enclosure's reading (`V/A`) where one end escalated;
        /// `None` where the ends decided zero, or opposite signs.
        margin: Option<Indeterminate>,
        /// How many of its faces offered an aim: a planar face's point
        /// certified inside it, a point of a curved face's surface.
        aimed: usize,
        /// The aimed rays set aside, and why: a sharp corner, a crossing
        /// in band of a face's boundary, a graze, or a limit.
        set_aside: Vec<crate::side_reader::SetAside>,
    },
    /// An aimed ray's walk refused on a face that does not walk.
    Ray(crate::solid_contain::PointInSolidError),
}

/// **The tier-3 contact MARK** (OQ7's two-level shape, level (i);
/// M5 PR 9): the per-edge dihedral/jet verdict the tier-3 pass
/// derives, KEPT as a named recorded classification instead of
/// discarded — this is what stops the prefer-intrinsic preference
/// from drifting, at zero enforcement risk. Obtainable at rest
/// through [`contact_marks`]; the must-carry
/// ([`ValidationError::TangentNotIntrinsic`]) is level (ii) and
/// fires only on [`ContactMark::Tangent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactMark {
    /// Every interior sample definitely transverse (the
    /// `Intersection` regime).
    Transverse,
    /// Definitely tangent AND jet-determinate: every interior sample
    /// definitely smooth at first order, second-order separation
    /// (`tangent_second_order`) definitely positive — the surfaces
    /// determine the locus (`TangentIntersection`'s regime).
    Tangent,
    /// Definitely smooth at first order with a zero-side second-order
    /// margin at some sample: the surfaces UNDER-determine the locus
    /// (a G2 conventional join, a same-surface split) — exempt from
    /// the must-carry by this very verdict.
    SmoothUnderdetermined,
    /// A `Seam`-described edge — exempt by kind, as always.
    ///
    /// **Not [`geom_brep::WedgeVerdict::Seam`]**, which check 4 maps
    /// onto these marks and means something else entirely:
    /// that one is the material VERDICT wedge π (the two faces
    /// continue one another), while this one is a statement about the
    /// edge's DESCRIPTION (a chart seam), and an exemption rather than
    /// a verdict. Both names are load-bearing in their own
    /// vocabularies — the ruling calls wedge π the seam, and chart
    /// seams have been `Seam` since M2 — so neither is renamed; the
    /// hazard is called out instead, here and there.
    Seam,
    /// No definite whole-edge verdict: mixed samples, or an
    /// escalation already reported as its own error.
    Unmarked,
}

/// A structural or geometric defect found by the validators. Closed
/// enum, D3 style: each tier's PRs add variants as compiler-guided
/// extensions.
///
/// **The obligation that closedness buys falls on the sites that
/// CLASSIFY**, and it is not stylistic. A match that maps this enum
/// onto a SMALLER vocabulary — a caller's verdict, a recourse, a tag —
/// must say what it does with each new failure kind, because a
/// wildcard there answers for the new kind silently and no existing
/// row can notice: the rows that exist exercise the variants the named
/// arms already handle.
///
/// A site that EXTRACTS carries no such obligation — a
/// `find_map`/`filter_map` picking one variant out and answering
/// `None` to the rest is asking a question, not giving an answer, and
/// its `_` arm IS the question.
///
/// (`Eq` dropped at M2 PR 3: the tier-3 variants carry margin
/// diagnostics with `f64` payloads.)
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
        name(ValidationErrorKind),
        vis(pub(crate)),
        derive(strum::EnumCount, strum::EnumIter)
    )
)]
pub enum ValidationError {
    /// The body reaches definitely past the session box
    /// (`session_box_point`, D4 ¶4): a point known to lie on it has a
    /// coordinate larger in magnitude than
    /// `geom_core::tolerance::SESSION_BOX_EXTENT`, which no coordinate of
    /// a model may exceed. Reported alone, before any of tier 3's checks
    /// runs; the box's own reads (each face's cover and its placed
    /// extremes) decide on the geometry first (`crate::session_box`).
    OutsideSessionBox {
        /// Each face of the box the points reach past, with the box's
        /// extent less their reach toward it.
        walls: crate::PastWalls,
    },
    /// A face's carrier stores a length past the run's rounding reach
    /// (`session_box_stored_reach`; the geom-core README, "Stored
    /// lengths"): a radius, or a stored point's distance from the box's
    /// centre, longer than any reading at this tolerance holds within its
    /// headroom. Asked where the session box is asked of the body, before
    /// its region is read (`crate::session_box`).
    PastRoundingReach {
        /// The face.
        face: FaceKey,
        /// The length, the reach less it, and the run's reach.
        past: geom_brep::session_box::PastReach,
    },
    /// The body's cover reaches definitely past the session box
    /// (`session_box_reach`) and no point known to lie on it does: the
    /// kernel's bound on its faces' regions is too loose to show the body
    /// in the box. A limit (`[failure.taxonomy]` row 2: a tighter bound
    /// is not built), not a finding that the body leaves the box. A body
    /// with a spindle or spline face can be past the box and refused so:
    /// the kernel reads no point on such a face
    /// (`cover::face_extreme_points`), so only its vertices and edges can
    /// show it past.
    /// Reported alone, as [`Self::OutsideSessionBox`] is.
    SessionBoxUnshown {
        /// Each face of the box the cover reaches past, with the box's
        /// extent less its reach toward it.
        walls: crate::PastWalls,
    },
    /// A face of the body has no cover, so the session box cannot bound
    /// its region, and no point known to lie on the body is past the box.
    /// One finding per such face, reported before any of tier 3's checks
    /// runs, the box's findings alone, as [`Self::OutsideSessionBox`]
    /// is. Its sentence and recourse are its cause's, read off the body
    /// ([`UncoveredCause`]): a surface not described yet, a description
    /// or a datum that describes no shape, a boundary edge or lone vertex
    /// with no cover, or no loop that bounds the face.
    SessionBoxUncovered {
        /// The face with no cover.
        face: FaceKey,
        /// The cover's own refusal ([`crate::cover::face_cover`]).
        why: crate::cover::FaceUncovered,
        /// Which of the body's data the refusal is, read off the face.
        cause: UncoveredCause,
    },
    /// Tier 3: the run's tolerance could not produce a valid
    /// classification band (absurd ε — see `Band::linear`). Reported
    /// alone; no geometric check can run without a band.
    Band {
        /// The band-construction failure.
        error: BandError,
    },
    /// An edge-curve *description* references a surface key that does
    /// not resolve — the geometry-to-geometry half of referential
    /// integrity (tier 1, pass 1; M2 PR 3: `Intersection`/`Seam`
    /// descriptions name surfaces by arena key).
    DanglingDescription {
        /// The curve whose description holds the dangling reference.
        from: GeomRef,
        /// The dangling surface reference.
        to: GeomRef,
    },
    /// Tier 3: a face's surface slot is pending
    /// ([`crate::SurfaceSlot::pending`]) at rest; a describing door
    /// (`Body::set_face_surface`) must give it a surface before rest.
    UncertifiableSurface {
        /// The face whose surface is pending.
        face: FaceKey,
    },
    /// Tier 3: a face's surface is a `Nurbs` net that is not finite
    /// ([`geom::NurbsSurface::is_finite`]) — a description that claims a
    /// locus and cannot evaluate one.
    PoisonedSurfaceDescription {
        /// The face whose surface net carries the poison.
        face: FaceKey,
    },
    /// Tier 3: a face's **approximating** surface failed to
    /// re-certify against its own stored description at rest.
    ///
    /// Raised where the slot's certificate is not read (O5: its support
    /// is not the face's surface, or it was classified at another
    /// target): the two-limb bound is derived again from the
    /// description and the fit, and classified against the **run's**
    /// ε_precision (O3's ratified claim is what tier 3 verifies). A fit that has
    /// drifted from what it claims to approximate — coarsened, edited,
    /// grafted onto another base — reports here, naming the limb that
    /// caught it, and so does one minted looser than the ε this run
    /// demands.
    ApproxCertification {
        /// The face whose approximating surface failed.
        face: FaceKey,
        /// The fit door's typed refusal.
        error: geom_brep::OffsetFitError,
    },
    /// Tier 3: a face carries an approximating surface and the pass
    /// was handed no re-derivation door.
    ///
    /// Where `Some` comes from, and what its absence means:
    /// [`crate::AtRestPolicy::offset_fit_lane`].
    ///
    /// Reported rather than skipped: a surface certificate is the one
    /// claim this kernel refuses to leave unchecked, and passing a
    /// face whose certificate nothing re-derived would make it exactly
    /// that.
    ApproxLaneUnsupported {
        /// The face whose approximating surface has no door.
        face: FaceKey,
        /// The scalar the check ran at ([`geom_core::Real::NAME`]).
        scalar: &'static str,
    },
    /// Tier 3: a spindle face is not shown clear of an apex of its sheet
    /// that is not one of its vertices: the walk of its loops through
    /// the sheet's chart did not read, or its loops did not flatten. A
    /// missing lane, not a defect: an apex the walk places inside the
    /// face, or one inside an edge, is
    /// [`ValidationError::ChartSingularityNotAVertex`].
    SheetApexReached {
        /// The face.
        face: FaceKey,
        /// The apex.
        point: geom_brep::chart_singularity::Singularity,
    },
    /// Tier 3: a face's analytic surface stores a datum that is not a
    /// finite number, or a direction (`normal`, `axis`, `u_ref`) that is
    /// the zero vector — a description that claims a locus and cannot
    /// evaluate one.
    ///
    /// **The analytic kinds' answer to `geom`'s totality-and-poison
    /// rule, and not [`ValidationError::PoisonedSurfaceDescription`]**:
    /// that variant is check 1's answer to a NET that is not finite
    /// and carries only the face, because a net's poison sits in no one named field. An
    /// analytic surface's datums are named fields, so this refusal
    /// names the one that failed, and the kind that carries it.
    ///
    /// `+∞` is refused here with NaN: a datum is a number the variant's
    /// formula reads, and an infinite radius or origin is no more a
    /// locus than a NaN one.
    PoisonedSurfaceDatum {
        /// The face whose surface stores the datum.
        face: FaceKey,
        /// The surface kind.
        kind: geom::SurfaceKind,
        /// The datum that describes no locus.
        datum: geom::SurfaceDatum,
    },
    /// Tier 3: an edge's carrier stores a datum that is not a finite
    /// number — a `Nurbs` carrier's control net included — or a
    /// direction (`dir`, `axis`, `u_ref`) that is the zero vector — the
    /// curve half of
    /// [`ValidationError::PoisonedSurfaceDatum`], read the same way and
    /// for the same reason.
    ///
    /// Named at check 1 rather than left to check 2's re-certification,
    /// because certification meters the carrier's residuals and not
    /// its datums: a circle whose `axis` is zero traces the diameter
    /// between two vertices and certifies against a chart description
    /// that the diameter lies in, and a residual refusal that does
    /// catch a poisoned datum names the edge and not the datum
    /// (`CertifyError` has no variant for one).
    PoisonedCurveDatum {
        /// The edge whose carrier stores the datum.
        edge: EdgeKey,
        /// The carrier kind.
        kind: geom::CurveKind,
        /// The datum that describes no locus.
        datum: geom::CurveDatum,
    },
    /// Tier 3: a face's `Nurbs` surface holds a crease in its knots — an
    /// interior run of multiplicity at least the degree
    /// ([`geom_core::spline::KnotStructure::crease_runs`]), across which
    /// the net has no derivative by its structure. Every face chart is
    /// C¹ by its knot structure strictly inside its cell (DESIGN
    /// `[topology]`): a construction puts an edge at such a knot, and an
    /// import splits the face there, so a chart that still holds one is
    /// refused. Read off the knot structure exactly, on no band. One
    /// finding per crease, `u` before `v`, ascending.
    CreasedSurface {
        /// The face whose surface holds the crease.
        face: FaceKey,
        /// The chart parameter whose knots hold it.
        axis: geom_brep::ChartAxis,
        /// The crease knot's value.
        knot: f64,
        /// Its multiplicity.
        multiplicity: usize,
        /// The degree in that parameter.
        degree: usize,
    },
    /// Tier 3: an edge's `Nurbs` carrier holds a crease in its knots —
    /// the curve half of [`ValidationError::CreasedSurface`], read the
    /// same way and for the same reason: an edge carrier is C¹ by its
    /// knot structure strictly inside its cell, and a vertex goes at
    /// such a knot. One finding per crease, ascending.
    CreasedCurve {
        /// The edge whose carrier holds the crease.
        edge: EdgeKey,
        /// The crease knot's value.
        knot: f64,
        /// Its multiplicity.
        multiplicity: usize,
        /// The carrier's degree.
        degree: usize,
    },
    /// Tier 3: an edge's carrier re-certification failed at rest — the
    /// stored cache no longer satisfies D4 ¶2's `residual ≤ ε` against
    /// its description and endpoints (or its certification is not
    /// runnable: unimplemented kinds, unresolved described surfaces).
    EdgeCertification {
        /// The edge whose certification failed.
        edge: EdgeKey,
        /// The re-certification failure.
        error: CertifyError,
    },
    /// Tier 3: an edge's description is incoherent with the faces it
    /// bounds (D2 adjacency coherence): a two-surface description's keys
    /// are not its two faces' surfaces, a chart image names neither, a
    /// wrap edge's two halves bound two faces, or an edge that is not a
    /// wrap edge has both halves on one face (D1: a wrap edge is where
    /// ONE face's chart closes on itself, and only a wrap edge is).
    DescriptionNotAdjacent {
        /// The edge whose description is incoherent with its faces.
        edge: EdgeKey,
    },
    /// Tier 3: a vertex of a planar face lies definitely off the face's
    /// stored plane, read by the mint's incidence decider
    /// ([`geom_brep::read_point_incidence`]); the stored plane is checked
    /// against its corners at rest (D4 ¶2), and a definite miss ends in
    /// the stored culprit ([`ValidationError::incidence_read`]).
    PlanarFaceResidual {
        /// The planar face.
        face: FaceKey,
        /// The off-plane vertex.
        vertex: VertexKey,
    },
    /// Tier 3: whether a planar face's vertex lies on its plane read in
    /// the band, or poisoned: escalate, never guess (D4 ¶3); a reading in
    /// band ends in the incidence lever, an unreadable one in the defect
    /// ending ([`ValidationError::incidence_read`]).
    PlanarFaceEscalated {
        /// The planar face.
        face: FaceKey,
        /// The vertex whose read landed in band.
        vertex: VertexKey,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// Tier 3: an edge bounding a **planar** face is read definitely off
    /// that face's plane, over the edge's span, by the mint's incidence
    /// decider ([`geom_brep::read_incidence`]) (M2 PR 3 fix pass, S3):
    /// the planar-face pass checks vertices, and this check gives the
    /// same teeth to the boundary *between* vertices — an honestly
    /// certified arc bulging off its face's plane is a face-boundary
    /// defect even though every vertex lies on it. (Curved-face boundary
    /// containment is not checked: [`validate_geometric`]'s
    /// not-yet-checked list, tracked at #638.)
    PlanarBoundaryResidual {
        /// The planar face whose boundary leaves its plane.
        face: FaceKey,
        /// The edge whose carrier is read off the plane.
        edge: EdgeKey,
    },
    /// Tier 3: a planar boundary's incidence read landed in band, or
    /// poisoned — the escalation counterpart of
    /// [`ValidationError::PlanarBoundaryResidual`].
    PlanarBoundaryEscalated {
        /// The planar face.
        face: FaceKey,
        /// The edge whose read landed in band.
        edge: EdgeKey,
        /// The read's diagnostic.
        cause: Indeterminate,
    },
    /// Tier 3: one of check 4's decisions at an edge could not be taken
    /// ([`WedgeCheck`] names which): the wedge between its two faces'
    /// tangent planes is in the sliver band or unclassifiable (poison at
    /// a surface singularity, an unimplemented kind); on a smooth edge,
    /// whether the faces separate at second order is in band; the
    /// faces' material pairing is in band, or decided zero over an arm
    /// too short to read a side; or the material sides the faces are
    /// on, or which end of the wedge they make, do not read consistently
    /// along the edge. Every edge must classify definitely, never sliver.
    SliverDihedral {
        /// The edge whose wedge cannot be classified definitely.
        edge: EdgeKey,
        /// The decision that could not be taken.
        check: WedgeCheck,
        /// The classifier's diagnostic (from the first failing interior
        /// sample).
        cause: Indeterminate,
    },
    /// Tier 3: a **definitely-transverse** edge carries a conventional
    /// description at rest — an `OnPair`, or a `Chart` that is not a
    /// wrap, declared or derived alike — the prefer-intrinsic rule with
    /// teeth (D2). The rule reads the description's form, not who
    /// stated the locus, and reads it at the ε the body was built at.
    /// Enforced only when the dihedral
    /// pass classified **every** interior sample definitely Transverse:
    /// definitely-smooth edges, a seam between two faces of one surface
    /// among them, keep their conventional descriptions (the D2
    /// conventional split). A wrap edge (one surface), an edge beside a
    /// `Nurbs` or `Approx` face (its wedge read, no selector demanded)
    /// and an escalated dihedral (which reports
    /// [`ValidationError::SliverDihedral`]) fall outside the rule. A
    /// sample set that is neither is [`ValidationError::MixedDihedral`].
    TransverseNotIntrinsic {
        /// The definitely-transverse edge.
        edge: EdgeKey,
    },
    /// Tier 3, check 4: an edge's two faces read definitely transverse
    /// at one interior station and definitely smooth at its neighbour,
    /// or a convex corner at one and a concave one at its neighbour (D2's
    /// mixed edge). The signed dihedral is continuous along the edge, so
    /// the two bracket an in-band point the schedule did not sample: the
    /// edge is certifiable as neither a corner nor a smooth join,
    /// whatever its description. Along a tangency, the stations' material
    /// pairings or ends can also differ ([`geom_brep::MixedStations`]),
    /// a material verdict the stations never established.
    MixedDihedral {
        /// The mixed edge.
        edge: EdgeKey,
        /// The two neighbouring stations that disagree.
        stations: geom_brep::MixedStations,
    },
    /// Tier 3, **the transience fence** (U2's Q2 as corrected by Ev
    /// 2026-08-27): a body at rest carries an edge still described by
    /// the SCAFFOLDING door — a sketch pushforward standing in for a
    /// description while the edge's surfaces do not exist yet.
    ///
    /// The door is legal and load-bearing: an Euler-op ring's null
    /// edges and a sweep's struts are certified before any surface
    /// they could be charted in exists. What makes it legal is that
    /// they are TRANSIENT. An edge that reaches a valid body has two
    /// faces, so it has a chart, so it can say where its locus lies —
    /// and a scaffold at rest says instead that a construction stopped
    /// half-way and nobody noticed. The fence is transience, not
    /// "pre-body": `MappedCurve` measurably reached rest through the
    /// boolean join's re-description lanes and the fillet's struts,
    /// which is exactly what "pre-body" failed to catch.
    ScaffoldAtRest {
        /// The edge still carrying a scaffolding description.
        edge: EdgeKey,
    },
    /// Tier 3, check 11 (`docs/DESIGN.md`, maximal edges; Ev's PR 4251
    /// ruling): a body at rest holds a **joinable vertex** — two edges
    /// meeting at it lie on one carrier and are one edge, read by the
    /// join's own predicate. Every finisher ends with the join, so a
    /// finished body holds none; one that does was finished by a door
    /// that skipped it, or was built by hand and is construction state.
    JoinableVertexAtRest {
        /// The vertex the join would take.
        vertex: VertexKey,
    },
    /// Tier 3, check 11's band arm (Ev's PR 4251 ruling, decision 2):
    /// whether a vertex is joinable reads in the sliver band, so the
    /// run's tolerance cannot tell it from a regular point. Refused at
    /// rest rather than exempt: the size is finer than the run, and a
    /// tighter tolerance decides it.
    JoinUndecidedAtRest {
        /// The join's undecided reading at the vertex.
        undecided: crate::boolean::JoinUndecided,
    },
    /// Tier 3, check 12 (`docs/DESIGN.md`, maximal faces; Ev's PR 7891
    /// ruling): a body at rest holds a **mergeable face pair** — two
    /// faces either side of an edge that [`crate::Body::merge_coplanar_faces`]
    /// would glue ([`crate::merge_faces::unmerged_pairs`]). Every door
    /// that can leave such a pair ends with that merge, so a finished
    /// body holds none.
    MergeableFacesAtRest {
        /// The edge the merge would kill.
        edge: EdgeKey,
        /// The faces either side of it.
        faces: [FaceKey; 2],
    },
    /// Tier 3, check 12's refusing arm: the merge cannot say whether the
    /// faces either side of an edge are one face (its test does not read
    /// the pair, or, for a curved pair its test continues, the merge
    /// refuses), carried as the merge's own refusal. Refused at rest
    /// rather than exempt, as check 11's band arm is.
    MergeUndecidedAtRest {
        /// The edge the pair meets at.
        edge: EdgeKey,
        /// The merge's refusal of the pair.
        refusal: Box<crate::merge_faces::MergeCoplanarError>,
    },
    /// Tier 3, the symmetric must-carry (OQ7's two-level shape, level
    /// (ii); M5 PR 9): a **jet-determinate tangency** — every interior
    /// sample definitely Smooth at first order AND the second-order
    /// separation (`tangent_second_order`, the relative transverse
    /// normal curvature at the folded lever arm) definitely positive
    /// at every sample — carries a conventional description (an
    /// `OnPair`, or a `Chart` that is not a wrap, declared or derived)
    /// at rest. The surfaces DETERMINE the locus, so the
    /// intrinsic `TangentIntersection` description must be stored
    /// (prefer-intrinsic, one differential order up).
    ///
    /// Exemptions are **by the predicate, never a list**: a G2
    /// conventional join's second-order margin is zero-side (the
    /// surfaces under-determine the locus — κ_rel exactly zero, e.g.
    /// any same-surface or same-value smooth split), so it never
    /// classifies jet-determinate; a wrap edge (one surface) and an edge
    /// beside a `Nurbs` or `Approx` face (its wedge read, no selector
    /// demanded) fall outside the rule; in-band
    /// second order escalates as
    /// [`ValidationError::SliverDihedral`] with the
    /// `tangent_second_order` cause (F6 — an osculating pair is a
    /// sliver at this ε), which exempts the edge here.
    /// Enforcement is scoped by
    /// [`geom_brep::tangent_certificate_lane`] — the ONE home of the
    /// jet certificate's per-class boundary (C12.1: `Line` carriers
    /// on `Plane`/`Cylinder`/`Sphere` pairs), so a tangency outside the
    /// lane is neither certifiable nor demanded. A triple inside it can
    /// still refuse its certificate: a torus's meridian against its band,
    /// which a construction states as a shared row instead.
    TangentNotIntrinsic {
        /// The jet-determinate tangent edge whose description is
        /// conventional.
        edge: EdgeKey,
    },
    /// Tier 3 (check 4, material arm): the edge's two faces have
    /// opposed material sides along a shared tangent plane — the
    /// wedge-0/2π configuration — and their second-order jets
    /// **osculate**: κ_rel definitely collapsed.
    ///
    /// This is conformal contact along the locus, which fails the
    /// wedge ends' jet-determinacy condition (D1's second-order arm):
    /// the surfaces do not determine which end of the wedge range this
    /// is — there is no crescent, only a zero-thickness sheet — and
    /// **no contact declaration cures it**, because there is no
    /// certifiable curve-locus tangency for one to assert.
    ///
    /// **Two different defects wear this local signature**, and the
    /// message says so rather than picking one:
    ///
    /// - a genuine **lamina** — a zero-volume sheet (the flipped
    ///   rimless ball measures exactly 0.0). Recourse: move the
    ///   geometry.
    /// - an **orientation defect** in a body of real volume: two
    ///   faces lying on ONE surface with one face's `sense` inverted
    ///   read as opposed material sides with osculating jets, because
    ///   osculation is what two faces of the same surface DO. The
    ///   flipped conic-trim `cut_cylinder` is this shape, and it
    ///   measures 3.9269908167918763, not zero. Recourse: fix the
    ///   sense.
    ///
    /// The check is edge-LOCAL, so it cannot tell the two apart — both
    /// are genuinely refused, and the diagnosis belongs to whoever
    /// reads the faces. Claiming "zero-volume" of both would be a
    /// false diagnosis attached to a true catch.
    ///
    /// It is the one refusal the opposed pairing earns: a definite
    /// κ_rel is a jet-determinate wedge end, legal at rest, and a
    /// collapsed one yields no wedge end at all — exclusive by
    /// construction (`geom_brep::WedgeVerdict`), not by a precedence.
    ///
    /// In-band κ_rel is NOT this: an osculation the run cannot decide
    /// escalates as [`Self::SliverDihedral`] with the
    /// `tangent_second_order` cause, so the three outcomes of the
    /// second-order band are three different answers.
    LaminaWedge {
        /// The edge whose opposed faces osculate.
        edge: EdgeKey,
    },
    /// Tier 3 (check 4): at an interior sample of an edge, the folded
    /// lever arm the wedge between its faces is metered over was decided
    /// not positive — the faces' extent there, clamped by how tightly
    /// they curve (a cone at its apex), leaves no width to measure an
    /// angle between them over —
    /// the definite arm of [`WedgeCheck::Arm`], whose undecided arm is
    /// [`Self::SliverDihedral`] ([`geom_brep::DIHEDRAL_ARM`]).
    NoDihedralArm {
        /// The edge whose wedge has no arm to be measured over.
        edge: EdgeKey,
        /// The arm's verdict, with the margin its ending quotes.
        verdict: Refused,
    },
    /// Tier 3 (check 6): a planar face's loop ROLES disagree with its
    /// windings — the outer loop winds **definitely negatively** (or a
    /// cycle ring definitely positively) around the face's outward
    /// normal; the region-bounding statement's planar half, previously
    /// a documented deferral (M5 S1 fix pass). A role inversion is
    /// invisible to every volume gate (they are role-invariant) but
    /// silently corrupts tessellation/export — exactly the defect
    /// class this check closes structurally.
    ///
    /// **Since M5 S10 this is also the sense gate.** The outward normal
    /// is the chart normal with `Face::sense` folded in, so the comparison is
    /// between the face's two independent encodings of one fact: the
    /// stored `sense` bit and the loops' stored winding (interior-left
    /// ⇒ the outer loop winds CCW about the outward normal). A body
    /// whose face sense disagrees with its winding is INSIDE-OUT, and
    /// this is the check that refuses it — nothing else can, since the
    /// signed volume is itself winding-derived and therefore blind to
    /// a lone `sense` flip. (The analytic curved kinds get the same
    /// statement from this check's curved arm,
    /// [`Self::CurvedSenseInverted`] — M6-6.) `Zero` and escalated
    /// windings are exempt (an orientation probe, not a thinness gate —
    /// ε-tightening never flips valid → invalid; a genuinely
    /// positive-area loop never classifies `Negative` under a
    /// tighter ε). Examined on loops of `Line`, `Circle` and `Ellipse`
    /// carriers, whose winding is exact (chord polygon plus each arc's
    /// conic segment); a loop riding a spiric or NURBS carrier is not
    /// examined.
    LoopRoleInverted {
        /// The face whose loop roles disagree with the windings.
        face: FaceKey,
        /// The loop whose winding disagrees with its role.
        r#loop: LoopKey,
    },
    /// Tier 3 (check 6, curved arm — M6-6): a curved face's stored
    /// [`crate::Face::sense`] bit **definitely disagrees** with the
    /// material side its own boundary encodes, or, for a sphere face
    /// whose own boundary encodes none, its seam region's — the
    /// [`Self::LoopRoleInverted`] sibling for the analytic curved kinds
    /// (cylinder, cone, sphere, torus). The face's two orientation
    /// encodings are the S10 `sense` bit and the stored loop traversal
    /// (interior-left), read per kind off the quantity its flux
    /// integrates (`geom_brep::props::boundary_material_sign_holding`:
    /// the chart Green form's area, the cone's axial vector area, the
    /// sphere's Gauss–Bonnet area or the side holding its own singular
    /// vertices, a wrap tip's among them); a face where the
    /// two disagree is INSIDE-OUT at that face. Tier 3 refuses it here,
    /// per face: on every kind but the sphere the flux is
    /// traversal-derived, so a lone `sense` flip there is BIT-IDENTICAL
    /// in volume (executed truth table, M6-6 substrate — washer walls,
    /// cone laterals, torus bands all certified green before this arm),
    /// and on a sphere face bounded by circles the closed form's flux
    /// refuses the same face (`PropsError::SenseContradicted`). A
    /// cylinder or sphere face trimmed by a curve no closed form parses
    /// (a section of two surfaces) is read through the rotational lane's
    /// Green form instead (`geom_brep::props::quad::rotational_material_sign`):
    /// a cylinder wall's side off its signed chart area, a sphere face's
    /// off the poles it holds as wrap tips, the datum of its side. The
    /// lane's measurement of such a sphere face reads the bit with no
    /// cross-check (a loop on a sphere bounds a face on each side), so
    /// under a flipped bit it certifies the complement, and at every edge
    /// the flipped face is a different legal wedge: this reading is what
    /// refuses it (`sweep/tests/verbs_cylsph_opening.rs`,
    /// `a_flipped_curved_face_of_the_transversal_union_is_refused`).
    ///
    /// The comparison is **combinatorial** — two exact ±1s, no
    /// comparand, no new margin: the derived side reuses the flux
    /// lanes' already-length-metered named decides. Posture inherited
    /// from check 7: only a DEFINITE disagreement refuses; an
    /// escalated/degenerate/out-of-inventory derivation is exempt.
    ///
    /// **What is exempt, in full**:
    ///
    /// * a one-loop sphere face with **both chart poles on its loop**
    ///   (a lune, a hemisphere split at its poles), or within the band
    ///   of it, whose own boundary encodes no side, where its SEAM
    ///   REGION encodes none either. The region is the face and the
    ///   faces of its surface it reaches across shared edges, and its
    ///   boundary encodes a side by its Gauss–Bonnet area when it has
    ///   two loops or more, and by a pole on an edge interior to it
    ///   (`geom_brep::props::sphere_region_material_sign`). Unread: a
    ///   region with no boundary, whose members close the sphere (a
    ///   shell whose orientation checks 7 and 10 read); a one-loop
    ///   boundary with no pole on an interior edge, among them one
    ///   carrying both poles; a boundary that touches itself at a
    ///   vertex. A region of one face unread so is no defect: its
    ///   flipped bit describes the complement, another valid body. Where
    ///   a region's faces overlap instead, the cover census refuses it
    ///   ([`Self::SeamRegionOvercovered`]): it reads every seam region of
    ///   two faces or more, whatever its members' own boundaries encode,
    ///   except a pinched one and one whose loops do not parse;
    /// * a one-loop sphere face with a chart pole off its loop on EACH
    ///   side, neither at a tip its chart image drops — a rim-only cap
    ///   or a tilted cap holding a pole. Under either sense it holds a
    ///   pole that is not its vertex, so its loop says nothing about
    ///   the bit; the chart-singularity arm refuses the face
    ///   ([`Self::ChartSingularityNotAVertex`]);
    /// * a sphere face whose trims no closed form parses and which holds
    ///   no pole as a wrap tip off its loops: no datum says its side, and
    ///   where its bit is flipped it describes the complement, which
    ///   holds a pole that is no vertex of it or bounds another valid
    ///   body (check 7 reads an inside-out one);
    /// * a face the rotational lane does not read either (a torus face
    ///   no closed form parses, a refusal or an escalation of the lane),
    ///   and NURBS. A cylinder or sphere face whose trims no closed form
    ///   parses (a section curve, an ellipse) is otherwise read through
    ///   the lane.
    ///
    /// S11's honest `sense: false` faces (a washer's bore, a die's
    /// dimples) PASS: their traversals already place the material on
    /// the anti-chart-normal side — the gate refuses lone bit flips,
    /// not concave walls.
    CurvedSenseInverted {
        /// The inside-out face: its `sense` bit contradicts the
        /// material side its boundary traversal encodes.
        face: FaceKey,
    },
    /// Tier 3, check 6 — **a sphere seam region's faces overlap**: under
    /// their sense bits its members claim the region `times` times
    /// (`times ≥ 2`; `geom_brep::props::sphere_region_cover`, the cover
    /// census). It reads every seam region of two faces or more, whatever
    /// its members' own boundaries encode, and the family it refuses is
    /// `geom_brep::props::SeamCover::Over`'s: a cover of the sphere twice
    /// over, however its faces are cut; a region whose members all carry
    /// the wrong bit, `times = Σ χ_f − χ_R + 1`, among them a both-poles
    /// pair and a ball of three lunes or more turned inside out. Which
    /// face is wrong is not read (the double cover flips no bit), so the
    /// subject is the region, named by the member it was first read
    /// from. A region of one face reads once under either bit: its flip
    /// describes the complement, another valid body.
    SeamRegionOvercovered {
        /// The member the region was first read from.
        face: FaceKey,
        /// How many times its members claim it (`≥ 2`).
        times: usize,
    },
    /// Tier 3, check 6 — **a sphere seam region's cover census is
    /// unresolved**: it lies within the band of a half-sphere threshold
    /// (`geom_brep::props::SeamCover::Unresolved`). No region whose loops
    /// read reaches it, by the slack `geom_brep::props::sphere_region_cover`
    /// states; it is the census's loud end. Nothing else reads whether the
    /// region's faces overlap, so it refuses rather than pass a cover it
    /// cannot certify (escalate, never guess).
    SeamRegionCoverUnresolved {
        /// The member the region was first read from.
        face: FaceKey,
    },
    /// Tier 3, check 6's chart-singularity arm: **a chart singularity
    /// of the face's surface lies in its closure and is not a vertex of
    /// it** — a sphere's pole or a cone's apex in the face's interior or
    /// inside one of its edges (`docs/DESIGN.md` `[topology.tiers]`:
    /// every chart singularity in a face's closure is a vertex of it).
    /// Placed on the boundary by
    /// `geom_brep::chart_singularity::place_on_boundary`, the reading STEP
    /// import makes such a point a vertex by, and in the interior by the
    /// face's point-in-face door at the point (`crate::one_region`'s
    /// reading); `lies` says where.
    ChartSingularityNotAVertex {
        /// The face.
        face: FaceKey,
        /// Which singular point of its surface.
        point: geom_brep::chart_singularity::Singularity,
        /// Where it lies.
        lies: SingularityLies,
    },
    /// Tier 3, check 6's chart-singularity arm, **undecided**: whether a
    /// chart singularity of the face's surface lies at a vertex of it,
    /// inside it or outside it cannot be read — its distance to the
    /// face's boundary is in band, or the face's door read its side in
    /// band (`geom_brep::chart_singularity::Undecided`, whose ending it
    /// carries).
    ChartSingularityUndecided {
        /// The face.
        face: FaceKey,
        /// Which singular point of its surface.
        point: geom_brep::chart_singularity::Singularity,
        /// What could not be read.
        reading: geom_brep::chart_singularity::Undecided,
    },
    /// Tier 3, chart singularities as vertices (`docs/DESIGN.md`
    /// `[topology.tiers]`): **a wrap edge's tip does not lie on its face's
    /// chart singularity** — a meridian walked out and back that stops
    /// short of the pole. Read
    /// at the joint between the edge's two halves by the incidence the
    /// loop walk decides that joint's turn by (`crate::pcurves::pcurve_pass`,
    /// `geom_brep::chart_singularity::vertex_at_singular_point`), never by
    /// a distance of its own.
    WrapTipOffChartSingularity {
        /// The face whose loop walks the edge out and back.
        face: FaceKey,
        /// The wrap edge.
        edge: EdgeKey,
        /// Its tip (`wrap_tips`).
        tip: VertexKey,
    },
    /// [`Self::WrapTipOffChartSingularity`] where the face's surface has
    /// **no singular point at all** (a cylinder, a torus, a spline net
    /// whose `u` sweep moves a point): no place on it is a tip's.
    WrapTipWithoutChartSingularity {
        /// The face whose loop walks the edge out and back.
        face: FaceKey,
        /// The wrap edge.
        edge: EdgeKey,
        /// Its tip.
        tip: VertexKey,
    },
    /// [`Self::WrapTipOffChartSingularity`], **undecided**: the tip's
    /// distance to its chart's nearest singular point is in band. Its
    /// ending is `geom_brep::chart_singularity::WRAP_TIP`'s, which passes
    /// zero alone, so it offers no tolerance.
    WrapTipUndecided {
        /// The face whose loop walks the edge out and back.
        face: FaceKey,
        /// The wrap edge.
        edge: EdgeKey,
        /// Its tip.
        tip: VertexKey,
        /// The escalation, carrying the margin.
        cause: Indeterminate,
    },
    /// Tier 3, check 7: `solid` is **definitely inside out** — its faces
    /// leave infinity inside its material, so the volume they enclose is
    /// negative: global orientation corruption (the orientation
    /// invariant). Read by the reader of a shell's role
    /// ([`crate::props::shell_role`]'s): a ray aimed at one of its faces
    /// from beyond it crosses into its material first, or, where no face
    /// offers an aim that reads, its volume's sign is definitely negative.
    /// A solid no reading decides is [`Self::OrientationUndecided`].
    ///
    /// **The subject is the SOLID, and a body's total is not a
    /// substitute for it.** A total is a sum, and a sum hides a sign: a
    /// reverted part beside a larger ordinary solid totals positive
    /// while the part is inside-out, and the total says nothing about
    /// either. One refusal per solid, each naming its own.
    NegativeVolume {
        /// The solid whose oriented boundary encloses negative volume.
        solid: SolidKey,
    },
    /// **An operand read inside-out by a ray.** A ray that met none of
    /// the operand's boundary left a point in its material: infinity lies
    /// inside it. The tier-3 battery never raises it, since check 7 reads
    /// the same side with the same reader and refuses such a solid as
    /// [`Self::NegativeVolume`]. The Boolean does, for an operand read as
    /// given at every witness read of a missed ray's side against it.
    SliverInsideOut {
        /// The solid whose material holds the side at infinity.
        solid: SolidKey,
    },
    /// Tier 3: the exact-B-rep volume for the +V invariant could not
    /// be computed — a face's boundary fell outside the M2
    /// iso-rectangle inventory or its closed-form classification
    /// failed.
    ///
    /// **Which D2-addendum row this is depends on `source`, and the
    /// variant spans both.** The doc used to read *"at rest every
    /// M2-constructible body computes; this is corruption surfaced
    /// loudly"* — row 1 for every arm — and #649 falsified that with
    /// an executed counterexample. It is not row 2 for every arm
    /// either. Per source ([`crate::props::MassPropsError`]):
    ///
    /// * `Face` — **row 2**, and the reachable one. The body carries a
    ///   face whose measurement lane the kernel has not built: today
    ///   the cone's closed form needs an iso-parameter rectangle on a
    ///   rim-and-generator boundary (`geom_brep::props`'
    ///   `props_rim_level`, S58) and the certified-quadrature lane
    ///   consumes only conic/NURBS trims.
    /// * `RingOnCurvedFace` — **row 2** as well: a ringed curved face
    ///   other than a cone wall, a cylinder wall, a rim-and-ruling
    ///   torus wall, a torus wall whose loops carry a spiric, or a sphere
    ///   face bounded by circles, which a boolean pierce leaves in the
    ///   face it pierces.
    /// * `Corrupt`, `NullScaffoldEdge` — **row 1** by their own docs:
    ///   unresolvable structure and a mid-surgery body carrying M3
    ///   null-edge scaffolding.
    /// * `Band` — neither: a misconfigured ambient tolerance, a
    ///   configuration failure of the run rather than a statement
    ///   about the body. It is also the arm this file's own
    ///   every-variant fixture builds the variant with.
    ///
    /// What keeps the row-1 arms **near**-unreachable here is not a
    /// property of this site but the gate in front of check 7, and that
    /// gate now has two spellings. At [`validate_geometric`] it is the
    /// `?` between the pass's two halves, so the volume is read only
    /// after the WHOLE structural battery came back clean — checks 8
    /// and 9 included, which the older spelling did not cover. In
    /// [`validate_pseudomanifold`] and [`contact_marks`], which run the
    /// battery in one call, it is still the `if errors.is_empty()`
    /// standing between checks 6 and 7. Neither is an invariant this
    /// variant enforces: a corrupt body has normally already been
    /// refused by the check that names its corruption, "normally" is
    /// the honest word, and [`crate::mass_properties`] called directly
    /// has no guard at all.
    VolumeUncomputable {
        /// The solid whose volume the +V invariant was reading. Check
        /// 7's subject is the solid, so its refusal names one too.
        solid: SolidKey,
        /// The mass-properties failure.
        source: crate::props::MassPropsError,
    },
    /// Tier 3, check 7 — **the sign is unresolved** by a limit of how the
    /// volume was measured, not by the body ([`crate::props::SignLimit`]):
    /// a face kept its world-origin width, a curved face's quadrature ran
    /// out still open, or a dual, whose lane holds no values, read its
    /// sums within their stated rounding. A capability limit. Escalated rather than
    /// exempted: exempting it would pass an inside-out body whose
    /// enclosure is merely wide (escalate-never-guess, D4 paragraph 3).
    VolumeSignUnresolved {
        /// The solid whose volume's sign is unresolved.
        solid: SolidKey,
        /// What left it unresolved.
        limit: crate::props::SignLimit,
        /// The volume's outward bracket `(lo, hi)` where the sign walk
        /// stopped, the true volume between them: the one a refusal
        /// reports (`SignCertificate::outward_volume`, as
        /// `MassPropsError::Undecided` does), the faces' interval
        /// re-derivation, falling back to the walk's own enclosure stepped
        /// outward where no lane re-derives it. A
        /// body refused here never reaches a number door, so this is
        /// where its bracket surfaces. `None` only from a door that reads
        /// no bracket end (`geom_core::Bounds`' scope rule).
        volume: Option<(f64, f64)>,
    },
    /// Tier 3, check 7 — **no reading decides which side of the solid's
    /// faces infinity lies on**: a ray aimed at one of its faces met two
    /// of them in band of each other, and no other aimed ray read the
    /// side; or no face offered an aim that read, and the sign of its
    /// volume is undecided at this tolerance. The orientation invariant
    /// is a probe, not a thinness gate: a solid whose orientation no
    /// reading decides is refused rather than passed unread
    /// (escalate-never-guess, D4 paragraph 3).
    OrientationUndecided {
        /// The solid whose orientation is undecided.
        solid: SolidKey,
        /// What the readings found.
        reading: OrientationUnread,
    },
    /// **Tier 3, check 8 (M5 PR 6).** A stored pcurve cache failed its
    /// at-rest pass: missing on a chart that mints, failed
    /// re-certification (the meters-through-the-map residual or the
    /// closed-form envelope), or broke its face loop's branch or
    /// winding. The typed finding is
    /// nested whole.
    Pcurve {
        /// The pcurve pass's typed finding.
        finding: crate::pcurves::PcurveMintError,
    },
    /// **Tier 3, check 9.** A face's RING meets its own OUTER loop: it
    /// shares a vertex position with it, one of its edges runs along
    /// one of the outer loop's, or the two cross or touch at a point
    /// ([`RingContact`] names which). A ring states "the region this
    /// face trims has a hole strictly inside it"; a ring that touches
    /// the outer boundary states no such region, and every consumer
    /// that reads the trim — the CDT above all — is entitled to refuse
    /// it. The two loops are compared by POSITION, not by key: the
    /// shapes this catches are minted by surgeries that copy a
    /// boundary, so the copy's vertices and edges are fresh keys
    /// standing on the original's geometry.
    RingMeetsOuter {
        /// The face whose two loops meet.
        face: FaceKey,
        /// The ring.
        ring: LoopKey,
        /// What the contact is, and which entities carry it.
        contact: RingContact,
    },
    /// **Tier 3, check 9 — escalated.** A ring-vs-outer contact margin
    /// landed in the ambiguity band, so whether the two loops meet
    /// cannot be certified either way. Reported rather than rounded to
    /// "disjoint": escalate-never-guess (D4 paragraph 3), and rounding
    /// it toward blessing was exactly the direction that let the
    /// class this check exists for ship once already.
    RingContactEscalated {
        /// The face whose loops could not be separated.
        face: FaceKey,
        /// The ring.
        ring: LoopKey,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// **Tier 3, check 9 — the NESTING statement.** A face's ring
    /// does not lie inside that face's own outer loop: a named vertex
    /// of the ring is definitely OUTSIDE the region the outer loop
    /// bounds. The contact arms above decide whether the two loops
    /// MEET and say nothing about which one is inside the other, so a
    /// ring drawn around its own face's boundary is disjoint from them
    /// and passes; no other tier-3 check sees it either, which
    /// `check_9_refuses_a_ring_that_lies_outside_its_outer_loop`
    /// asserts of checks 6 and 7 on the body itself.
    RingOutsideOuter {
        /// The face whose ring is not inside its outer loop.
        face: FaceKey,
        /// The ring.
        ring: LoopKey,
        /// The ring vertex the arm's parity walk placed outside, each
        /// outer edge read on its own carrier — the witness, so the report
        /// names a position and not just a verdict. It is the FIRST
        /// vertex in the ring's cycle order that read outside, not a
        /// distinguished one, so a surgery that re-anchors or reverses
        /// the same cycle — `Body::revert` among them — can move the
        /// witness without moving the finding.
        ring_vertex: VertexKey,
    },
    /// **Tier 3, check 9 — nesting undecided.** Whether a ring lies
    /// inside its face's outer loop could not be certified: no vertex
    /// of the ring was placed either way, and at least one query
    /// escalated (a margin of the parity walk), exhausted that walk's
    /// schedule, met topology it could not read, or could not place a
    /// query against a spiric or spline outer edge. On an arc-bearing
    /// outer loop only the walk's point-level rows escalate — its
    /// ray-level ones retry the next ray — so most undecided pairs there
    /// arrive as an exhausted schedule, which names no predicate; on a
    /// loop of lines a ray-level escalation still names its row. That
    /// last clause is what separates this
    /// from silence — a ring every one of whose queries came back
    /// `OnBoundary` escalated nothing and is the contact arms'
    /// business, not this one's. Reported rather than rounded to
    /// "nested", the same direction [`Self::RingContactEscalated`] is
    /// reported in and for the same reason (D4 paragraph 3).
    RingNestingUndecided {
        /// The face whose ring could not be placed.
        face: FaceKey,
        /// The ring.
        ring: LoopKey,
        /// What the containment walk stopped on.
        source: ContainError,
    },
    /// **Tier 3, one region per face**: one surface cycle of a curved
    /// face ([`crate::surface_boundary::surface_cycles`]) lies off the
    /// face's side of another, read at a vertex of the first by the face's
    /// point-in-face door with its boundary cut to the second cycle alone
    /// ([`crate::contain::cycle_side`]). A ring outside its outer loop, a
    /// ring inside another ring and an outer loop inside a ring are each
    /// one. A planar face's ring outside its outer loop is
    /// [`Self::RingOutsideOuter`], and one inside another ring
    /// [`Self::RingInsideRing`].
    CycleOffFaceSide {
        /// The face.
        face: FaceKey,
        /// The vertex of the first cycle the door placed off the face's
        /// side: the first of its cycle that decided.
        at: VertexKey,
        /// An edge of the second cycle, the first in its walk.
        other: EdgeKey,
    },
    /// **Tier 3, one region per face, undecided**: no vertex of a
    /// surface cycle was placed against another, and the door's reading
    /// of one of them was in band ([`Self::CycleOffFaceSide`]'s reading).
    CycleSideUndecided {
        /// The face.
        face: FaceKey,
        /// The first vertex whose reading was in band.
        at: VertexKey,
        /// An edge of the cycle it was read against.
        other: EdgeKey,
        /// The escalation, carrying its margin.
        source: Indeterminate,
    },
    /// **Tier 3, one region per face, on a torus**: the face's essential
    /// surface cycles (those whose joint elements compose to a nonzero
    /// deck element, [`crate::surface_boundary::surface_cycle_windings`]) are not a
    /// separating pair. A face holds none or two, and two only where
    /// their windings are opposite, so that they bound one band of the
    /// torus between them.
    EssentialCyclesUnpaired {
        /// The face.
        face: FaceKey,
        /// How many of its cycles wind.
        essential: usize,
    },
    /// **Tier 3, check 9 — two rings.** Two RINGS of one face meet, in
    /// any of the shapes [`RingPairContact`] names. A pinch is one
    /// vertex per cone, so a figure-eight hole is ONE ring through two
    /// vertices on one point key, never two rings touching: two loops
    /// of one face meeting is a crossing wherever it happens.
    RingMeetsRing {
        /// The face whose two rings meet.
        face: FaceKey,
        /// The ring compared.
        ring: LoopKey,
        /// The ring of the face it meets: where the contact arms found
        /// the contact, the earlier ring, or the one with edges where
        /// `ring` is a lone vertex; either where the nesting arm found
        /// every vertex of `ring` on `other`.
        other: LoopKey,
        /// What the contact is, and which entities of each ring carry
        /// it.
        contact: RingPairContact,
    },
    /// **Tier 3, check 9 — two rings, escalated.** A contact margin
    /// between two rings of one face landed in the ambiguity band, so
    /// whether they meet cannot be certified. Reported rather than
    /// rounded to "disjoint", as [`Self::RingContactEscalated`] is.
    RingPairContactEscalated {
        /// The face whose rings could not be separated.
        face: FaceKey,
        /// The ring compared.
        ring: LoopKey,
        /// The ring of the face it was compared with: the earlier ring,
        /// or the one with edges where `ring` is a lone vertex.
        other: LoopKey,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// **Tier 3, check 9 — a ring inside a ring.** A vertex of one RING
    /// of a face lies definitely inside the region another ring of that
    /// face bounds, a hole the face does not cover: the ring lies inside
    /// the other, or crosses it.
    RingInsideRing {
        /// The face whose two rings nest.
        face: FaceKey,
        /// The ring a vertex of which lies inside `other`.
        ring: LoopKey,
        /// The ring whose region holds it.
        other: LoopKey,
        /// The first vertex of `ring`, in its cycle order, placed inside
        /// `other`: the witness.
        ring_vertex: VertexKey,
    },
    /// **Tier 3, check 9 — a ring inside a ring, undecided.** Whether
    /// either of two rings of one face lies inside the other could not
    /// be certified: neither reading found one inside the other, and
    /// reading `ring`'s vertices against `other` placed none either way
    /// and a query refused, as
    /// [`Self::RingNestingUndecided`] reads a ring against its outer
    /// loop. Reported rather than rounded to "apart".
    RingPairNestingUndecided {
        /// The face whose rings could not be placed.
        face: FaceKey,
        /// The ring whose vertices were read.
        ring: LoopKey,
        /// The ring they were read against.
        other: LoopKey,
        /// What the containment walk stopped on.
        source: ContainError,
    },
    /// **Tier 3, check 9 — a corner crosses its face.** One loop of
    /// `face` passes a point key at two or more corners, and the
    /// corner at `vertex` holds `edge`, another of the loop's edges at
    /// that point, strictly inside its wedge: the sweep about the
    /// face's outward normal from the corner's leaving side round to
    /// its arriving side, where the face is. A corner is a slice of its
    /// own face, so another pass of the boundary through that slice
    /// crosses the face from one cone of the solid to another.
    PinchCornerCrossed {
        /// The face whose boundary crosses itself at the point.
        face: FaceKey,
        /// The corner's vertex.
        vertex: VertexKey,
        /// The other edge inside the corner's wedge.
        edge: EdgeKey,
    },
    /// **Tier 3, check 9 — a corner undecided.** Whether another edge
    /// of the loop at a point it passes twice lies inside a corner's
    /// wedge landed in the ambiguity band, so whether the boundary
    /// crosses itself there cannot be certified. Reported rather than
    /// rounded to "a slice" (D4 paragraph 3).
    PinchCornerEscalated {
        /// The face whose corner could not be read.
        face: FaceKey,
        /// The corner's vertex.
        vertex: VertexKey,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// **Tier 3, a tied vertex undecided** (`docs/DESIGN.md`
    /// `[topology.tiers]`): two edges leave `vertex` along one ray, one
    /// face's corner or two faces' sides, and their curvatures are not
    /// decided apart there ([`crate::tied_vertex`]), so whether they
    /// part at all is not jet-determinate.
    TiedVertexUnread {
        /// The vertex the two leave.
        vertex: VertexKey,
        /// The two edges.
        edges: [EdgeKey; 2],
        /// Why the second order did not decide them.
        cause: crate::TieRefused,
    },
    /// **Tier 3, check 10.** A shell of a solid stands where the
    /// solid's OTHER shells already wind the wrong number, so a region
    /// beside it winds outside `{0, 1}`: an `Outer` shell (which adds
    /// `+1` inside itself) must sit at winding `0`, and a `Void` (which
    /// adds `-1` inside its cavity) at `1`. The three shapes are a
    /// `Void` outside every `Outer` (`winding` 0, `bounded` −1), an
    /// `Outer` inside another with no `Void` between (1 and 2), and a
    /// `Void` inside another `Void` with no `Outer` between (0 and −1).
    /// A solid's total is positive on all three, so check 7 does not
    /// see them. The shell's role is `bounded - winding`: `+1` for an
    /// `Outer` shell, `-1` for a `Void`.
    ShellWinding {
        /// The solid whose shells wind outside `{0, 1}`.
        solid: SolidKey,
        /// The shell standing at the wrong winding.
        shell: ShellKey,
        /// The winding number the solid's other shells put on this
        /// shell, measured at one of its vertices.
        winding: i32,
        /// The winding number of the region this shell bounds, just
        /// across it: `winding + 1` inside an `Outer` shell,
        /// `winding - 1` inside a `Void`'s cavity.
        bounded: i32,
    },
    /// **Tier 3, check 10.** A solid holds more than one decided
    /// `Outer` shell: a solid is one piece of material, so each `Outer`
    /// is a solid of its own (`docs/DESIGN.md`, "A solid is one piece of
    /// material").
    SolidOuterShells {
        /// The solid.
        solid: SolidKey,
        /// How many of its shells are decided `Outer`.
        outer: usize,
    },
    /// **Tier 3, check 10 — a role undecided.** A shell of a
    /// several-shell solid has no role ([`crate::props::shell_role`]): a
    /// ray aimed at one of its faces met two of them in band of each
    /// other, or, where no face offered an aim that read, its volume's
    /// sign is escalated, zero or straddling at this tolerance, or its
    /// measurement refused. Without every role the solid's winding
    /// cannot be read, so the solid is refused rather than passed
    /// unchecked (escalate-never-guess, D4 paragraph 3).
    ShellRoleUndecided {
        /// The solid whose shells cannot be wound.
        solid: SolidKey,
        /// The shell's refusal, naming it.
        error: crate::props::ShellClassifyError,
    },
    /// Tier 3′: the global coincidence census found a position
    /// coincidence between distinct entities that no contact record
    /// backs (directly, or via the D3 segment reconstruction).
    /// Inside one group of a body (one op's result, one copy, one
    /// imported solid) it is that group's defect; between two groups
    /// at rest the census records it rather than report it, a row of
    /// its Zero and a record citing it (`census::record_at_rest`, D1
    /// (iii), D10).
    UnrecordedContact {
        /// The coinciding entity pair, typed by census kind.
        contact: CensusContact,
        /// Where the contact was witnessed, read after "at" in the
        /// message: a coordinate triple, or — where the arm's evidence
        /// is a region verdict with no point (the conformal-patch
        /// arm) — a phrase naming that region. Never the subject
        /// again: `contact` carries it. A site with more to say (the
        /// edge-edge crossing's side verdict) appends it after " — ";
        /// the message renders the part before, and `Debug` the whole.
        witness: String,
        /// The margin the census decided Zero to find the coincidence
        /// (an edge lying in a plane: both ends' residuals, jointly).
        /// `None` where no Zero decided it: a pierce, which is a
        /// crossing rather than a coincidence, and a conformal patch,
        /// whose two faces share one carrier by key.
        margin: Option<geom_core::MarginDiag>,
    },
    /// Tier 3′: a contact record has no geometric witness —
    /// the named entities do not coincide (or no longer resolve).
    /// Silent tolerance of unconfirmed declarations is forbidden
    /// (F1/F2(iii), the other direction of the certification diff).
    StaleContactDeclaration {
        /// The unconfirmed declaration.
        declaration: StaleDeclaration,
    },
    /// Tier 3′ (C4): a reading rules out what a contact record claims
    /// — the record is a lie where it meets the geometry.
    ///
    /// Distinct from [`Self::StaleContactDeclaration`], which is the
    /// *absence* of a witness: this is the presence of a definite
    /// verdict against the record. Only a record is contradicted; the
    /// same verdict on a pair no record names contradicts nothing
    /// (`[verdicts.consumers]`). A record and its geometry are both
    /// stored, so the contradiction is a defect of whatever wrote them
    /// (D4 ¶1 (iv)).
    ContactContradicted {
        /// The face pair and class that were recorded.
        record: ContactPair,
        /// The verdict that rules it out, with the reading that decided
        /// it.
        verdict: crate::contact::ContactVerdict,
    },
    /// Tier 3′: a census predicate escalated (sliver band or poison) —
    /// indeterminate coincidence geometry at rest is a defect (the
    /// standard trilean discipline: typed escalation, never a silent
    /// skip). The census examines only pairs whose padded boxes
    /// overlap (`census::Trees`), so a predicate about the CARRIERS
    /// of two entities the boxes prove apart — a marginal angle
    /// between far edges, a vertex in band of a line past the edge's
    /// end — is not asked and does not escalate: that pair is decided
    /// apart by the box answer, definitely, not skipped.
    CensusEscalated {
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// Tier 3′: an entity or record the census did not certify,
    /// because a certifying lane refused TYPED (M9-2 — the blanket
    /// exact-on-planar refusal retired with the census arms that
    /// replaced it). Refused loudly rather than sampled.
    ///
    /// **The inventory is the commonest cause, not the only one.**
    /// Most of these are a carrier or a trim outside what a certifier
    /// admits — no exact-constant-arm chart, seam-branch divergence,
    /// non-planar trims, a carrier kind outside the Rest ladder — and
    /// for those the recourse is the geometry or the declaration. But
    /// the same arm carries a stopped interior-witness search and an
    /// absent pcurve cache, whose recourses are simpler trims and a
    /// re-mint. [`CensusUnsupportedCause`] is which one it was, and
    /// the `Display` reads it rather than asserting the inventory of
    /// every finding.
    CensusUnsupported {
        /// The unsupported subject, whole: an entity for the arms
        /// whose subject is one entity, the face PAIR for the arms
        /// that examine a candidate contact.
        subject: CensusSubject,
        /// WHY the lane declined — its own typed refusal, carried.
        /// Four lanes raise this error and they decline for
        /// unrelated reasons with unrelated recourses; without this
        /// they all reached a consumer as one sentence about an
        /// uncertifiable inventory, which is the true cause of some
        /// of them and not of the rest.
        cause: CensusUnsupportedCause,
    },
    /// Tier 3′: the DOOR the census ran through holds no certified
    /// chart-overlap lane, so a census arm that needs one could not
    /// examine this face pair — a fact about the door, not about the
    /// geometry. Two arms raise it: the conformal face-pair sweep on an
    /// unrecorded candidate, and the record confirm pass
    /// (`confirm_curve_and_patch_records`' Door 2) on a declared patch.
    ///
    /// The `_structural` doors ([`validate_pseudomanifold_structural`],
    /// [`validate_pseudomanifold_certificate_structural`]) hand the
    /// census no region lane at ANY scalar, `f64` included — H5 ruling
    /// 3's letter — so this is what they answer wherever a pair needs
    /// one. The recourse is the certified door family
    /// ([`validate_pseudomanifold`] and its siblings) at a certifying
    /// scalar — `f64`, the telemetry probe or the interval scalar —
    /// where the same pair is examined.
    ///
    /// Distinct from [`ValidationError::CensusUnsupported`] on
    /// purpose, and the distinction is the recourse: that one says a
    /// certifying lane LOOKED at this record or candidate and refused
    /// typed, and carries which lane and why; this one says no lane
    /// looked, and the certified door would. No lane refused here,
    /// which is why this arm carries no [`CensusUnsupportedCause`] —
    /// there is none to carry — and why the finding is about the door
    /// rather than about the pair's geometry.
    CensusLaneUnsupported {
        /// The candidate the arm could not examine — the face PAIR,
        /// carried whole for the same reason
        /// [`ValidationError::CensusUnsupported`] carries it.
        subject: CensusSubject,
    },
    /// Tier 3′ (M9-2 union fix, the conservative loudness backstop):
    /// a cross-solid candidate pair the census can neither examine
    /// nor definitely clear — refused loudly as UNDECIDABLE instead
    /// of silently not looked at (A5's letter: decide or refuse,
    /// never silently not-examine). Two arms fire it: arm 1, on a
    /// cross-solid curved face pair within reach of each other (the
    /// conformal-rest/proximity class — the C9 exclusion ring
    /// is the certified excluder this backstop stands in for); and
    /// arm 2, the instance-containment arm, on what its MATERIAL test
    /// could not answer. Arm 2's box test is the gate, not the
    /// verdict: a pair no extent margin definitely separates goes to
    /// the material test (the contained instance's vertices against
    /// the container's material through the per-solid point-in-solid
    /// door), and this variant carries only its residue — a standing
    /// crossing of one instance's own boundary or an unexamined finding
    /// on the pair, a touch the local analysis could not read, a witness
    /// the door refused, a container whose extent no sound box claims, or
    /// an instance whose every vertex lies on the container's boundary.
    /// A decided interference is
    /// [`ValidationError::InstanceInterference`],
    /// [`ValidationError::SameSideInterference`] or
    /// [`ValidationError::TouchInterference`], never this.
    CensusUndecidable {
        /// One side of the pair the census cannot clear.
        a: EntityId,
        /// The other side.
        b: EntityId,
        /// The not-yet-supported class, named.
        what: &'static str,
        /// What the refusal leaves open.
        reason: Undecidable,
    },
    /// **Tier 3′: a face passes through an edge's material wedge.** An
    /// edge lies in a face of its own solid, and on decided readings the
    /// two cells' material overlaps there: a sheet of the face lies
    /// inside the edge's wedge, or the wedge inside the face's material.
    /// The material sectors on one line are disjoint (D1,
    /// `crates/topo/README.md` tier 3), so no record makes this valid.
    FaceThroughEdgeWedge {
        /// The edge.
        edge: EdgeKey,
        /// The face it lies in.
        face: FaceKey,
        /// Where the two were read, as coordinates.
        witness: String,
    },
    /// **Tier 3′: whether a face passes through an edge's material wedge
    /// is undecided.** An edge lies in a face of its own solid, and the
    /// side reading of the two ([`Self::FaceThroughEdgeWedge`]'s) could
    /// not be taken: `why` says why.
    FaceThroughEdgeWedgeUndecided {
        /// The edge.
        edge: EdgeKey,
        /// The face it lies in.
        face: FaceKey,
        /// Where the two were read, as coordinates.
        witness: String,
        /// Why the reading was not taken; the finding renders it with
        /// its recourse.
        why: crate::link::TouchUnread,
    },
    /// **Tier 3′: two coincident edges' material wedges overlap.** Two
    /// line edges overlap along their line, the overlap backed, and on
    /// decided readings at the middle of their shared span a sheet or
    /// the interior of one wedge lies strictly inside the other. The
    /// material sectors on one line are disjoint (D1,
    /// `crates/topo/README.md` tier 3), so no record makes this valid.
    CoincidentWedgesOverlap {
        /// The two edges, in arena order.
        edges: [EdgeKey; 2],
        /// Where the two were read, as coordinates.
        witness: String,
    },
    /// **Tier 3′: whether two coincident edges' material wedges overlap
    /// is undecided.** The overlap is backed, and the side reading of
    /// the two ([`Self::CoincidentWedgesOverlap`]'s) could not be taken:
    /// `why` says why.
    CoincidentWedgesOverlapUndecided {
        /// The two edges, in arena order.
        edges: [EdgeKey; 2],
        /// The one of them whose wedge has no reading; `None` where a
        /// sign comparing the two landed in band.
        unread: Option<EdgeKey>,
        /// Where the two were read, as coordinates.
        witness: String,
        /// Why the reading was not taken; the finding renders it with
        /// its recourse.
        why: crate::link::TouchUnread,
    },
    /// **Tier 3′: a solid's boundary crosses itself at a point where it
    /// touches itself.** On decided readings the solid's faces through
    /// the point bound no one material there: two of its sheets cross,
    /// or a region about the point lies behind one face bordering it and
    /// in front of another (D1, `crates/topo/README.md` tier 3), so no
    /// record makes this valid.
    BoundaryCrossesItself {
        /// The solid.
        solid: SolidKey,
        /// The point, as coordinates.
        witness: String,
    },
    /// **Tier 3′: whether a solid's boundary crosses itself at a point
    /// where it touches itself is undecided.** The reading of
    /// [`Self::BoundaryCrossesItself`] could not be taken: `why` says
    /// why.
    BoundaryCrossesItselfUndecided {
        /// The solid.
        solid: SolidKey,
        /// The point, as coordinates.
        witness: String,
        /// Why the reading was not taken; the finding renders it with
        /// its recourse.
        why: crate::link::TouchUnread,
    },
    /// Tier 3′: the census read a point at an arc's end that lies
    /// definitely off both of its edge's corners, on a body tier 3 passed
    /// at the same band, which pins every carrier end within the zero
    /// band of its corner. The kernel's two readings of one end disagree
    /// (certification's against the boundary walk's, which part by
    /// rounding alone), so this is a defect to report, never a reading
    /// of the geometry.
    ArcEndOffCorner {
        /// The face whose boundary the census read.
        face: FaceKey,
        /// The arc's ends against its edge's corners.
        gaps: Box<crate::contain::ArcEndGaps>,
    },
    /// Tier 3′ (the census's instance-containment arm): one instance's
    /// material contains a vertex of another's — an interference fit,
    /// DECIDED by the material test and not undecidable. A vertex
    /// strictly inside another instance's material is an overlap of
    /// the two materials by itself (`census.rs` arm 2 states what the
    /// arm probes and why). No record answers for this finding; between
    /// two copies at rest the assembly layer reports it as an
    /// interference finding.
    InstanceInterference {
        /// The instance whose material holds the witness. Nothing about
        /// size or nesting is implied: the arm probes both instances'
        /// vertices against the other's material, and a container's
        /// own vertex inside the part it surrounds is reported with the
        /// part as `outer`.
        outer: SolidKey,
        /// The instance that owns the witness.
        inner: SolidKey,
        /// `inner`'s first vertex in arena order found strictly inside
        /// `outer`'s material.
        witness: VertexKey,
    },
    /// Tier 3′ (the census's instance-containment arm): a face of one
    /// instance and a face of another lie on one carrier, facing the same
    /// way, and their interiors meet over an area — an interference fit
    /// DECIDED by the faces, and not undecidable. Each face has its
    /// solid's material on its inner side, so both solids hold the
    /// material under every interior point the faces share: the two
    /// materials overlap there, though no vertex of either need lie
    /// strictly inside the other (two coincident copies, or one nested
    /// flush in another). The touches of cells bounding the two faces
    /// that lie in the closure of their shared area are the pair's, and
    /// report nothing of their own. No record answers for this finding;
    /// between two copies at rest the assembly layer reports it as an
    /// interference finding.
    SameSideInterference {
        /// The face of one instance.
        a: FaceKey,
        /// The face of the other, on `a`'s carrier and facing its way.
        b: FaceKey,
    },
    /// Tier 3′ (the census's instance-containment arm): two instances
    /// touch, and the local analysis of the touch ([`crate::link`]'s
    /// `rest::judge`) decides, on decided readings, that their
    /// materials' interiors meet there — an interference fit DECIDED at
    /// the touch, though no vertex of either need lie strictly inside the
    /// other, no edge pierce a face and no face pair share a plane. The
    /// interiors are open, so they share a positive volume. No record
    /// answers for this finding; between two copies at rest the assembly
    /// layer reports it as an interference finding.
    TouchInterference {
        /// The cell of one instance the touch names.
        a: crate::Cell,
        /// The cell of the other.
        b: crate::Cell,
        /// Where the touch was read, as coordinates.
        witness: String,
    },
    /// Tier 3′ (D1 tier 3, C4): two faces of one solid on carriers whose
    /// closed-form tangent locus runs strictly through both faces'
    /// interiors, with the solid's material in the crescent between them
    /// (a bore tangent to a face from inside). Such a locus carries two
    /// coincident cusp edges, wedge 0, one per cusp, and this body has
    /// none there: a defect of the body, which no contact record answers
    /// for. Found by the same-solid sweep for a pair that shares no edge
    /// and no record, and read so by the confirm of a face–face record
    /// naming the pair.
    CuspEdgesMissing {
        /// One face through the line.
        a: FaceKey,
        /// The other.
        b: FaceKey,
        /// A point on the line within both faces' extents along it,
        /// read after "at" in the message.
        witness: String,
    },
    /// Tier 3′ (D1 tier 3, C4): two faces of one solid touch along the
    /// closed-form tangent locus both their carriers derive, with their
    /// outward normals agreeing there, or agreeing at one sample and
    /// opposing at another (`contact::TangentRuling`). The solid's
    /// material then lies on both sides of a face along the locus: a
    /// defect of the body, which no contact record answers for. Found by
    /// the same-solid sweep for a pair that shares no edge and no record,
    /// and read so by the confirm of a face–face record naming the pair.
    /// The sibling of
    /// [`Self::CuspEdgesMissing`], whose crescent both materials hold.
    MaterialOnBothSides {
        /// One face through the line.
        a: FaceKey,
        /// The other.
        b: FaceKey,
        /// A point on the line within both faces' extents along it,
        /// read after "at" in the message.
        witness: String,
        /// The tangent table's ruling: the senses' row, or mixed sides.
        ruling: crate::contact::TangentRuling,
    },
    /// An entity holds a topology key that does not resolve in its arena.
    /// Reported once per occurrence (a parent listing the same dangling
    /// key twice yields two errors).
    DanglingTopology {
        /// The entity holding the dangling reference.
        from: EntityId,
        /// The dangling key (wrapped with its kind; it resolves to
        /// nothing).
        to: EntityId,
    },
    /// An entity holds a geometry key that does not resolve in its arena.
    DanglingGeometry {
        /// The entity holding the dangling reference.
        from: EntityId,
        /// The dangling geometry key.
        to: GeomRef,
    },
    /// `next(half_edge).prev != half_edge` — the doubly-linked cycle is
    /// torn between this half-edge and its successor.
    NextPrevMismatch {
        /// The half-edge whose successor does not point back.
        half_edge: HalfEdgeKey,
    },
    /// Walking `next` from the loop's `Cycle::first` failed to return to
    /// it within the arena bound (the walk wandered into a cycle not
    /// containing its start — always accompanied by the
    /// [`NextPrevMismatch`](Self::NextPrevMismatch) that made `next`
    /// non-injective).
    LoopCycleOverrun {
        /// The loop whose cycle does not close.
        loop_: LoopKey,
    },
    /// A half-edge reached by a loop's cycle has `parent_loop` pointing
    /// elsewhere.
    ParentLoopMismatch {
        /// The half-edge with the wrong back-pointer.
        half_edge: HalfEdgeKey,
        /// The loop whose cycle actually reaches it.
        owner: LoopKey,
    },
    /// A half-edge that its own `parent_loop`'s boundary does not reach:
    /// the parent's cycle closed without it, or the parent is an
    /// [`LoopBoundary::Empty`] loop (which reaches nothing).
    UnreachableHalfEdge {
        /// The unreachable half-edge.
        half_edge: HalfEdgeKey,
    },
    /// An edge whose two half-edge slots hold the same key — an edge
    /// must have two distinct halves.
    EdgeHalvesIdentical {
        /// The degenerate edge.
        edge: EdgeKey,
    },
    /// An edge slot's half-edge does not point back to the edge via
    /// `.edge`.
    EdgeSlotBackpointerMismatch {
        /// The claiming edge.
        edge: EdgeKey,
        /// The claimed half-edge whose `.edge` points elsewhere.
        half_edge: HalfEdgeKey,
    },
    /// A half-edge no edge slot claims (every half-edge must be exactly
    /// one edge's plus or minus half).
    HalfEdgeUnclaimed {
        /// The unclaimed half-edge.
        half_edge: HalfEdgeKey,
    },
    /// A half-edge claimed by more than one edge slot, counting
    /// multiplicity (an edge claiming it in both slots reports 2).
    HalfEdgeMultiplyClaimed {
        /// The multiply-claimed half-edge.
        half_edge: HalfEdgeKey,
        /// How many edge slots claim it (≥ 2).
        claims: usize,
    },
    /// An edge whose halves do not traverse it in opposite directions:
    /// `end(he_plus) != start(he_minus)` or
    /// `end(he_minus) != start(he_plus)`.
    EdgeNotAntiparallel {
        /// The misoriented edge.
        edge: EdgeKey,
    },
    /// A vertex's `emanating` half-edge does not start at the vertex.
    EmanatingStartMismatch {
        /// The vertex.
        vertex: VertexKey,
        /// Its `emanating` half-edge (which starts elsewhere).
        emanating: HalfEdgeKey,
    },
    /// A vertex with an `emanating` half-edge that is also the lone
    /// vertex of one or more empty loops — a lone vertex must have no
    /// half-edges (`emanating: None`).
    EmptyLoopVertexWithEmanating {
        /// The doubly-anchored vertex.
        vertex: VertexKey,
        /// How many empty loops hold it (≥ 1).
        empty_loops: usize,
    },
    /// A vertex with `emanating: None` at which half-edges nevertheless
    /// start — a lone vertex must have none.
    LoneVertexWithIncidence {
        /// The vertex claiming to be lone.
        vertex: VertexKey,
        /// How many half-edges start at it (≥ 1).
        incident: usize,
    },
    /// Walking the vertex orbit (`next(mate(he))`) from `emanating`
    /// failed to return to it within the arena bound (always accompanied
    /// by the chain/bijection error that broke the orbit permutation).
    VertexOrbitOverrun {
        /// The vertex whose orbit does not close.
        vertex: VertexKey,
    },
    /// The vertex orbit visited a half-edge that does not start at the
    /// vertex — the orbit permutation is crossing between vertices.
    OrbitForeignMember {
        /// The vertex whose orbit was walked.
        vertex: VertexKey,
        /// The visited half-edge that starts elsewhere.
        half_edge: HalfEdgeKey,
    },
    /// The vertex orbit closed but did not visit every half-edge
    /// starting at the vertex: the incident half-edges fall into more
    /// than one orbit — a non-manifold vertex (the "bowtie" case).
    SplitVertexOrbit {
        /// The non-manifold vertex.
        vertex: VertexKey,
        /// How many half-edges the closed orbit visited.
        orbit: usize,
        /// How many half-edges start at the vertex (> `orbit`).
        incident: usize,
    },
    /// A face listing its outer loop among its rings — `outer` is
    /// excluded from `rings` by construction (see [`crate::Face`]).
    OuterListedAsRing {
        /// The offending face.
        face: FaceKey,
    },
    /// A spine back-pointer (`loop.face`, `face.shell`, `shell.solid`)
    /// that does not match the entity's actual (unique) owner.
    BackPointerMismatch {
        /// The entity with the wrong back-pointer.
        child: EntityId,
        /// What the back-pointer stores.
        stored: EntityId,
        /// The parent that actually owns the child.
        owner: EntityId,
    },
    /// A spine entity nothing anchors: a shell in no solid, a face in no
    /// shell, a loop in no face (outer or ring), or a vertex at which no
    /// half-edge starts and which no empty loop holds.
    OrphanEntity {
        /// The unreferenced entity.
        entity: EntityId,
    },
    /// A shell, face, or loop referenced more than once by its parent
    /// kind (the containment spine is a tree of ownership down to
    /// loops), or an empty-loop vertex held by more than one empty loop.
    /// Multiplicity counts: one parent listing a child twice reports 2.
    MultiplyOwned {
        /// The multiply-referenced child.
        child: EntityId,
        /// How many owning references were found (≥ 2).
        owners: usize,
    },
    /// A geometry-arena entry no entity references. An error, not a
    /// warning: bodies are values built by operators, and nothing should
    /// leak (see the [module docs](self)).
    OrphanGeometry {
        /// The unreferenced geometry entry.
        geometry: GeomRef,
    },
    /// A finished body an isometry could not move
    /// ([`crate::FinishedBody::moved`]): the data map met a state the
    /// gate refuses (a reference that does not resolve, a null scaffold,
    /// a pending surface), which a finished body never holds, or an
    /// image it cannot restate ([`crate::TransformError::Unrestated`]).
    Unmovable {
        /// What the map met, as a clause.
        found: &'static str,
    },
    /// A solid with no shells. Defined by the operator set: `mvfs`
    /// births solid + shell + face together and `kvfs` retires them
    /// together, so a bare solid is operator-unreachable (module docs,
    /// check 9).
    SolidWithoutShells {
        /// The shell-less solid.
        solid: SolidKey,
    },
    /// A shell with no faces. Operator-unreachable, like
    /// [`SolidWithoutShells`](Self::SolidWithoutShells).
    ShellWithoutFaces {
        /// The face-less shell.
        shell: ShellKey,
    },
    /// An edge whose two halves' loops belong to faces in *different
    /// shells*. No Euler operator crosses shells, so this is
    /// operator-unreachable — the shell-partition/edge-adjacency
    /// coherence gap named by the PR 1 review (module docs, check 10).
    EdgeAcrossShells {
        /// The shell-crossing edge.
        edge: EdgeKey,
        /// The shell of the plus half's face.
        shell_plus: ShellKey,
        /// The shell of the minus half's face (≠ `shell_plus`).
        shell_minus: ShellKey,
    },
    /// A live topology entity with no D5 provenance record — every
    /// entity records its birth, so a missing record means the
    /// `SecondaryMap` was corrupted (module docs, check 12).
    MissingProvenance {
        /// The record-less entity.
        entity: EntityId,
    },
    /// A D5 provenance record whose entity is no longer live — the
    /// `SecondaryMap` leak a kill would cause by removing an entity
    /// without removing its record (module docs, check 12).
    LeakedProvenance {
        /// The dead entity the leaked record still names.
        entity: EntityId,
    },
    /// **Tier 2 only.** An empty loop on a body validated as a closed
    /// solid — construction scaffolding (the `mvfs`/`kemr` intermediate
    /// state) that must be resolved before a body is finished.
    ScaffoldingEmptyLoop {
        /// The empty loop.
        loop_: LoopKey,
    },
    /// **Tier 2 only.** A valence-1 vertex (the tip of a strut edge) on
    /// a body validated as a closed solid — construction scaffolding —
    /// on an edge that is not a wrap edge (a wrap edge's valence-1 end
    /// is its tip, [`wrap_tips`]).
    ScaffoldingStrutVertex {
        /// The valence-1 vertex.
        vertex: VertexKey,
    },
    /// **Tier 2 only.** A shell whose incidence complex has more than
    /// one connected component (c ≠ 1) on a body validated as a closed
    /// solid. Not implied by the other two tier-2 bans: promoting a
    /// detached cycle ring disconnects a shell with no empty loops and
    /// no struts anywhere (module docs).
    ShellDisconnected {
        /// The disconnected shell.
        shell: ShellKey,
        /// How many components its complex has (≥ 2).
        components: usize,
    },
    /// **Tier 1, pass 13 (M3 PR 1).** A null-scaffold curve entry
    /// (`crate::CurveGeom::NullScaffold`) is referenced by more than
    /// one edge: the F9 attribute is per-edge data, so sharing is a
    /// corrupt state (each null edge mints its own entry; zero
    /// references is pass 8's `OrphanGeometry` report).
    NullScaffoldShared {
        /// The multiply-referenced scaffolding entry.
        curve: CurveKey,
        /// How many edges reference it (≥ 2).
        edges: usize,
    },
    /// **Tier 1, pass 13 (M3 PR 1).** A null-face record's face key
    /// does not resolve — the `SecondaryMap` leak a face-killing
    /// operator would cause by removing a marked face without its
    /// record (the provenance-leak rule applied to F9 records).
    LeakedNullFaceRecord {
        /// The dead face key still carrying a record.
        face: FaceKey,
    },
    /// **Tier 1, pass 13 (M3 PR 1, review flag c).** A null-face
    /// record names a loop key that does not resolve in the loop
    /// arena — a loop-killing operator ran without scrubbing the
    /// record (the same leak rule as `LeakedNullFaceRecord`, applied
    /// to the record's named loops).
    StaleNullFaceLoop {
        /// The face whose record is stale.
        face: FaceKey,
        /// The named loop key that no longer resolves.
        named_loop: LoopKey,
    },
    /// **Tier 1, pass 13.** A null-face record names a live loop that
    /// is neither its face's outer loop nor one of its rings — an op
    /// moved the loop off the face without dropping the record. A null
    /// face is one face's two coincident loops (`crate::null`), so the
    /// record describes none. Which role each loop plays is not checked
    /// here.
    StaleNullFaceOwnership {
        /// The face whose record is stale.
        face: FaceKey,
        /// The named loop, live but not the face's own.
        named_loop: LoopKey,
    },
    /// **Tier 2 (M3 PR 1).** A null edge at rest: the edge's curve
    /// entry is `crate::CurveGeom::NullScaffold` — mid-surgery
    /// scaffolding (ch. 14/15 splitting/boolean transients) that must
    /// be consumed before a body rests.
    NullEdgeAtRest {
        /// The scaffolding edge.
        edge: EdgeKey,
    },
    /// **Tier 2 (M3 PR 1).** A null face at rest: the face carries an
    /// F9 loop-role record (`crate::construction::NullFacePair`) — mid-surgery
    /// scaffolding that must be consumed before a body rests.
    NullFaceAtRest {
        /// The marked face.
        face: FaceKey,
    },
}

/// The crossing rung's SIDE VERDICT for an
/// [`CensusContact::EdgeEdgeCross`] — deliberately three-valued, so no
/// bool may stand where this enum does. Exactly one variant backs; the
/// other two refuse, each its own way (`census.rs`'s `ee_cross_backed`
/// contract). [`SameSide`](Self::SameSide) is interpenetration
/// evidence: between two copies at rest the assembly layer reads it as
/// an interference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossingSideVerdict {
    /// The two faces' material lies on opposite sides of the shared
    /// carrier at the crossing — the legal in-contact-plane crossing
    /// (an overhanging seat), the backing verdict.
    OppositeSides,
    /// The material lies on ONE side: the crossing is transverse —
    /// interpenetration evidence. Refuses, naming this verdict.
    SameSide,
    /// The side question did not reach a verdict at a candidate that
    /// held the crossing: the dihedral or the sense algebra
    /// (`geom_brep::Tangency::pairing`) escalated in band.
    /// Escalated typed ([`ValidationError::CensusEscalated`]), never
    /// sampled, never a fake side verdict. A pair whose carriers are
    /// DEFINITELY transverse at the crossing never reaches this arm at
    /// all: the carrier screens refuse it silently first, because a
    /// question about "the shared carrier" has no subject there.
    Undecided,
}

/// A census-discovered coincidence between **distinct** entities (the
/// tier-3′ injectivity pass's finding kinds, M3 PR 6a). Interior means
/// strictly interior (endpoint/boundary coincidences surface through
/// the vertex-level kinds instead — one finding per configuration
/// class, deterministically).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(CensusContactKind), vis(pub(crate)), derive(strum::EnumIter))
)]
pub enum CensusContact {
    /// Two distinct vertices at one position.
    VertexVertex {
        /// The lower-arena-order vertex.
        a: VertexKey,
        /// The other vertex.
        b: VertexKey,
    },
    /// A vertex on a face's interior (off the face's boundary).
    VertexOnFace {
        /// The resting vertex.
        vertex: VertexKey,
        /// The face.
        face: FaceKey,
    },
    /// A vertex on an edge's interior. Backed by its `(vertex, edge)`
    /// record (a join leaves one where it joins a v-v record's vertex
    /// away; the boolean lane refines the event into v-v records
    /// instead), or by the face rung: a declared face pair holding the
    /// vertex on one boundary and the edge on the other (census module
    /// docs, D4). Unbacked, it is a defect.
    VertexOnEdge {
        /// The resting vertex.
        vertex: VertexKey,
        /// The edge.
        edge: EdgeKey,
    },
    /// An edge piercing a face transversally at both interiors — a
    /// transverse dive, interpenetration at rest, which no record
    /// backs. Between two copies the assembly layer reports it as an
    /// interference finding.
    EdgeFacePierce {
        /// The piercing edge.
        edge: EdgeKey,
        /// The pierced face.
        face: FaceKey,
    },
    /// Two edges crossing at both interiors (coplanar or skew-with-
    /// contact). Backed by its edge-edge record (a join leaves one where
    /// it joins both vertices of a v-v record away), or at the census's
    /// unified strength when the crossing lies in a declared pair's
    /// verified overlap region
    /// with material on opposite sides of the shared carrier (an
    /// overhanging seat — `census.rs`'s crossing rung); otherwise a
    /// hard finding, the refusal naming the side verdict where a
    /// region-holding pair answered one.
    EdgeEdgeCross {
        /// The lower-arena-order edge.
        a: EdgeKey,
        /// The other edge.
        b: EdgeKey,
        /// The crossing rung's side verdict, where a declared,
        /// region-holding pair answered one; `None` where no pair
        /// answered for the crossing point.
        side: Option<CrossingSideVerdict>,
    },
    /// Two collinear edges overlapping on a positive-length segment
    /// (certifiable via the D3 bounding-record reconstruction).
    EdgeEdgeOverlap {
        /// The lower-arena-order edge.
        a: EdgeKey,
        /// The other edge.
        b: EdgeKey,
    },
    /// An edge lying in a face's plane with a positive-length
    /// sub-segment inside the face region (certifiable via D3).
    EdgeFaceOverlap {
        /// The resting edge.
        edge: EdgeKey,
        /// The face.
        face: FaceKey,
    },
    /// Two faces of one solid on distinct carriers touching along their
    /// tangent line through both interiors, the crescent between them
    /// void (CONTACT-DESIGN C2's same-solid discovery, C3's curve touch),
    /// carried as the kernel contact finding of class `Tangent`.
    FaceFaceTangent {
        /// What was found: the face pair, its class (`Tangent`), and
        /// the verdict the jet schedule read along the line.
        finding: crate::contact::ContactFinding,
    },
    /// Two curved faces on ONE carrier with opposed senses whose trim
    /// regions definitely overlap in the shared chart (M9-2's
    /// conformal face-pair arm) — carried as the kernel contact
    /// FINDING, so the refusal quotes exactly the declaration that
    /// would verify (M9-1's layering ruling: one vocabulary
    /// end-to-end).
    ConformalPatch {
        /// What was found: the face pair, its class (`Rest`), and the
        /// definite verdict the arm's doors reported.
        finding: crate::contact::ContactFinding,
    },
}

/// Prose, not `Debug` guts: this payload is quoted verbatim into
/// [`ValidationError::UnrecordedContact`]'s message, which every façade
/// pastes as the refusal a user reads. The arena keys stay `{:?}` —
/// tuple-shaped, and the key IS the name a caller resolves — while the
/// enum's own struct-variant braces do not reach the message.
impl fmt::Display for CensusContact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // In words, without the keys: the typed fields carry them.
        match self {
            Self::VertexVertex { .. } => f.write_str("two vertices at one position"),
            Self::VertexOnFace { .. } => f.write_str("a vertex lying on a face"),
            Self::VertexOnEdge { .. } => f.write_str("a vertex lying on an edge"),
            Self::EdgeFacePierce { .. } => f.write_str("an edge passing through a face"),
            Self::EdgeEdgeCross { .. } => f.write_str("two edges crossing"),
            Self::EdgeEdgeOverlap { .. } => f.write_str("two edges overlapping along a length"),
            Self::EdgeFaceOverlap { .. } => f.write_str("an edge lying in a face along a length"),
            Self::FaceFaceTangent { .. } => f.write_str("two faces touching along a line"),
            Self::ConformalPatch { finding } => write!(
                f,
                "two faces lying against each other (a {} contact)",
                finding.pair.class.name()
            ),
        }
    }
}

/// A contact record the census could not confirm (tier 3′).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(StaleDeclarationKind), vis(pub(crate)), derive(strum::EnumIter))
)]
pub enum StaleDeclaration {
    /// A v-v record whose vertices are dead, equal, or not coincident.
    VertexVertex {
        /// The record's A-side vertex.
        a: VertexKey,
        /// The record's B-side vertex.
        b: VertexKey,
    },
    /// A v-on-f record whose vertex is dead / face dead / vertex not
    /// resting on the face interior.
    VertexOnFace {
        /// The record's vertex.
        vertex: VertexKey,
        /// The record's face.
        face: FaceKey,
    },
    /// A v-on-e record whose vertex or edge is dead, whose vertex ends
    /// the edge, or whose vertex does not rest on the edge's interior.
    VertexOnEdge {
        /// The record's vertex.
        vertex: VertexKey,
        /// The record's edge.
        edge: crate::entity::EdgeKey,
    },
    /// An e-e record whose edges are dead or one, or whose interiors
    /// neither cross nor overlap.
    EdgeEdge {
        /// One of the record's edges.
        a: crate::entity::EdgeKey,
        /// The other.
        b: crate::entity::EdgeKey,
    },
    /// An edge-face record whose edge or face is dead, or whose
    /// interiors no longer meet.
    EdgeFace {
        /// The record's edge.
        edge: crate::entity::EdgeKey,
        /// The record's face.
        face: FaceKey,
    },
    /// A patch-granularity record whose faces are dead or whose trim
    /// regions definitely no longer overlap in the shared chart
    /// (overlap Empty ⇒ stale, C3's letter).
    Patch {
        /// The record's A-side face.
        face_a: FaceKey,
        /// The record's B-side face.
        face_b: FaceKey,
    },
}

/// Prose, not `Debug` guts, for the same reason
/// [`CensusContact`]'s rendering is: this payload is quoted into
/// [`ValidationError::StaleContactDeclaration`]'s user-facing message.
/// Each arm names the record's GRANULARITY — which KIND of record went
/// stale. Which record it is rides in the typed fields, and at the
/// viewer the at-rest refusal's attribution names the mate that made
/// it, where a mate did.
impl fmt::Display for StaleDeclaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // In words, without the keys: the typed fields carry them.
        f.write_str(match self {
            Self::VertexVertex { .. } => "a recorded vertex-to-vertex contact",
            Self::VertexOnFace { .. } => "a recorded vertex-on-face contact",
            Self::VertexOnEdge { .. } => "a recorded vertex-on-edge contact",
            Self::EdgeEdge { .. } => "a recorded edge-to-edge contact",
            Self::EdgeFace { .. } => "a recorded edge-on-face contact",
            Self::Patch { .. } => "a recorded face-to-face contact",
        })
    }
}

/// Which of check 4's decisions at an edge a
/// [`ValidationError::SliverDihedral`] could not take: the closed type
/// its ending is matched on (D4 ¶1 (i)).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// A Rust caller can already name and match it — `pncad` re-exports
/// `topo` whole — so what the prelude list would add is the CUR3
/// property row `carried_refusal_payloads_are_matchable_through_the_prelude`
/// extended to cover it, and a Python word beside the arm on
/// `ValidationError.findings`. Both are the façade crate's to write
/// (`work/bind/wedge-check-is-a-rung-under-sliver-dihedral.md`), and
/// publishing the name without them would add a subject to that rule
/// with no row to check it.
///
/// **The falsifier is a Python caller who must tell an undecided wedge
/// angle from an undecided second-order separation or material side**:
/// their recourses differ, and today that caller reads which one out of
/// the sentence. When the façade carries the check, delete this
/// paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WedgeCheck {
    /// The folded lever arm the first-order wedge is metered at: whether
    /// the edge is [`geom_brep::DIHEDRAL_ARM_CLAUSE`]
    /// ([`geom_brep::DIHEDRAL_ARM`]).
    Arm,
    /// A spline face's normal at a station of the edge: defined and
    /// continuous there, read off the face's chart
    /// ([`geom_brep::WedgeRung::Normal`]).
    Normal,
    /// A spline face with no image of the edge on its chart, where the
    /// kernel holds no chart point to read its normal at
    /// ([`geom_brep::WedgeRung::Image`]): a kernel gap, not a defect.
    Image,
    /// What every station beside a spline face agrees on, carried across
    /// the spans between them, where the faces' normal bound does not
    /// carry a crease over some span, or a tangency, which no span carries
    /// ([`geom_brep::WedgeRung::Span`]): a kernel gap, the bound's slack or
    /// a turn between stations. Check 4 reads it
    /// as no class and no finding (the edge stays unmarked); a door that
    /// needs the class refuses with it.
    Span,
    /// The first-order wedge between the faces' tangent planes, metered
    /// at a definitely positive arm: a crease or a smooth join.
    Dihedral,
    /// On an edge creased at a station, whether the crease there is
    /// convex or concave.
    Sign,
    /// On a definitely-smooth edge, whether the faces separate at second
    /// order (the surfaces determine the locus) or not.
    SecondOrder,
    /// On a definitely-smooth edge, whether the faces' outward normals
    /// are aligned or opposed ([`geom_brep::MATERIAL_PAIRING`]): in band,
    /// or decided zero over an arm too short to read a side.
    MaterialPairing,
    /// On a definitely-smooth edge, which end of the wedge opposed faces
    /// make, where the side read after the decisions before it came out
    /// definite reads undecided (stations whose ends differ are a
    /// [`ValidationError::MixedDihedral`]).
    MaterialSide,
}

/// Check 4's finding for an edge whose wedge escalated at a station: an
/// arm the gate decided collapsed is a verdict of its own
/// ([`ValidationError::NoDihedralArm`]); anything undecided is a sliver
/// of the rung that escalated.
pub(crate) fn dihedral_finding(
    edge: EdgeKey,
    escalation: geom_brep::WedgeEscalation,
) -> ValidationError {
    match escalation.collapsed_arm() {
        Some(verdict) => ValidationError::NoDihedralArm { edge, verdict },
        None => ValidationError::SliverDihedral {
            edge,
            check: WedgeCheck::of_rung(escalation.rung()),
            cause: escalation.diag(),
        },
    }
}

impl WedgeCheck {
    /// The check a wedge escalation names, one for one with the rung of
    /// the whole-edge fold ([`geom_brep::edge_wedge_over`]) that
    /// escalated.
    const fn of_rung(rung: geom_brep::WedgeRung) -> Self {
        match rung {
            geom_brep::WedgeRung::Normal => Self::Normal,
            geom_brep::WedgeRung::Image => Self::Image,
            geom_brep::WedgeRung::Span => Self::Span,
            geom_brep::WedgeRung::Arm => Self::Arm,
            geom_brep::WedgeRung::Wedge => Self::Dihedral,
            geom_brep::WedgeRung::Sign => Self::Sign,
            geom_brep::WedgeRung::Pairing => Self::MaterialPairing,
            geom_brep::WedgeRung::Bend => Self::SecondOrder,
            geom_brep::WedgeRung::End => Self::MaterialSide,
        }
    }

    /// What could not be decided, in the words of a person at the viewer.
    fn lead(self) -> &'static str {
        match self {
            Self::Arm => geom_core::undecided!(concat!(
                "whether an edge is ",
                geom_brep::dihedral_arm_clause!()
            )),
            Self::Normal => geom_core::undecided!(
                "whether a spline face at an edge has one normal there, off its chart's \
                 creases and irregular points"
            ),
            Self::Image => {
                "where an edge lies on a spline face's chart could not be read: the kernel \
                 holds no image of the edge there"
            }
            Self::Span => {
                "whether a spline face meets its neighbour the same way along an edge between \
                 the points it is read at could not be read: the kernel holds no bound across \
                 those spans"
            }
            Self::Dihedral => {
                concat!(
                    geom_core::undecided!("the angle between two faces at an edge"),
                    " (a sliver)"
                )
            }
            Self::Sign => {
                geom_core::undecided!(
                    "whether two faces at an edge meet at a convex or a concave corner"
                )
            }
            Self::SecondOrder => {
                geom_core::undecided!(
                    "whether two faces meeting smoothly at an edge curve apart there"
                )
            }
            Self::MaterialPairing => {
                geom_core::undecided!(geom_brep::material_pairing_clause!())
            }
            Self::MaterialSide => {
                "which side of an edge the material of its two smoothly meeting faces lies \
                 on could not be read consistently along it"
            }
        }
    }

    /// **This decision's one ending for an undecided `cause`**, as the
    /// decision that picks it: what the finding's words render at rest
    /// and its standing reads ([`ValidationError::refusal`]).
    pub(crate) fn end(self, cause: &Indeterminate) -> geom_brep::recourse::End<'_> {
        use geom_brep::recourse::End;
        let arm = RefusedArm::Undecided(cause);
        match self {
            Self::Arm => End::Sized(geom_brep::DIHEDRAL_ARM, arm),
            // The kernel's reading of the chart at the station: a point
            // near an irregular one by a one-point estimate, two lines
            // near it, a closure or another sheet in band. None proves
            // the body bad, and no size of the wedge moves it.
            Self::Normal => End::NotYet(arm),
            // No image to read: a limit of the kernel, which no size moves.
            Self::Image => End::NotYet(arm),
            // No bound across the spans yet: a limit of the kernel.
            Self::Span => End::NotYet(arm),
            Self::Dihedral => End::Sized(WEDGE, arm),
            // A corner's class decided, its sign did not: the signed
            // wedge has the class's magnitude wherever the walk runs along
            // the crease, so it reaches the band only where the edge's
            // curve leaves the faces' crossing — a body built wrong.
            Self::Sign => End::Defect,
            Self::SecondOrder => End::Sized(SEPARATION, arm),
            Self::MaterialPairing => End::Sized(geom_brep::MATERIAL_PAIRING, arm),
            // A side read after the decisions before it came out
            // definite: no margin of its own gives a size or a lever.
            Self::MaterialSide => End::Defect,
        }
    }
}

/// The first-order wedge at an edge: a form selection that passes on a
/// crease (positive) and on a smooth join (zero), and refuses only in
/// band.
const WEDGE: SizedDecision = SizedDecision {
    lever: geom_core::move_lever!("so the faces meet either clearly creased or clearly smooth"),
    size: "angle",
    passes: SizedPass::NonNegative,
    side: RefusedSide::Lever,
    no_size: None,
};

/// On a smooth edge, the faces' second-order separation: passes when
/// they curve apart (positive) and when they do not (zero), and refuses
/// only in band.
const SEPARATION: SizedDecision = SizedDecision {
    lever: geom_core::move_lever!(
        "so the faces either clearly curve apart where they touch or \
            clearly share their curvature there"
    ),
    size: "curvature difference",
    passes: SizedPass::NonNegative,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The move a tie's refusal names: [`TIE`]'s lever and
/// [`crate::TieRefused::CurveAlike`]'s recourse.
macro_rules! tie_move {
    () => {
        "so the two edges either clearly leave the vertex in different directions or \
         clearly curve apart along the one they share"
    };
}

/// The move a narrow pair's refusal names: [`NARROW`]'s lever and
/// [`crate::TieGap::Zero`]'s recourse.
macro_rules! narrow_move {
    () => {
        "so the two edges stand clearly apart along the shorter of them, or clearly leave \
         the vertex in different directions"
    };
}

/// At a tied vertex, the two sides' second-order parting: passes where
/// they curve apart, refuses in band; its lever is the relative
/// curvature's reciprocal ([tolerance.epsilon]).
const TIE: SizedDecision = SizedDecision {
    lever: geom_core::move_lever!(tie_move!()),
    size: "curvature difference",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// At a vertex two edges meet at, how far apart they stand along the
/// shorter, a lune's width where the two meet again: passes where clearly
/// apart, refuses in band; its lever is the pose.
const NARROW: SizedDecision = SizedDecision {
    lever: geom_core::move_lever!(narrow_move!()),
    size: "width",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

impl crate::TieRefused {
    /// **The ending of a tie's refusal, as the decision that picks it**
    /// ([`ValidationError::TiedVertexUnread`]'s words read it at rest, and
    /// [`crate::TieRefused::refusal`] its class):
    ///
    /// - a parting or a width in band ends as [`TIE`] or [`NARROW`] gives
    ///   it, ranked by its margin;
    /// - a curvature that did not read is a defect;
    /// - two sides that curve alike, or stay within the zero of each other
    ///   along the shorter, end in their move and stand unbuilt (row 2): no
    ///   act reads two curves alike as one, nor a lune narrower than the
    ///   zero. A Zero that stands so is the tie's own; a dihedral arm's
    ///   Zero is [`geom_brep::DIHEDRAL_ARM`]'s, read as that decision ends
    ///   it ([`ValidationError::NoDihedralArm`]).
    pub(crate) fn end(&self) -> geom_brep::recourse::End<'_> {
        use geom_brep::recourse::End;
        match self {
            Self::InBand(source) => End::Sized(TIE, RefusedArm::Undecided(source)),
            Self::Narrow(crate::TieGap::InBand(source)) => {
                End::Sized(NARROW, RefusedArm::Undecided(source))
            }
            Self::Unread => End::Defect,
            Self::CurveAlike => End::Text(
                geom_core::move_recourse!(tie_move!()).into(),
                Ok(Refusal::Limit),
            ),
            Self::Narrow(crate::TieGap::Zero) => End::Text(
                geom_core::move_recourse!(narrow_move!()).into(),
                Ok(Refusal::Limit),
            ),
        }
    }
}

/// The ending a kernel defect gets: nothing the user can change in
/// the model repairs a body whose structure a kernel operation (or a
/// damaged file) left wrong. A body at rest may have been read, so it
/// is the shared ending that names the file too.
const DEFECT: &str = geom_core::KERNEL_OR_FILE_DEFECT_ENDING;

/// The recourse for a tolerance that forms no usable band
/// ([`geom_brep::recourse::BAND_TOLERANCE_RECOURSE`]).
pub(crate) const TOLERANCE: &str = geom_brep::recourse::BAND_TOLERANCE_RECOURSE;

/// The recourse of the session box's refusals where the body or its
/// cover reaches past the box ([`ValidationError::OutsideSessionBox`],
/// [`ValidationError::SessionBoxUnshown`]): the box bounds the model,
/// not the tolerance, so the geometry moves. The one recourse is
/// geom-brep's, which certification's box refusals end in too.
pub(crate) const SESSION_BOX: &str = geom_brep::session_box::SESSION_BOX_RECOURSE;

/// **Why a face has no cover, read off the body**
/// ([`ValidationError::SessionBoxUncovered`]): the cover's own refusal
/// says the cause's class ([`crate::cover::FaceUncovered`]), and the
/// face's surface and boundary say which of the body's data it is, so
/// the refusal's sentence is true of the face it names.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph as its home). A Rust
/// caller can already name and match it, since `pncad` re-exports `topo`
/// whole. A prelude entry would add the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` for a new
/// payload and a Python word for each cause; both are the façade crate's
/// to write. Today a Python caller gets the finding's variant
/// (`session_box_uncovered`) and its sentence, which names the cause in
/// words.
///
/// **The falsifier is a Python caller who must tell a face with no
/// surface yet from a corrupt one** without reading the sentence. When
/// the façade carries the cause, delete this paragraph and the
/// disposition row with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UncoveredCause {
    /// The face has no surface yet: its slot is still pending the
    /// description a construction gives it.
    NotDescribed,
    /// The face's spline surface is described, and its control net holds
    /// a value that is not a number.
    PoisonedNet,
    /// The face's spline surface stores a control point that is not a
    /// finite number (an infinity: a net carrying poison is
    /// [`Self::PoisonedNet`]).
    InfiniteNet,
    /// The face's surface stores this datum, which is not a finite
    /// number (the first such, in the kind's datum order).
    Datum(geom::SurfaceKind, geom::SurfaceDatum),
    /// The face's surface has a datum or a computed point that is not a
    /// finite number, and no stored datum of it is one (a quantity its
    /// data compute overflows).
    Unnamed(geom::SurfaceKind),
    /// An edge of the face's boundary, on its unbounded surface, has no
    /// cover, for this reason.
    Edge(crate::cover::EdgeUncovered),
    /// A lone vertex of the face's boundary, on its unbounded surface,
    /// is not a finite point.
    LoneVertex,
    /// No loop of the face bounds it on its unbounded surface.
    NoLoop(geom::SurfaceKind),
}

impl UncoveredCause {
    /// **The cause of `face`'s having no cover**, `why`, read off `body`:
    /// the carrier's refusal first (a net's state, then a datum), else
    /// the boundary entity that left an unbounded carrier unread.
    #[must_use]
    pub(crate) fn of<T: Real>(
        body: &Body<T>,
        face: FaceKey,
        why: &crate::cover::FaceUncovered,
    ) -> Self {
        use crate::cover::BoundaryUnknown;
        use geom::cover::Unknown;
        // A face with no carrier reading is one whose slot is pending.
        let (Some(carrier), Ok(surface)) = (why.carrier(), body.proven_face(face).surface()) else {
            return Self::NotDescribed;
        };
        let kind = surface.kind();
        let carrier = carrier.unknowns();
        if carrier.iter().any(|(_, u)| *u == Unknown::PoisonedNet) {
            // The cover reads NaN and `±∞` in a net alike; the cause
            // tells them apart.
            return if surface.net_holds_poison() {
                Self::PoisonedNet
            } else {
                Self::InfiniteNet
            };
        }
        if carrier.iter().any(|(_, u)| *u == Unknown::NonFinite) {
            return poisoned_datums(surface)
                .first()
                .map_or(Self::Unnamed(kind), |&datum| Self::Datum(kind, datum));
        }
        match why.boundary().first() {
            Some(BoundaryUnknown::Edge(_, edge)) => Self::Edge(edge.clone()),
            Some(BoundaryUnknown::Vertex(_)) => Self::LoneVertex,
            None => Self::NoLoop(kind),
        }
    }

    /// **What the cause says, and its recourse**: a pending face, the
    /// placeholder's recourse (describe the surface); a described net or a
    /// datum that describes no shape, a lone vertex that is no point and a
    /// face no loop bounds, the defect ending; a boundary edge, its own
    /// standing ([`crate::cover::EdgeUncovered::refusal`]), a reading not
    /// built yet or a defect.
    fn words(&self) -> (String, &'static str) {
        match self {
            Self::NotDescribed => (
                "a face has no surface described yet: it is still pending the description a \
                 construction gives it"
                    .to_owned(),
                geom_brep::recourse::PLACEHOLDER_RECOURSE,
            ),
            Self::PoisonedNet => (
                "a face's surface description holds invalid numbers, so it describes no shape"
                    .to_owned(),
                DEFECT,
            ),
            Self::InfiniteNet => (
                "a face's surface description stores a control point that is not a finite \
                 number, so it describes no shape"
                    .to_owned(),
                DEFECT,
            ),
            Self::Datum(kind, datum) => (
                format!(
                    "{} face's surface stores {} that is {}, so it describes no shape",
                    with_article(kind.adjective()),
                    with_article(&datum_words(datum.name())),
                    poison_words(matches!(
                        datum,
                        geom::SurfaceDatum::Normal
                            | geom::SurfaceDatum::Axis
                            | geom::SurfaceDatum::URef
                    )),
                ),
                DEFECT,
            ),
            Self::Unnamed(kind) => (
                format!(
                    "{} face's surface computes a point that is not a finite number, so it \
                     describes no shape",
                    with_article(kind.adjective())
                ),
                DEFECT,
            ),
            Self::Edge(edge) => (
                format!("{edge}, on the boundary of a face, so the face's region is not bounded"),
                match edge.refusal() {
                    Ok(geom_core::ladder::Refusal::Limit) => geom_core::NOT_YET_ENDING,
                    _ => DEFECT,
                },
            ),
            Self::LoneVertex => (
                "a lone vertex on the boundary of a face is not a finite point, so the face's \
                 region is not bounded"
                    .to_owned(),
                DEFECT,
            ),
            Self::NoLoop(kind) => (
                format!(
                    "{} face has no loop that bounds it on its unbounded surface",
                    with_article(kind.adjective())
                ),
                DEFECT,
            ),
        }
    }
}

/// The subject of [`ValidationError::CensusEscalated`] on a pose.
pub(crate) const BODY_TOUCH_SUBJECT: &str = "whether two parts of the body touch";

/// The subject of [`ValidationError::CensusEscalated`] on a
/// span-precision predicate ([`crate::census::is_span_precision`]).
pub(crate) const SPAN_OVERLAP_SUBJECT: &str = "whether two long straight edges on one line overlap";

/// The subject of a contact certifier's escalation
/// ([`ContactRefusal::Escalated`]).
pub(crate) const FACES_TOUCH_SUBJECT: &str = "whether the faces touch";

/// [`ValidationError::CensusEscalated`]'s subject and recourse: two long
/// edges' ends read past their rounding are the precision limit, whose
/// recourse is no move apart; any other pose's is [`too_close`].
///
/// The recourse is one [`geom_brep::recourse::End`], which the finding's
/// standing reads too ([`ValidationError::refusal`]).
fn census_escalated_words(
    cause: &Indeterminate,
) -> (&'static str, geom_brep::recourse::End<'static>) {
    if crate::census::is_span_precision(cause.predicate) {
        (
            SPAN_OVERLAP_SUBJECT,
            geom_brep::recourse::End::Text(
                format!("Recourse: {}", crate::census::SPAN_PRECISION_RECOURSE).into(),
                Ok(Refusal::InBand),
            ),
        )
    } else {
        (BODY_TOUCH_SUBJECT, too_close(&cause.margin))
    }
}

/// **The recourse the census ends an in-band reading with**, its
/// family's own: [`ValidationError::CensusEscalated`]'s, and the contact,
/// chart-region and containment classifiers' on their escalations.
pub(crate) fn census_escalation_recourse(
    escalation: &crate::CensusEscalation,
) -> Cow<'static, str> {
    use crate::CensusDecision as D;
    let diag = escalation.cause;
    match escalation.decision {
        D::Touch | D::SpanOverlap => at_rest(census_escalated_words(&diag).1).into(),
        D::FacesTouch => classify_contact_lane(&ContactRefusal::Escalated { diag })
            .1
            .into(),
        D::RegionsOverlap => classify_chart_region(&ChartRegionError::Escalated(diag)).1,
        D::Containment {
            decision,
            escalation,
        } => {
            classify_contain(&ContainError::Escalated {
                decision,
                escalation,
                diag,
            })
            .1
        }
    }
}

/// The ending of a margin the band could not decide, where a coincidence
/// between two things has an object to declare: the shared menu
/// ([`geom_core::COINCIDENCE_RECOURSE`], which
/// `too_close_spells_the_shared_menu` holds this spelling to), or, for a
/// poisoned margin, the defect ending, as [`own_close`] gives it: no
/// declaration or move makes the margin readable.
fn too_close(margin: &geom_core::MarginDiag) -> geom_brep::recourse::End<'static> {
    own_close(
        margin,
        geom_brep::recourse::End::lever(geom_core::MOVE_RECOURSE),
    )
}

/// The ending of an undecided margin whose refusal does not carry which
/// of its site's decisions it is: `lever` alone, since no one decision's
/// margin gives a tolerance to tighten below (D4 ¶1 (i)), or, on a
/// poisoned margin ([`geom_core::MarginDiag::is_invalid`]: a NaN, or the
/// invalid margin a site mints where it has none to report), the defect
/// ending, since no lever makes the margin readable. `lever` is a site's
/// own, or [`too_close`]'s coincidence menu.
fn own_close(
    margin: &geom_core::MarginDiag,
    lever: geom_brep::recourse::End<'static>,
) -> geom_brep::recourse::End<'static> {
    if margin.is_invalid() {
        geom_brep::recourse::End::Defect
    } else {
        lever
    }
}

/// **A finding's own ending, in its words at rest**: the one spelling
/// of the at-rest door a finding's `write` reads its own decisions at,
/// outside the `write` that renders it.
fn at_rest(end: geom_brep::recourse::End<'_>) -> String {
    // reads-at: at_rest — the one spelling of the at-rest door a finding reads its decisions at
    end.render(Reading::AtRest)
}

/// [`ValidationError::RingContactEscalated`]'s ending.
fn hole_inside_end(margin: &geom_core::MarginDiag) -> geom_brep::recourse::End<'static> {
    own_close(margin, geom_brep::recourse::End::lever(HOLE_INSIDE))
}

/// [`ValidationError::RingPairContactEscalated`]'s ending.
fn holes_apart_end(margin: &geom_core::MarginDiag) -> geom_brep::recourse::End<'static> {
    own_close(margin, geom_brep::recourse::End::lever(HOLES_APART))
}

/// [`ValidationError::CycleSideUndecided`]'s ending.
fn cycles_nest_end(margin: &geom_core::MarginDiag) -> geom_brep::recourse::End<'static> {
    own_close(margin, geom_brep::recourse::End::lever(CYCLES_NEST))
}

/// [`ValidationError::PinchCornerEscalated`]'s ending: no lever of its
/// own, so a margin read is the scalar's limit.
fn pinch_corner_end(margin: &geom_core::MarginDiag) -> geom_brep::recourse::End<'static> {
    own_close(margin, undecided_scalar_end(margin))
}

/// A hole against its face's outline: the lever of check 9's contact
/// arms, whose refusals do not carry which of their gaps decided.
const HOLE_INSIDE: &str = "Recourse: move the hole so it lies strictly inside the outline";

/// The recourse for a face's loops that do not nest.
const CYCLES_NEST: &str = "Recourse: keep each hole strictly inside the outline and outside \
                           every other hole";

/// The recourse for two holes of one face that meet.
const HOLES_APART: &str = "Recourse: keep the holes apart, or make them one hole";

/// A census subject in words, without its keys (they ride in `Debug`).
fn subject_noun(subject: &CensusSubject) -> &'static str {
    match subject {
        CensusSubject::FacePair(..) => "a pair of faces",
        CensusSubject::Entity(e) => entity_noun(*e),
    }
}

fn entity_noun(e: EntityId) -> &'static str {
    match e {
        EntityId::Solid(_) => "a solid",
        EntityId::Shell(_) => "a shell",
        EntityId::Face(_) => "a face",
        EntityId::Loop(_) => "a loop",
        EntityId::HalfEdge(_) => "a half-edge",
        EntityId::Edge(_) => "an edge",
        EntityId::Vertex(_) => "a vertex",
    }
}

/// A stored datum in words, for a surface's and a carrier's alike:
/// derived from the field's own name (`geom::SurfaceDatum::name`,
/// `geom::CurveDatum::name`), underscores read as spaces, except where
/// the identifier is not a word a person would use.
fn datum_words(field: &'static str) -> Cow<'static, str> {
    match field {
        "u_ref" => "reference direction".into(),
        "dir" => "direction".into(),
        "major_radius" => "ring radius".into(),
        "minor_radius" => "tube radius".into(),
        "semi_u" => "semi-axis along the seam".into(),
        "semi_v" => "semi-axis across the seam".into(),
        "half_angle" => "half-angle".into(),
        "control" => "control net".into(),
        _ => field.replace('_', " ").into(),
    }
}

/// `words` with its indefinite article, read off its first letter
/// (every word these tables render is pronounced as spelled). Shared
/// with `query`'s rim refusal, which renders a curve kind's adjective.
pub(crate) fn with_article(words: &str) -> String {
    let article = match words.chars().next() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    };
    format!("{article} {words}")
}

/// **The recourse of a reading left undecided, where the decision has no
/// lever of its own** ([`ValidationError::PinchCornerEscalated`]): the
/// scalar's own, never the defect ending, which is for a stored
/// contradiction (an undecided reading may be on either side). Read over a box, a narrower box or the
/// symbolic scalar decides it ([`geom_brep::recourse::BOX_SCALAR_RECOURSE`]);
/// read at a point, in the band, the last resort.
fn undecided_scalar_end(margin: &geom_core::MarginDiag) -> geom_brep::recourse::End<'static> {
    geom_brep::recourse::End::last_resort(match margin.kind() {
        geom_core::MarginKind::Enclosure => geom_brep::recourse::BOX_SCALAR_RECOURSE,
        geom_core::MarginKind::Value | geom_core::MarginKind::Invalid => {
            geom_core::KERNEL_LIMIT_RECOURSE
        }
    })
}

/// A poisoned datum's defect in words: a direction that is not finite
/// or is the zero vector, or a number that is not finite.
fn poison_words(is_direction: bool) -> &'static str {
    if is_direction {
        "not finite, or is the zero vector"
    } else {
        "not a finite number"
    }
}

// The rendered-reason CLASSIFIERS below map a nested refusal onto the
// short reason and the one recourse a person at the viewer can act
// on. They classify, so each match is exhaustive (this enum's docs):
// a nested variant added upstream is placed here by hand. The nested
// refusal's own sentence — written for a library caller, naming the
// lane, the sample and the lever — rides whole in the payload and in
// its own `Display`.

/// The reason a refusal on a certified upper bound on a miss carries:
/// the certificate's bound on how far `$subject` exceeds the tolerance,
/// which says only that the certificate cannot show the description.
macro_rules! bound_reason {
    ($subject:literal) => {
        concat!(
            "the check's certified bound on how far ",
            $subject,
            " exceeds the tolerance"
        )
    };
}

fn classify_band(e: &BandError) -> &'static str {
    match e {
        BandError::InvalidValue { .. } => "a tolerance threshold is not finite and positive",
        BandError::InvalidLeverArm { .. } => "its lever arm is not finite and positive",
        BandError::Empty { .. } => "its zero threshold is not below its escalate threshold",
    }
}

/// Why limb 2 refused a carrier it has no certified net of, at rest:
/// the edge certificate's reason and a fitted row's alike.
const CARRIER_ENCLOSURE: &str = "the check cannot enclose a curve over part of its range, so it \
     cannot bound how far the curve strays from its faces between samples";

fn classify_certify(e: &CertifyError) -> (&'static str, Cow<'static, str>, Standing) {
    use geom_brep::AnalyticRung3Refusal as A;
    use geom_brep::PlaneNurbsRefusal as P;
    const MISMATCH: &str = "its stored description does not match its geometry";
    const BOUND: &str = bound_reason!("it strays from its faces");
    const KIND: &str = "the kernel cannot yet check an edge of this kind";
    const STRADDLES: &str =
        "its faces are not certainly crossing along it, so they do not fix where it runs";
    // The lead is this window's own.
    let why = match e {
        // An arc rim's refusal reads as its exact image's check where
        // that names a limb, and as its fitted path's otherwise, as its
        // decision does (`ArcRimRefusal::decision`).
        CertifyError::PlaneNurbs(P::ArcRim(geom_brep::ArcRimRefusal {
            iso, limb, bound, ..
        })) => {
            let limb = iso
                .and_then(geom_brep::PcurveCheck::incidence_limb)
                .unwrap_or(*limb);
            classify_certify(&CertifyError::PlaneNurbs(P::Limb {
                limb,
                margin: *bound,
            }))
            .0
        }
        CertifyError::OutsideSessionBox { .. } => "it reaches past the session box",
        CertifyError::PastRoundingReach { .. } => {
            "its carrier stores a length past the run's rounding reach"
        }
        CertifyError::SessionBoxUnshown { .. } => {
            "the kernel cannot bound it inside the session box"
        }
        CertifyError::SessionBoxUncovered { .. } => {
            "it has no cover, so the kernel cannot show it inside the session box"
        }
        CertifyError::StatedImageMissed { .. } => {
            "the chart image it states does not follow its carrier"
        }
        CertifyError::StatedImageUnsettled => {
            geom_core::undecided!("whether the chart image it states follows it")
        }
        CertifyError::PendingSurface { .. } => geom_brep::PENDING_SURFACE,
        CertifyError::ChartImageUnavailable { .. }
        | CertifyError::UnresolvedSurface { .. }
        | CertifyError::IntersectionSameSurface { .. }
        | CertifyError::WrapOnNonPeriodic
        | CertifyError::Row {
            refusal: geom_brep::RowRefusal::Image(_),
            ..
        }
        | CertifyError::PlaneNurbs(P::PcurveFit) => MISMATCH,
        // A row image's escalation reads as its decision's check, routed
        // as an arc rim's is (`RowRefusal::decision`).
        CertifyError::Row {
            refusal: geom_brep::RowRefusal::ImageEscalated { check, .. },
            ..
        } => certify_undecided(geom_brep::certify::arc_rim_check(*check)),
        CertifyError::Row {
            refusal: geom_brep::RowRefusal::ChartSpeed(r),
            ..
        } => chart_speed_reason(*r),
        // An incidence refusal, decided or escalated, reads its reason
        // off the one table, by what was read.
        CertifyError::Incidence(refusal) => incidence_reason(refusal.read()),
        CertifyError::NoGeneralLane { .. } => {
            "it is on its face but is none of the face's own curves, and the kernel cannot yet \
             write where such a curve sits on that face"
        }
        CertifyError::ResidualExceeded { check, .. } => {
            if check.bounds_a_miss() {
                BOUND
            } else {
                MISMATCH
            }
        }
        CertifyError::PlaneNurbs(P::Limb {
            limb: geom_brep::SsiLimb::ImageMiss,
            ..
        }) => {
            "it is on its spline face where the check looked, but the check's own image of it \
             there misses by more than the tolerance"
        }
        CertifyError::PlaneNurbs(P::Limb {
            limb: geom_brep::SsiLimb::HullSupChart | geom_brep::SsiLimb::HullValueChart,
            ..
        }) => bound_reason!(
            "it strays from its spline face, read through the check's own image of it on that \
             face,"
        ),
        // No producer writes a `Limb` of limb 3: the tube refuses as
        // `TubeStraddles` or `TubeNotOneArc`, whose reason this is.
        CertifyError::PlaneNurbs(P::Limb {
            limb: geom_brep::SsiLimb::Tube,
            ..
        }) => STRADDLES,
        CertifyError::PlaneNurbs(P::Limb { limb, .. }) => {
            if limb.check().bounds_a_miss() {
                BOUND
            } else {
                MISMATCH
            }
        }
        CertifyError::AnalyticRung3(A::Limb { .. }) => {
            if geom_brep::Rung3Limb::HullValue.check().bounds_a_miss() {
                BOUND
            } else {
                MISMATCH
            }
        }
        CertifyError::AnalyticRung3(A::KernelLimit { .. }) => {
            "the check's certified bound on how far it strays from its faces does not clear the \
             tolerance, the kernel's approximation limit"
        }
        CertifyError::AnalyticRung3(A::PastReach { .. }) => {
            "its curve lies past the reach within which a face's stored frame is read, the \
             kernel's approximation limit"
        }
        CertifyError::AnalyticRung3(A::NoOffsetBound { .. }) => {
            "its curve's distance from a face has no certified bound (it reaches a cone's \
             other nappe, or no chart of the face places it)"
        }
        CertifyError::AnalyticRung3(A::NoTubeEnclosure { .. }) => {
            "its curve lies within the tolerance of both faces, but the check cannot yet \
             enclose one face's gradient, so it cannot prove the curve is their one crossing"
        }
        CertifyError::IntervalNotForward {
            verdict: Refused::Zero(_),
        } => "its length is within the tolerance of zero",
        // A door reports a sign-certain span refusal as its input's
        // (`StatedInterval`), so the bare variants arrive only built by
        // hand, and read as the door's.
        CertifyError::StatedInterval {
            refused: geom_brep::StatedSpan::Forward(_),
        }
        | CertifyError::IntervalNotForward {
            verdict: Refused::Negative { .. },
        } => "its parameter interval does not run forward",
        CertifyError::StatedInterval {
            refused: geom_brep::StatedSpan::Winding(_),
        }
        | CertifyError::WindingExceeded => "its arc spans more than one full turn",
        CertifyError::PeriodicView(_) => {
            "its parameter interval is not a span of its closed spline the kernel can read"
        }
        CertifyError::NotTransverse { .. } | CertifyError::PlaneNurbs(P::NotTransverse { .. }) => {
            "its faces are tangent where its description says they cross"
        }
        CertifyError::TangentOrientationFlips { .. } => {
            "its surfaces' normals change from agreeing to opposing along it, where its \
             description says they are tangent all along it"
        }
        CertifyError::ArmCollapsed { .. } => {
            concat!("it is not ", geom_brep::dihedral_arm_clause!())
        }
        CertifyError::SpanMeterCollapsed { .. } => {
            "its spline's certified speed floor gives it no measurable length"
        }
        CertifyError::NotSecondOrderSeparated { .. } => {
            "its faces agree to second order, so they do not fix where it runs, which its \
             description says they do"
        }
        CertifyError::TubeNotSeparated { .. } => {
            "its faces are not certainly curving apart along it, so the check cannot prove they \
             fix where it runs, which its description says they do"
        }
        CertifyError::PlaneNurbs(P::FootPointInconclusive { .. }) => {
            "the check could not locate the curve on its spline face (the projection did not \
             converge)"
        }
        CertifyError::PlaneNurbs(P::CarrierDomain(_)) => {
            "its curve's parameter range cannot carry the curve's image on its spline face"
        }
        CertifyError::PlaneNurbs(P::ChartSpeed(r)) => chart_speed_reason(*r),
        CertifyError::PlaneNurbs(P::CarrierEnclosure(_))
        | CertifyError::AnalyticRung3(A::CarrierEnclosure(_)) => CARRIER_ENCLOSURE,
        CertifyError::Unimplemented
        | CertifyError::Row {
            refusal: geom_brep::RowRefusal::OffSide | geom_brep::RowRefusal::Singular,
            ..
        }
        | CertifyError::TangentCertificateUnsupported
        | CertifyError::TangentDriftUnargued { .. }
        | CertifyError::PlaneNurbs(P::Unsupported { .. })
        | CertifyError::AnalyticRung3(A::Unsupported { .. }) => KIND,
        // A stored edge reaches no lane by a caller's dispatch, so a
        // wrong-lane refusal at rest is the kernel's own routing.
        CertifyError::PlaneNurbs(P::WrongLane { .. }) => {
            "the check reached a lane that does not take its faces"
        }
        CertifyError::PlaneNurbs(P::Tube(_)) | CertifyError::AnalyticRung3(A::Tube(_)) => {
            "the check's uniqueness tube could not be built around it"
        }
        CertifyError::PlaneNurbs(P::OutsideVocabulary)
        | CertifyError::AnalyticRung3(A::OutsideVocabulary) => {
            "the check refused for a reason its lane does not name"
        }
        CertifyError::PlaneNurbs(P::TubeStraddles { .. })
        | CertifyError::AnalyticRung3(A::TubeStraddles { .. }) => STRADDLES,
        CertifyError::PlaneNurbs(P::TubeNotOneArc { .. })
        | CertifyError::AnalyticRung3(A::TubeNotOneArc { .. }) => {
            "its curve is not proved to span one arc of its faces' crossing"
        }
        CertifyError::Escalated { check, .. } => certify_undecided(*check),
        CertifyError::PlaneNurbs(P::TransversalityEscalated { .. }) => {
            certify_undecided(CertCheck::Transversality)
        }
        // Lifted to `CertifyError::Escalated` at the door
        // (`from_plane_nurbs`), as every lane escalation is; read here by
        // its own decision for a caller holding the lane's refusal.
        CertifyError::PlaneNurbs(p @ P::Escalated { .. }) => p
            .decision()
            .map_or(KIND, |(check, _)| certify_undecided(check)),
        CertifyError::AnalyticRung3(A::Escalated { limb, .. }) => certify_undecided(limb.check()),
        CertifyError::AnalyticRung3(A::Stalled { .. }) => {
            certify_undecided(geom_brep::Rung3Limb::HullSup.check())
        }
        CertifyError::PlaneNurbs(P::ReportedTransversalityPoisoned(_)) => {
            certify_undecided(CertCheck::PlaneNurbsReportedTransversality)
        }
        CertifyError::Band(b) => classify_band(b),
    };
    // The ending: a decision's refused arm ends as that decision's
    // routing gives it at rest (`CertifyError::ending`), the one table
    // the certifier reads too; a refusal no decision owns ends here.
    // Its standing is that ending's class: the door's where a decision
    // owns it (`CertifyError::standing`), stated beside each ending here
    // otherwise.
    // reads-at: at_rest — validation is the at-rest door
    let (recourse, standing) = match (e.ending(Reading::AtRest), e.standing(Reading::AtRest)) {
        (Some(ending), Some(standing)) => (Cow::Owned(ending), standing),
        _ => match e {
            CertifyError::UnresolvedSurface { .. }
            | CertifyError::IntersectionSameSurface { .. }
            | CertifyError::PeriodicView(_)
            | CertifyError::WrapOnNonPeriodic => (DEFECT.into(), Err(Aborts)),
            // A face pending its description is scaffolding a finished body
            // never holds: definite, beside the lever a builder takes.
            CertifyError::PendingSurface { .. } => {
                (crate::pcurves::PLACEHOLDER_RECOURSE.into(), Err(Aborts))
            }
            CertifyError::Unimplemented
            | CertifyError::Row {
                refusal: geom_brep::RowRefusal::OffSide | geom_brep::RowRefusal::Singular,
                ..
            }
            | CertifyError::TangentCertificateUnsupported
            | CertifyError::TangentDriftUnargued { .. } => (NOT_YET_ENDING.into(), Ok(Refusal::Limit)),
            // A band the run's tolerance cannot form: invalid input, row 1(a).
            CertifyError::Band(_) => (TOLERANCE.into(), Err(Aborts)),
            CertifyError::OutsideSessionBox { .. }
            | CertifyError::PastRoundingReach { .. }
            | CertifyError::SessionBoxUnshown { .. }
            | CertifyError::SessionBoxUncovered { .. }
            | CertifyError::ChartImageUnavailable { .. }
            | CertifyError::StatedImageMissed { .. }
            | CertifyError::StatedImageUnsettled
            | CertifyError::NoGeneralLane { .. }
            | CertifyError::Incidence(_)
            | CertifyError::ResidualExceeded { .. }
            | CertifyError::IntervalNotForward { .. }
            | CertifyError::WindingExceeded
            | CertifyError::StatedInterval { .. }
            | CertifyError::NotTransverse { .. }
            | CertifyError::ArmCollapsed { .. }
            | CertifyError::SpanMeterCollapsed { .. }
            | CertifyError::NotSecondOrderSeparated { .. }
            | CertifyError::TubeNotSeparated { .. }
            | CertifyError::Escalated { .. }
            | CertifyError::Row {
                refusal:
                    geom_brep::RowRefusal::Image(_)
                    | geom_brep::RowRefusal::ImageEscalated { .. }
                    | geom_brep::RowRefusal::ChartSpeed(_),
                ..
            }
            // `CertifyError::ending` is `None` only for its own arms that
            // no decision owns; a lane refusal's ending is total
            // (`PlaneNurbsRefusal::ending`, `AnalyticRung3Refusal::ending`).
            | CertifyError::PlaneNurbs(_)
            | CertifyError::AnalyticRung3(_)
            | CertifyError::TangentOrientationFlips { .. } => {
                unreachable!("a refusal whose ending its own type gives always has one")
            }
        },
    };
    (why, recourse, standing)
}

/// Why an edge's certification decision refused undecided, in the words
/// of the decision it asks.
fn certify_undecided(check: CertCheck) -> &'static str {
    match check {
        CertCheck::ParamSpan => "its length is too close to zero to decide at this tolerance",
        CertCheck::ImageSpan => {
            "its image's length on its wall's chart is too close to zero to decide at this \
             tolerance"
        }
        CertCheck::ParamSpanMeter => {
            geom_core::undecided!("whether its spline has a measurable length")
        }
        CertCheck::ParamWinding => {
            geom_core::undecided!("whether its arc stays short of a full turn")
        }
        CertCheck::Transversality | CertCheck::TransversalityTube => {
            "its faces meet too nearly tangentially to decide at this tolerance"
        }
        CertCheck::TransversalityArm => {
            geom_core::undecided!(concat!("whether it is ", geom_brep::dihedral_arm_clause!()))
        }
        CertCheck::TangentPlanes => {
            "a face's tangent plane is undefined at a point of it, so there is no angle between \
             its faces to measure there"
        }
        CertCheck::TangentSecondOrder | CertCheck::TangentTube => {
            "its faces curve apart too little to decide where it runs at this tolerance"
        }
        CertCheck::TangentGap => geom_core::undecided!("whether its faces touch along it"),
        CertCheck::ChartImage => {
            geom_core::undecided!("where it sits on its face's parameter chart")
        }
        CertCheck::ChartClass => {
            geom_core::undecided!("which of its face's own curves it is")
        }
        // `classify_certify` reads an incidence refusal by its read first
        // (`incidence_reason`), so no caller reaches this arm today; it
        // stays because the table is whole over `CertCheck` (a check added
        // without a reason does not compile), and it gives the one
        // table's reason.
        CertCheck::ChartIncidence => incidence_reasons::UNSHOWN,
        CertCheck::GeneralLane => {
            geom_core::undecided!("whether its face's general image covers it")
        }
        CertCheck::StatedImage => {
            geom_core::undecided!("whether the chart image it states follows it")
        }
        CertCheck::EndpointStart
        | CertCheck::EndpointEnd
        | CertCheck::SurfaceResidual { .. }
        | CertCheck::WitnessSurfaceResidual { .. }
        | CertCheck::WitnessMidpoint
        | CertCheck::TangentParallel
        | CertCheck::TangentHull
        | CertCheck::MappedSource
        | CertCheck::ChartResidual
        | CertCheck::PlaneNurbsOnLocus
        | CertCheck::PlaneNurbsHull
        | CertCheck::PlaneNurbsHullValue
        | CertCheck::AnalyticBreakResidual
        | CertCheck::AnalyticHull => {
            geom_core::undecided!("whether it lies where its description says")
        }
        CertCheck::PlaneNurbsReportedTransversality => {
            "the check's own summary of how clearly its faces cross came out unreadable"
        }
        CertCheck::PlaneNurbsChartSpeed | CertCheck::PlaneNurbsChartSpeedBound => {
            geom_core::undecided!("how fast its spline face moves along a parameter direction")
        }
    }
}

/// Why a plane × NURBS edge's spline face carries no chart speed, by the
/// axis the speed failed on: the face is constant along it, or too large
/// to bound.
fn chart_speed_reason(r: geom_brep::ChartSpeedRefusal) -> &'static str {
    use geom_brep::{ChartAxis as A, ChartSpeedRefusal as C};
    match r {
        C::Zero { axis: A::U } => {
            "its spline face is constant along u, so the check cannot measure a length across \
             it"
        }
        C::Zero { axis: A::V } => {
            "its spline face is constant along v, so the check cannot measure a length across \
             it"
        }
        C::NotFinite { axis: A::U } => {
            "its spline face is too large for the check to bound how fast it moves along u"
        }
        C::NotFinite { axis: A::V } => {
            "its spline face is too large for the check to bound how fast it moves along v"
        }
    }
}

fn classify_offset_fit(
    e: &geom_brep::OffsetFitError,
) -> (&'static str, Cow<'static, str>, Standing) {
    use geom_brep::OffsetFitError as O;
    use geom_brep::offset_meters::MeterError as M;
    // Each recourse is written for the at-rest reading. It is the fit's
    // own (`geom_brep::OffsetFitError`'s `Display`, without its numbers)
    // where the lever is the same at rest, and differs where it is not:
    // a request or sample the fit rejects is a stored defect here, not a
    // distance the caller can re-supply.
    const DRIFT: &str =
        "the fitted surface does not stay within the tolerance of the one it stands for";
    let (why, recourse, standing) = match e {
        // Each meter's refusal ends as its decision gives its verdict,
        // read at rest: the one table the fit's own message reads.
        O::Meter(m) => {
            // The lead says what the verdict decided: a zero verdict is
            // band-decided, so it says "may".
            use geom_brep::recourse::Refused as R;
            let why = match m {
                M::Escalated { .. } => {
                    geom_core::undecided!("whether this face can be offset")
                }
                M::NormalFloor {
                    verdict: R::Zero(_),
                    ..
                } => "the face's surface normal may degenerate, so it may have no offset",
                M::NormalFloor {
                    verdict: R::Negative { .. },
                    ..
                } => "the face's surface normal degenerates, so it has no offset",
                M::CurvatureHeadroom {
                    verdict: R::Zero(_),
                    ..
                } => "the offset may fold over itself on this face",
                M::CurvatureHeadroom {
                    verdict: R::Negative { .. },
                    ..
                } => "the offset folds over itself on this face",
            };
            return (
                why,
                // reads-at: at_rest — validation is the at-rest door
                m.ending(Reading::AtRest).into(),
                m.end().standing(Reading::AtRest),
            );
        }
        // The fit's limits a smaller face clears: its lever.
        O::WallReached { .. } => (DRIFT, "Recourse: split the face", Ok(Refusal::InBand)),
        O::SeedOverCap { .. } => (
            "its fitted surface has more knot spans than the fit's sample limit can seed",
            "Recourse: split the face",
            Ok(Refusal::InBand),
        ),
        O::RefinementStalled { .. } | O::BoundNotFinite { best: Some(_), .. } => (
            DRIFT,
            geom_core::KERNEL_LIMIT_RECOURSE,
            Ok(Refusal::Unsettled),
        ),
        O::BoundNotFinite { best: None, .. } => (
            "the fitted surface's error cannot be bounded at this offset distance",
            "Recourse: use an offset distance of larger magnitude",
            Ok(Refusal::InBand),
        ),
        O::Limb { .. } => (
            DRIFT,
            geom_brep::offset_fit::LIMB_REFIT_RECOURSE,
            Ok(Refusal::InBand),
        ),
        // Raised only by the mint: re-deriving a stored fit refuses a
        // limb as `Limb`, so at rest this is unreachable, and a mint's
        // certificate disagreeing with its own loop is a defect.
        O::MintLimb { .. } => (
            "its fit's certificate disagrees with the fit that made it",
            DEFECT,
            Err(Aborts),
        ),
        O::PatchBound(_)
        | O::Fit(_)
        | O::Structure(_)
        | O::InvalidRequest { .. }
        | O::NonFiniteSample { .. }
        | O::WindowUnsupported { .. } => ("its stored fit is not well-formed", DEFECT, Err(Aborts)),
        // The body was checked at a valid tolerance whose derived band
        // failed anyway, so `classify_band`'s repairs (thresholds that
        // are not finite and positive) are not this arm's: what every
        // arm `Band::linear` returns means is a tolerance at an extreme.
        O::Band(_) => (
            "the tolerance is too extreme for the fit's ambiguity band to form",
            "Recourse: check the body at a less extreme tolerance",
            // A band the run's tolerance cannot form: invalid input, row 1(a).
            Err(Aborts),
        ),
    };
    (why, recourse.into(), standing)
}

/// **What a mass-properties refusal says about the body**, as tier 3's
/// check 7 reads it: why the volume is missing, and what the user can
/// do, or that it is a defect in the body. Only structure that does not resolve is one; a
/// face the property layer has no measurement for, a decision too close
/// to call, a quadrature that ran out are measurements the kernel does
/// not have, however the face came to need them.
pub(crate) struct MassPropsReading {
    /// Why the volume is missing, as a clause.
    pub(crate) why: &'static str,
    /// What to do about it — or the defect ending, where the body's own
    /// structure is at fault.
    pub(crate) recourse: Cow<'static, str>,
    /// The recourse's class: a face's refusal's own standing
    /// ([`geom_brep::props::PropsError::refusal`]) where it agrees with
    /// the words at rest, and stated beside the words where it does not
    /// ([`classify_mass_props`]).
    pub(crate) standing: Standing,
}

pub(crate) fn classify_mass_props(e: &crate::props::MassPropsError) -> MassPropsReading {
    use crate::props::MassPropsError as M;
    use geom_brep::props::{PropsCheck, PropsError as P};
    let reading = |why, recourse: Cow<'static, str>, standing| MassPropsReading {
        why,
        recourse,
        standing,
    };
    match e {
        M::Band { error } => reading(classify_band(error), TOLERANCE.into(), Err(Aborts)),
        M::Face { source, .. } => match source {
            // **Both halves read the variant's own check**, so this
            // window and the refusal itself cannot disagree about what
            // was being decided or what to do: the ending is
            // `PropsCheck`'s table, and only an incidence premise — one
            // no valid body violates — is read as a defect.
            P::Escalated { cause, check } => {
                let end = check.end(RefusedArm::Undecided(cause));
                reading(
                    match check {
                        PropsCheck::Exact => {
                            "a stored boundary edge may not lie on its own face's surface"
                        }
                        PropsCheck::Inventory => {
                            geom_core::undecided!("a face's contribution")
                        }
                        PropsCheck::Extent => {
                            "a face's area could not be certified positive at this tolerance"
                        }
                    },
                    // reads-at: at_rest — validation is the at-rest door
                    end.clone().render(Reading::AtRest).into(),
                    end.standing(Reading::AtRest),
                )
            }
            // A cone face across both nappes is a lane not built, as its
            // words say; the face's own standing aborts on it as a payload
            // that mixes classes, which a reader at rest does not.
            P::Unimplemented
            | P::NotIsoRectangle { .. }
            | P::NappeSpanning
            | P::NotOneChartBranch { .. }
            | P::QuadratureUnsupported { .. } => reading(
                "the kernel cannot yet measure a face of this kind",
                NOT_YET_ENDING.into(),
                Ok(Refusal::Limit),
            ),
            // An edge that does not lie on its own face's surface: a
            // premise no valid body violates, so it is the body's own
            // fault however the face came to need measuring.
            P::OffSurface { .. } => reading(
                "a stored boundary edge does not lie on its own face's surface",
                DEFECT.into(),
                source.refusal(),
            ),
            // A state of the parse no correct kernel reaches from stored
            // data: the kernel's own fault, whatever the body.
            P::Defect { .. } => reading(
                "a face's boundary reached a state no correct parse of a stored body reaches",
                DEFECT.into(),
                source.refusal(),
            ),
            // A span certification admits on no edge: the stored data
            // contradicts the certification it was stored under.
            P::SpanUncertified { .. } => reading(
                "a stored boundary edge's span is one no certified edge has",
                DEFECT.into(),
                source.refusal(),
            ),
            // A sphere face whose loops do not bound a region of its
            // sphere, or whose bit its boundary contradicts (an inverted
            // bit, or a chart pole inside the face): stored data that is
            // wrong.
            P::SphereLoop { .. } => reading(
                "a sphere face's boundary does not bound a region of its sphere",
                DEFECT.into(),
                source.refusal(),
            ),
            P::SenseContradicted => reading(
                "a sphere face is inside-out against its own boundary, or holds a pole of \
                 its sphere inside it",
                DEFECT.into(),
                source.refusal(),
            ),
            P::SenseInverted => reading(
                "a sphere face with holes is inside-out against its own boundary",
                DEFECT.into(),
                source.refusal(),
            ),
            P::SeamRegionOvercovered { .. } => reading(
                "the faces of one sphere overlap, covering their region more than once",
                DEFECT.into(),
                source.refusal(),
            ),
            // In band of the half-sphere threshold, as the finding of its
            // own is ([`ValidationError::SeamRegionCoverUnresolved`]).
            P::SeamRegionCoverUnresolved => reading(
                geom_core::undecided!("whether the faces of one sphere overlap"),
                TOLERANCE.into(),
                Ok(Refusal::InBand),
            ),
            P::SeamRegionSensesDisagree => reading(
                "two faces of one sphere meet with their material on one side of their seam",
                DEFECT.into(),
                source.refusal(),
            ),
            P::ConeLoop { .. } => reading(
                "a cone face's boundary does not bound a region of its cone once",
                DEFECT.into(),
                source.refusal(),
            ),
            P::HolesExceedFace => reading(
                "a face's holes cover more area than its outer boundary encloses",
                DEFECT.into(),
                source.refusal(),
            ),
            P::RingWoundWithFace => reading(
                "a hole in a face is wound the same way as the face",
                DEFECT.into(),
                source.refusal(),
            ),
            P::ChartLoopOpen => reading(
                "a face's stored boundary does not close on its surface",
                DEFECT.into(),
                source.refusal(),
            ),
            P::LoopsWindChart => reading(
                "a face's stored boundary loops wind around its surface as no boundary does",
                DEFECT.into(),
                source.refusal(),
            ),
            // Raised on an extent decided zero at the band and on a
            // quadrature area whose enclosure reaches zero: a face too
            // thin to certify, not a contradiction in the body.
            P::DegenerateFace => {
                let end = geom_brep::recourse::End::Sized(
                    geom_brep::props::FACE_EXTENT,
                    RefusedArm::SignCertain(None),
                );
                reading(
                    "a face's area could not be certified positive at this tolerance",
                    // reads-at: at_rest — validation is the at-rest door
                    end.clone().render(Reading::AtRest).into(),
                    end.standing(Reading::AtRest),
                )
            }
        },
        M::RingOnCurvedFace { .. } => reading(
            "the kernel cannot yet measure a curved face with a hole",
            NOT_YET_ENDING.into(),
            Ok(Refusal::Limit),
        ),
        M::Corrupt { .. } | M::NullScaffoldEdge { .. } => {
            reading("its structure is incomplete", DEFECT.into(), Err(Aborts))
        }
        M::PendingFace { .. } => reading(
            geom_brep::PENDING_SURFACE,
            crate::pcurves::PLACEHOLDER_RECOURSE.into(),
            Err(Aborts),
        ),
        M::NoOutline(_) => reading(LONE_LOOP, DEFECT.into(), Err(Aborts)),
        M::ResolutionFinerThanEps { .. } => reading(
            "a measurement was asked for finer than the tolerance",
            "Recourse: ask for a resolution of at least the tolerance".into(),
            Err(Aborts),
        ),
        M::Budget { .. } => reading(
            "a measurement was given a budget of less than one reading of its surface",
            "Recourse: give a budget of at least one reading".into(),
            Err(Aborts),
        ),
        M::EmptyContains => reading(
            "a measurement was asked whether the volume lies in a range whose least value is above its greatest",
            "Recourse: give the least value first".into(),
            Err(Aborts),
        ),
        M::Undecided { .. } => reading(
            "the measurement's question is still undecided where refinement stopped",
            geom_core::NOT_YET_ENDING.into(),
            Ok(Refusal::Limit),
        ),
        M::Poisoned { cause } => reading(
            "the measurement's question could not be decided",
            cause.to_string().into(),
            Ok(Refusal::Margin(*cause)),
        ),
    }
}

/// Why a stored boundary that does not match its face refused at rest:
/// a boundary decided off its face among them.
const WRONG: &str = "the stored boundary does not match the face";
/// Why a boundary's reading is undecided at rest: a boundary's incidence
/// on its face among them.
const CLOSE: &str = geom_core::undecided!("the boundary");

/// **Why an incidence refusal refused at rest, by what was read**
/// ([`geom_brep::IncidenceRead`]): one reason per read, the one table an
/// edge's certification (`classify_certify`) and a face boundary's row
/// (`incidence_ending`) both read. A definite miss is a stored
/// contradiction; a read in band, not decided off, is not called a miss.
pub(crate) mod incidence_reasons {
    /// Decided off its face.
    pub(crate) const OFF: &str = "it does not lie on its face";
    /// Read within the band at a pose where the face holds no curve of
    /// its kind.
    pub(crate) const AT_POSE: &str =
        "it sits, within the band, where its face holds no curve of its kind";
    /// The incidence reading landed in the band.
    pub(crate) const UNSHOWN: &str = geom_core::undecided!("whether it lies on its face");
}

/// The reason [`incidence_reasons`] gives `read`.
fn incidence_reason(read: geom_brep::IncidenceRead) -> &'static str {
    use geom_brep::IncidenceRead as R;
    match read {
        R::Off(_) => incidence_reasons::OFF,
        R::AtPose(_) => incidence_reasons::AT_POSE,
        R::Undecided(_) => incidence_reasons::UNSHOWN,
    }
}

/// **A boundary curve not shown on its face, at rest** (D3): an
/// incidence refusal takes its reason from the one table
/// ([`incidence_reason`]) and its ending from the one map
/// ([`geom_brep::IncidenceRead::ending`]), which the build-time render
/// reads too.
fn incidence_ending(read: geom_brep::IncidenceRead) -> (&'static str, Cow<'static, str>, Standing) {
    (
        incidence_reason(read),
        // reads-at: at_rest — validation is the at-rest door
        Cow::Owned(read.ending(Reading::AtRest)),
        read.standing(Reading::AtRest),
    )
}

/// Whether `at` is the at-rest door, whose ending a pcurve finding takes
/// from the table ([`classify_pcurve`]).
fn read_at_rest(at: geom_brep::recourse::ReadAt) -> bool {
    // reads-at: at_rest — the test for the at-rest door itself
    at == geom_brep::recourse::ReadAt::Run(Reading::AtRest)
}

fn classify_pcurve(
    e: &crate::pcurves::PcurveMintError,
) -> (&'static str, Cow<'static, str>, Standing) {
    use crate::pcurves::PcurveMintError as M;
    use geom_brep::PcurveCertifyError as C;
    use geom_brep::pcurve_cache::FittedEnding;
    const BOUND: &str = bound_reason!("the stored boundary strays from the face");
    const KIND: &str = "the kernel cannot yet map a boundary of this kind";
    let (why, recourse, standing) = match e {
        M::LoopDiscontinuity { .. }
        | M::LoopNotClosed { .. }
        | M::MissingCache { .. }
        | M::RowInterval { .. } => (WRONG, DEFECT, Err(Aborts)),
        // Every row derives and certifies; the body reached tier 3
        // without the finish that completes it.
        M::Unminted { .. } => (
            "a curved face stores no certified boundary description",
            DEFECT,
            Err(Aborts),
        ),
        // A net closed in `v` whose `v` sections sit in the band's sliver
        // of collapsing: an undecided reading, read as one.
        M::Escalated { cause, .. } | M::NetStretchUndecided { cause, .. } => {
            return (
                CLOSE,
                // reads-at: at_rest — validation is the at-rest door
                geom_brep::recourse::not_yet(RefusedArm::Undecided(cause), Reading::AtRest).into(),
                geom_brep::recourse::not_yet_standing(),
            );
        }
        // Never produced at rest: only the loop windings raise it.
        M::JointWithoutRoom { .. } => (CLOSE, NOT_YET_ENDING, Ok(Refusal::Limit)),
        M::SingularTurn { .. } => (
            "a corner of the face on its surface's pole or apex names no one side of the point",
            crate::pcurves::SINGULAR_TURN_RECOURSE,
            // A corner the face holds on a pole, decided: definite,
            // beside the lever its builder takes (row 1(a)).
            Err(Aborts),
        ),
        M::Band(b) => (classify_band(b), TOLERANCE, Err(Aborts)),
        // A null edge at rest is tier 2's finding, and a row stored on
        // one of its halves is the producer's.
        M::NoCarrier { .. } => ("an edge of the face has no curve yet", DEFECT, Err(Aborts)),
        // Never produced at rest: the pass takes no key from a caller,
        // so a key it named that did not resolve would be its own.
        M::Stale { .. } => (
            "a key the boundary names does not resolve",
            DEFECT,
            Err(Aborts),
        ),
        // Never produced at rest (the pass skips a pending face);
        // classified as its Display states it.
        M::PlaceholderChart { .. } => (
            geom_brep::PENDING_SURFACE,
            crate::pcurves::PLACEHOLDER_RECOURSE,
            Err(Aborts),
        ),
        M::Certify { error, .. } => {
            // Why it refused, worded for a body at rest; its ending is the
            // refusal's own at rest (`PcurveCertifyError::ending`).
            let why = match error {
                C::UnsupportedChart { .. }
                | C::IsoUnsupported { .. }
                | C::ChartWindingUnsupported
                | C::NoGeneralLane { .. } => KIND,
                C::SectorRefused { .. } => {
                    "a stored boundary image runs into its chart's singular set (a pole, the \
                     apex or the tube's core), where it has no one branch"
                }
                C::FittedLaneUnsupported { .. } => "this scalar cannot certify a fitted boundary",
                C::CarrierDomain(_) => {
                    "a boundary curve's parameter range cannot carry its image on the face"
                }
                C::PlacementTurnsExceeded => {
                    "a boundary curve's parameter range sits too many turns out for its image \
                     to be stored"
                }
                C::CarrierEnclosure(_) => CARRIER_ENCLOSURE,
                C::Incidence(refusal) => return incidence_ending(refusal.read()),
                // Its reason follows the decision it ends by.
                C::FittedCertificate { ending, .. } => match ending {
                    FittedEnding::NotYet => KIND,
                    FittedEnding::FootUnsettled => {
                        "a boundary curve's foot on its face could not be settled, so where its \
                         image sits cannot be measured"
                    }
                    FittedEnding::Defect => WRONG,
                },
                C::FittedGradeAtClosedFormDoor { .. } => {
                    "a fitted-grade boundary image was read at the closed-form check"
                }
                C::ChartRow { .. }
                | C::ImageMismatch { .. }
                | C::ChannelKindMismatch { .. }
                | C::WindingMismatch { .. }
                | C::IntervalNotForward
                | C::AzimuthPeriodExceeded
                | C::TubePeriodExceeded => WRONG,
                C::ResidualExceeded { .. } | C::MissLocated { .. } | C::FittedLimb { .. } => {
                    if error.refuses_on_a_bound() {
                        BOUND
                    } else {
                        WRONG
                    }
                }
                C::FittedEscalated { .. } | C::Escalated { .. } => CLOSE,
                C::Band(b) => classify_band(b),
            };
            return (
                why,
                // reads-at: at_rest — validation is the at-rest door
                error.ending(Reading::AtRest).into(),
                error.standing(Reading::AtRest),
            );
        }
    };
    (why, recourse.into(), standing)
}

fn classify_contain(e: &ContainError) -> (Cow<'static, str>, Cow<'static, str>, Standing) {
    match e {
        ContainError::Escalated {
            decision,
            escalation,
            diag,
        } => close_to_boundary(*decision, *escalation, diag),
        ContainError::RayExhausted(_) => (
            GRAZED.into(),
            geom_core::MOVE_RECOURSE.into(),
            Ok(Refusal::InBand),
        ),
        ContainError::StaleFace(_) => (
            "a face the check asked about does not resolve in the body".into(),
            DEFECT.into(),
            Err(Aborts),
        ),
        // A loop a finished body holds that cannot be read is a defect;
        // the ladder's limit for it is a control a reader at rest does
        // not reach past.
        ContainError::EmptyLoop(_) => (LONE_LOOP.into(), DEFECT.into(), Err(Aborts)),
        ContainError::LoopUnreadable(_) => (UNWALKABLE.into(), DEFECT.into(), Err(Aborts)),
        ContainError::Curved(e) => classify_point_in_solid(e),
        ContainError::Uncrossable(u) => (uncrossable(u), NOT_YET_ENDING.into(), Ok(Refusal::Limit)),
        ContainError::ArcEndClearOfCorners(gaps) => arc_end_clear_of_corners(gaps),
    }
}

/// A point at an arc's end the corner pass placed clear of the edge's
/// corners, read at rest. Where an end of the arc lies definitely off
/// both corners on a body certified at this band, the kernel's two
/// readings of one end disagree, which no move of the geometry repairs;
/// otherwise the band alone parted the two passes (`K < 2`), and the arc
/// end's own lever is the way through.
fn arc_end_clear_of_corners(
    gaps: &crate::contain::ArcEndGaps,
) -> (Cow<'static, str>, Cow<'static, str>, Standing) {
    use crate::contain::{ContainDecision, placement_lever};
    let why = format!("a point lies at an arc's end clear of its corners: {gaps}").into();
    if gaps.off_corner() {
        (why, DEFECT.into(), Err(Aborts))
    } else {
        // Two definite readings of one end that disagree within the
        // band of its corner: the arc's placement, which its lever moves.
        (
            why,
            format!(
                "Recourse: {}",
                placement_lever(Some(ContainDecision::ArcEnd))
            )
            .into(),
            Ok(Refusal::InBand),
        )
    }
}

const UNWALKABLE: &str = "its boundary could not be walked";

const LONE_LOOP: &str = "a loop of its boundary is a lone vertex, which bounds no region";

/// No ray parity cast settled — each grazed or gave nothing to read —
/// for a point a pre-pass had already placed off the boundary.
const GRAZED: &str = "a point the check read is off the boundary, but no test ray from it \
                      settled where it lies: each grazed the boundary or could not be read";

/// A point too near a boundary to place ends as the escalation's decision
/// gives it at rest, or in the unnamed lever where it names none
/// (`boolean::placement_ending`).
fn close_to_boundary(
    decision: Option<crate::contain::ContainDecision>,
    escalation: crate::Escalation,
    diag: &Indeterminate,
) -> (Cow<'static, str>, Cow<'static, str>, Standing) {
    let end = crate::contain::placement_end(decision, escalation.arm(diag));
    (
        format!(
            "{} is undecided at this tolerance",
            crate::contain::placement_subject(decision)
        )
        .into(),
        // reads-at: at_rest — validation is the at-rest door
        end.clone().render(Reading::AtRest).into(),
        end.standing(Reading::AtRest),
    )
}

// The edge is whatever the body's producer made — a shell's or a
// revolve's section of a torus as readily as a drawn spline — so the
// cause is the check's, and no redrawing is prescribed.
fn uncrossable(u: &crate::Uncrossable) -> Cow<'static, str> {
    format!(
        "the check could not place a point it asked about against a {} edge of the \
         boundary: cutting the edge into pieces ran out before the point was clear of it",
        u.carrier.word()
    )
    .into()
}

/// A curved face's read, carried whole from the solid door. An arm whose
/// kind the face door also raises at its top level (`Escalated`,
/// `RayExhausted`, a corrupt loop, an uncrossable edge) reads as that
/// arm does; the rest have texts of their own. At rest the body has
/// passed tier 2, so an arena claim (`CorruptFace`, `NoSuchSolid`, a
/// corrupt or off-plane loop) is the producer's defect.
pub(crate) fn classify_point_in_solid(
    e: &crate::solid_contain::PointInSolidError,
) -> (Cow<'static, str>, Cow<'static, str>, Standing) {
    use crate::solid_contain::PointInSolidError as S;
    use crate::{OffPlaneCause, PointInLoopError as L};
    match e {
        S::Escalated { diag, .. } => close_to_boundary(None, crate::Escalation::Margin, diag),
        S::Loop(L::Escalated {
            decision,
            escalation,
            diag,
            ..
        }) => close_to_boundary(Some((*decision).into()), *escalation, diag),
        S::RootCountDisagrees { .. } => (
            "a test ray from a point the check read met a torus face where the kernel's count \
             of its crossings came apart"
                .into(),
            format!(
                "{}; {}",
                geom_core::MOVE_RECOURSE,
                crate::solid_contain::KERNEL_BUG_NOTE
            )
            .into(),
            Ok(Refusal::InBand),
        ),
        S::RayExhausted | S::RegionRayExhausted { .. } | S::Loop(L::RayExhausted { .. }) => (
            GRAZED.into(),
            geom_core::MOVE_RECOURSE.into(),
            Ok(Refusal::InBand),
        ),
        S::Loop(L::CorruptLoop { .. }) => (UNWALKABLE.into(), DEFECT.into(), Err(Aborts)),
        S::PendingFace { .. } => (
            geom_brep::PENDING_SURFACE.into(),
            crate::pcurves::PLACEHOLDER_RECOURSE.into(),
            Err(Aborts),
        ),
        S::Loop(L::LoneLoop { .. }) => (LONE_LOOP.into(), DEFECT.into(), Err(Aborts)),
        S::Loop(L::Uncrossable(u)) | S::EdgeCarrierUnsupported { cause: u, .. } => {
            (uncrossable(u), NOT_YET_ENDING.into(), Ok(Refusal::Limit))
        }
        S::Loop(L::OffPlane(o)) => (
            match o.cause {
                OffPlaneCause::Loop { .. } => "a flat face's boundary does not lie in its plane",
                OffPlaneCause::Query => {
                    "a point the check read does not lie in the plane of the flat face it tested"
                }
                OffPlaneCause::NormalNotUnit => {
                    "the normal the check read for a flat face's plane is not of unit length"
                }
            }
            .into(),
            DEFECT.into(),
            Err(Aborts),
        ),
        S::CorruptFace { .. } => (
            "a face the check read is broken: it cannot be walked, or names something that is \
             gone"
                .into(),
            DEFECT.into(),
            Err(Aborts),
        ),
        S::NoSuchSolid { .. } => (
            "a solid the check asked about does not resolve in the body".into(),
            DEFECT.into(),
            Err(Aborts),
        ),
        // Check 7 passes a volume in band of zero, so the body may carry
        // such a solid at rest; it is the model's to fix, as the census
        // says (`Undecided::ZeroVolume`).
        S::ZeroVolumeBody => (
            "a solid the check read encloses no measurable volume, so nothing can be inside it"
                .into(),
            "Recourse: fix that solid so it encloses a volume".into(),
            Ok(Refusal::InBand),
        ),
        S::VolumeUncertified => (
            "a solid's volume cannot be certified, so which side of it is inside cannot be read"
                .into(),
            NOT_YET_ENDING.into(),
            Ok(Refusal::Limit),
        ),
        S::InsideOut => (
            "a solid the check read holds the side at infinity in its material, so it is \
             inside-out"
                .into(),
            format!("Recourse: {}", S::INSIDE_OUT_RECOURSE).into(),
            // A solid decided inside-out: definite, beside its builder's
            // lever (row 1(a)).
            Err(Aborts),
        ),
        S::KindUnsupported { kind, .. } => (
            format!(
                "a face the check read is a {} surface, which it has no way yet to cross",
                kind.word()
            )
            .into(),
            NOT_YET_ENDING.into(),
            Ok(Refusal::Limit),
        ),
        S::SplineCrossingUnread { .. } => (
            "a test ray from a point the check read crossed a spline edge of a curved face \
             where the kernel could not place the crossing along the edge"
                .into(),
            geom_core::KERNEL_LIMIT_RECOURSE.into(),
            Ok(Refusal::Unsettled),
        ),
        S::PartialSphereFace { .. }
        | S::PartialConeFace { .. }
        | S::PartialTorusFace { .. }
        | S::PartialSplineFace { .. }
        | S::WallOutlineUnsupported { .. } => (
            "a curved face's trim is one the check cannot yet read".into(),
            NOT_YET_ENDING.into(),
            Ok(Refusal::Limit),
        ),
    }
}

/// Its standing is the payload's own ([`ChartRegionError::refusal`]),
/// except where the ladder's is a control a finished body does not reach
/// past: a loop that is a lone vertex, and a face with no region, end at
/// rest in the defect ending and abort; and an escalation, or a trim's
/// incidence read, stands as its at-rest ending's decision does.
fn classify_chart_region(e: &ChartRegionError) -> (Cow<'static, str>, Cow<'static, str>, Standing) {
    let (why, recourse): (&'static str, &'static str) = match e {
        ChartRegionError::ChartDivergence { .. } => (
            "the two faces lie on separately described surfaces, which the check cannot \
             compare",
            NOT_YET_ENDING,
        ),
        ChartRegionError::NonPlanarTrim { .. } => (
            "a face's boundary is curved in a way the check cannot yet measure",
            NOT_YET_ENDING,
        ),
        // Where a round surface's seam falls is set by the part's
        // placement, so turning a part about its axis moves the seam
        // off the contact — the viewer's spelling of the nested
        // sentences' "re-seat the trims / move the window off the tie".
        ChartRegionError::SeamBranch | ChartRegionError::PeriodFold => (
            "the contact straddles the seam of a round surface, which the check cannot yet \
             place",
            "Recourse: turn one part a little about its axis, so the seam falls away from \
             the contact",
        ),
        ChartRegionError::ArmUnbounded { .. } => (
            "a face reaches a pole, apex or fold of its surface",
            "Recourse: keep the contact clear of the surface's pole, apex or fold",
        ),
        ChartRegionError::CarrierTilt => (
            "the two faces' surfaces drift apart across the contact",
            "Recourse: move the parts so the two faces lie exactly on each other",
        ),
        ChartRegionError::TouchingBoundary => (
            "the faces' edges touch at this tolerance, so their overlap is undecidable",
            "Recourse: move the edges clearly apart or clearly across each other",
        ),
        ChartRegionError::Escalated(diag) => {
            let end = too_close(&diag.margin);
            return (
                format!(
                    concat!("{}", geom_core::undecided!()),
                    crate::chart_region::OVERLAP_SUBJECT
                )
                .into(),
                // reads-at: at_rest — validation is the at-rest door
                end.clone().render(Reading::AtRest).into(),
                end.standing(Reading::AtRest),
            );
        }
        // The rays are the check's own: no coincidence to declare, and no
        // margin to size a tolerance by (`ray_walk::NoRaySettled`).
        ChartRegionError::RayExhausted => (GRAZED, geom_core::MOVE_RECOURSE),
        ChartRegionError::WitnessSegmentCapExceeded { .. }
        | ChartRegionError::WitnessCellCapExceeded { .. } => (
            "their boundaries cross too many times for the check to finish",
            "Recourse: simplify the faces' boundaries",
        ),
        ChartRegionError::DegenerateLoop { .. } => (
            "a face's boundary encloses no definite area at this tolerance (a sliver)",
            "Recourse: widen the face well past the tolerance",
        ),
        ChartRegionError::ShortLoop { .. } => (
            "a face's boundary images to fewer than three straight segments on its \
             surface's chart, too few for the check to read as a region",
            "Recourse: split the boundary's edges so it has three or more",
        ),
        ChartRegionError::EdgeScale => (
            crate::chart_region::EDGE_SCALE_REASON,
            crate::chart_region::EDGE_SCALE_RECOURSE,
        ),
        ChartRegionError::MissingCache { .. } | ChartRegionError::Corrupt => {
            ("a face's stored boundary is incomplete", DEFECT)
        }
        ChartRegionError::PendingFace { .. } => (
            geom_brep::PENDING_SURFACE,
            crate::pcurves::PLACEHOLDER_RECOURSE,
        ),
        ChartRegionError::NoOutline(_) => return (LONE_LOOP.into(), DEFECT.into(), Err(Aborts)),
        ChartRegionError::FaceUncovered(_) => {
            return (
                "a face's region cannot be bounded (its carrier or a boundary edge has no \
                 cover)"
                    .into(),
                DEFECT.into(),
                Err(Aborts),
            );
        }
        // A plane trim edge's incidence read: its reason from the one
        // table, its ending by the one map, at rest.
        ChartRegionError::TrimOffFace { read, .. } => {
            return (
                incidence_reason(*read).into(),
                // reads-at: at_rest — validation is the at-rest door
                read.ending(Reading::AtRest).into(),
                read.standing(Reading::AtRest),
            );
        }
    };
    (why.into(), recourse.into(), e.refusal())
}

fn classify_contact_lane(e: &ContactRefusal) -> (Cow<'static, str>, &'static str, Standing) {
    match e {
        // A contact site's recourse has no tolerance arm
        // (`CONTACT_RECOURSE`): the faces are moved apart or together.
        ContactRefusal::Escalated { .. } => (
            format!("{FACES_TOUCH_SUBJECT} is too close to call").into(),
            crate::contact::CONTACT_RECOURSE_MARKED,
            Ok(Refusal::InBand),
        ),
        // No reading covers the kind: a record of it is held, so this
        // sentence is a report, and there is nothing for its reader to
        // do.
        ContactRefusal::NotCertifiable {
            reach: crate::contact::ContactReach::NoLane,
            ..
        } => (
            "the kernel cannot yet check a contact between faces of these kinds, and holds a \
             record of one on its citation"
                .into(),
            NOT_YET_ENDING,
            Ok(Refusal::Limit),
        ),
        // A reading ran and did not decide: the body that holds the
        // record refuses, so the sentence ends with the way out for
        // each of a record's sources.
        ContactRefusal::NotCertifiable {
            reach: crate::contact::ContactReach::Unread,
            ..
        } => (
            "the kernel read this contact and could not decide it".into(),
            crate::contact::UNREAD_CONTACT_RECOURSE,
            // A declared contact's lever, or an operation's defect: the
            // refusal does not carry which source the record had.
            Err(Aborts),
        ),
    }
}

/// [`CensusUnsupportedCause::Meeting`]'s words: the meeting reading,
/// and the reason's own sentence: a pose it has no closed form for, or
/// what kept it from settling.
fn meeting_words(why: geom_brep::curve_pair::MeetUnread) -> String {
    match why.pose() {
        Some(pose) => format!("the meeting reading of two edges has no closed form for {pose}"),
        None => format!(
            "the meeting reading of two edges did not settle: {}",
            why.sentence()
        ),
    }
}

fn classify_census_cause(
    cause: &CensusUnsupportedCause,
) -> (Cow<'static, str>, Cow<'static, str>, Standing) {
    match cause {
        CensusUnsupportedCause::ChartRegion(e) => classify_chart_region(e),
        CensusUnsupportedCause::ContactLane(e) => {
            let (why, recourse, standing) = classify_contact_lane(e);
            (why, recourse.into(), standing)
        }
        // Each renders its standing's ending, so stands by that ending
        // (`geom_core::ladder::Ending::standing`): a meeting whose ladder
        // aborts renders "not yet" at rest, and stands so.
        CensusUnsupportedCause::CurvedEdge(why) => (
            why.sentence().into(),
            why.recourse().render(),
            Ok(why.recourse().standing()),
        ),
        CensusUnsupportedCause::Meeting(why) => (
            meeting_words(*why).into(),
            why.recourse().render(),
            Ok(why.recourse().standing()),
        ),
        CensusUnsupportedCause::Containment(e) => classify_contain(e),
        CensusUnsupportedCause::FaceUnboundable => (
            "a face has no corner to bound it by (an empty or broken outer loop)".into(),
            DEFECT.into(),
            Err(Aborts),
        ),
    }
}

// Every arm says, in the words of a person at the viewer, what is
// wrong and the ONE thing to do about it — `Recourse: …`, or `There is
// no way through …` where nothing in the model repairs it. Arena keys
// are developer detail and ride in `Debug`, except on the tier-1/2
// arms: those report a damaged structure, and the key is what the bug
// report needs. A nested refusal renders through its classifier above,
// never whole.
/// Where a chart singularity lies in a face it is not a vertex of
/// ([`ValidationError::ChartSingularityNotAVertex`]).
///
/// **Not on a curated `pncad` list, argued** (`scripts/payload-rung-sweep.py`
/// names this rung): `pncad` re-exports `topo` whole, so a Rust caller
/// matches it already, and a Python caller reads the arm's word
/// (`chart_singularity_not_a_vertex`) and the sentence, which names the
/// place. The recourse is one for every place: state the point as a
/// vertex. **The
/// falsifier is a caller who must act differently on an interior point
/// and one inside an edge** (splitting the edge where the face needs no
/// cut) without reading the sentence; then the prelude carries this type
/// and Python a word beside the arm.
#[derive(Clone, Debug, PartialEq)]
pub enum SingularityLies {
    /// In the face's interior.
    Interior,
    /// Inside the edge, between its vertices.
    InsideEdge {
        /// The edge.
        edge: EdgeKey,
    },
}

/// A face's loops, flattened: each loop's edges and their half-edges, or
/// each loop's chart image's.
type FlatLoops<T> = Vec<(
    Vec<geom_brep::props::LoopEdge<T>>,
    Vec<crate::entity::HalfEdgeKey>,
)>;

/// What a chart singularity is, in a sentence.
fn singularity_noun(point: geom_brep::chart_singularity::Singularity) -> &'static str {
    match point {
        geom_brep::chart_singularity::Singularity::North
        | geom_brep::chart_singularity::Singularity::South => "a pole of a sphere",
        geom_brep::chart_singularity::Singularity::Apex => "the apex of a cone",
        geom_brep::chart_singularity::Singularity::SheetApexUp
        | geom_brep::chart_singularity::Singularity::SheetApexDown => "an apex of a spindle sheet",
        geom_brep::chart_singularity::Singularity::Side(_) => {
            "a collapsed side of a spline surface"
        }
    }
}

impl ValidationError {
    /// **The incidence read this finding ends by** (D3), or `None` for a
    /// finding of anything else: an edge's certificate or a stored row
    /// refused by its carrier's incidence read
    /// ([`geom_brep::IncidenceRead::of`]), and the planar tier's corner
    /// and boundary readings of a flat face, a definite miss as `Off`
    /// and a reading in band as `Undecided`. The one map from these
    /// findings to their read: their `Display` ends by it, and so does
    /// every reader that classifies them.
    #[must_use]
    pub fn incidence_read(&self) -> Option<geom_brep::IncidenceRead> {
        use geom_brep::IncidenceRead;
        match self {
            Self::PlanarFaceResidual { .. } | Self::PlanarBoundaryResidual { .. } => {
                Some(IncidenceRead::Off(None))
            }
            Self::PlanarFaceEscalated { cause, .. }
            | Self::PlanarBoundaryEscalated { cause, .. } => Some(IncidenceRead::Undecided(*cause)),
            Self::EdgeCertification { error, .. } => error.incidence_read(),
            Self::Pcurve {
                finding: crate::pcurves::PcurveMintError::Certify { error, .. },
            } => IncidenceRead::of(error),
            _ => None,
        }
    }

    /// The ending, at `at`, of a finding [`Self::incidence_read`] reads,
    /// after its joint (`". …"`); nothing where it is read at no door.
    fn incidence_ending(&self, at: Option<geom_brep::recourse::ReadAt>) -> String {
        let read = self
            .incidence_read()
            .unwrap_or_else(|| unreachable!("incidence_ending: a finding with no incidence read"));
        at.map(|at| format!(". {}", read.ending(at)))
            .unwrap_or_default()
    }

    /// Whether this is one of tier 3's maximal-form verdicts, checks 11
    /// and 12 ([`ValidationError::JoinableVertexAtRest`],
    /// [`ValidationError::JoinUndecidedAtRest`],
    /// [`ValidationError::MergeableFacesAtRest`],
    /// [`ValidationError::MergeUndecidedAtRest`]).
    fn is_maximal_form(&self) -> bool {
        matches!(
            self,
            Self::JoinableVertexAtRest { .. }
                | Self::JoinUndecidedAtRest { .. }
                | Self::MergeableFacesAtRest { .. }
                | Self::MergeUndecidedAtRest { .. }
        )
    }
}

impl ValidationError {
    /// The finding's sentence, its ending read at `at` where it is
    /// `Some` (`None` writes no door's ending), then its family's one
    /// recourse where the family has one ([`crate::FindingFamily::recourse`]):
    /// a constant, the same at every door. A decision family's members
    /// end in the decision's own ending, read at `at`.
    fn write(
        &self,
        f: &mut fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> fmt::Result {
        self.particulars(f, at)?;
        match self.family().recourse() {
            Some(recourse) => write!(f, ". {recourse}"),
            None => Ok(()),
        }
    }

    /// What this finding found, and, in a decision family, the
    /// decision's ending read at `at`.
    #[allow(clippy::too_many_lines)] // one sentence per arm
    fn particulars(
        &self,
        f: &mut fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> fmt::Result {
        use geom_brep::recourse::{read_at, undecided_at};
        let ended = |ending: Option<String>| ending.map(|e| format!(". {e}")).unwrap_or_default();
        match self {
            Self::OutsideSessionBox { walls } => write!(
                f,
                "{}. {SESSION_BOX}",
                crate::BoxFinding::Outside(walls.clone())
            ),
            Self::SessionBoxUnshown { walls } => write!(
                f,
                "{}. {SESSION_BOX}",
                crate::BoxFinding::Unshown(walls.clone())
            ),
            Self::PastRoundingReach { past, .. } => write!(
                f,
                "a face cannot be read: {past}. {}",
                geom_brep::session_box::STORED_REACH_RECOURSE
            ),
            Self::SessionBoxUncovered { cause, .. } => {
                let (cause, recourse) = cause.words();
                write!(
                    f,
                    "{cause}, so the kernel cannot show the body inside the \
                     {SESSION_BOX_EXTENT:e} m session box. {recourse}"
                )
            }
            Self::Band { error } => write!(
                f,
                "the tolerance the body was checked at is not usable: {}",
                classify_band(error)
            ),
            Self::DanglingDescription { from, to } => write!(
                f,
                "{from}'s description references {to}, which does not resolve"
            ),
            Self::UncertifiableSurface { .. } => write!(
                f,
                "a face has no surface yet: it is still pending the description a \
                 construction gives it"
            ),
            Self::PoisonedSurfaceDescription { .. } => write!(
                f,
                "a face's surface description holds invalid numbers, so it describes no \
                 shape"
            ),
            Self::ApproxCertification { error, .. } => {
                let (why, recourse, _) = classify_offset_fit(error);
                write!(
                    f,
                    "a face's fitted offset surface no longer certifies against the surface \
                     it approximates: {why}. {recourse}"
                )
            }
            Self::ApproxLaneUnsupported { scalar, .. } => write!(
                f,
                "a face carries a fitted offset surface, and the check at the {scalar} scalar \
                 had no offset-fit door to re-derive its certificate with; only {holders} holds \
                 that door (the fit is derived there alone). Recourse: check the body at \
                 {holders}",
                holders = geom_brep::ScalarList(geom_brep::OFFSET_FIT_DOOR_HOLDERS),
            ),
            Self::SheetApexReached { point, .. } => write!(
                f,
                "a spindle face is not shown clear of {}, which is not one of its vertices, \
                 and no lane reads its side there yet. Recourse: end the face at the apex, as \
                 a vertex, or keep its boundary clear of the axis",
                singularity_noun(*point)
            ),
            Self::PoisonedSurfaceDatum { kind, datum, .. } => write!(
                f,
                "{} face's surface stores {} that is {}, so it describes no shape",
                with_article(kind.adjective()),
                with_article(&datum_words(datum.name())),
                poison_words(matches!(
                    datum,
                    geom::SurfaceDatum::Normal
                        | geom::SurfaceDatum::Axis
                        | geom::SurfaceDatum::URef
                )),
            ),
            Self::PoisonedCurveDatum { kind, datum, .. } => write!(
                f,
                "{} edge's curve stores {} that is {}, so it describes no curve",
                with_article(kind.adjective()),
                with_article(&datum_words(datum.name())),
                poison_words(matches!(
                    datum,
                    geom::CurveDatum::Dir | geom::CurveDatum::Axis | geom::CurveDatum::URef
                )),
            ),
            Self::CreasedSurface {
                axis,
                knot,
                multiplicity,
                degree,
                ..
            } => write!(
                f,
                "a spline face's surface has no derivative by its knots across its {} knot at \
                 {knot} (multiplicity {multiplicity} at degree {degree}); a face's surface is \
                 smooth inside it, with an edge at each crease",
                match axis {
                    geom_brep::ChartAxis::U => "u",
                    geom_brep::ChartAxis::V => "v",
                }
            ),
            Self::CreasedCurve {
                knot,
                multiplicity,
                degree,
                ..
            } => write!(
                f,
                "a spline edge's curve has no derivative by its knots at its knot {knot} \
                 (multiplicity {multiplicity} at degree {degree}); an edge's curve is smooth \
                 inside it, with a vertex at each crease"
            ),
            Self::EdgeCertification { error, .. } => {
                let (why, recourse, _) = classify_certify(error);
                write!(
                    f,
                    "an edge's stored curve does not certify against its faces: {why}. \
                     {recourse}"
                )
            }
            Self::DescriptionNotAdjacent { .. } => write!(
                f,
                "an edge's description does not fit the faces it bounds: it names surfaces \
                 other than theirs, calls the edge the place where one face closes on \
                 itself while its two sides bound two faces, or does not while its two \
                 sides bound one face"
            ),
            Self::PlanarFaceResidual { .. } => write!(
                f,
                "a corner of a flat face lies off that face's plane{}",
                self.incidence_ending(at)
            ),
            Self::PlanarFaceEscalated { .. } => write!(
                f,
                concat!(
                    geom_core::undecided!("whether a corner of a flat face lies on its plane"),
                    "{}"
                ),
                self.incidence_ending(at)
            ),
            Self::PlanarBoundaryResidual { .. } => write!(
                f,
                "an edge of a flat face leaves that face's plane between its ends{}",
                self.incidence_ending(at)
            ),
            Self::PlanarBoundaryEscalated { .. } => write!(
                f,
                concat!(
                    geom_core::undecided!("whether an edge of a flat face stays on its plane"),
                    "{}"
                ),
                self.incidence_ending(at)
            ),
            Self::SliverDihedral { check, cause, .. } => {
                write!(f, "{}. {}", check.lead(), at_rest(check.end(cause)))
            }
            Self::MixedDihedral { stations, .. } if stations.is_first_order() => {
                write!(f, "along an edge, {stations}. Recourse: {}", WEDGE.lever)
            }
            // A pairing or an end that differs along a tangency: a
            // material verdict no edit is known to reach.
            Self::MixedDihedral { stations, .. } => {
                write!(f, "along an edge, {stations}. {DEFECT}")
            }
            Self::TransverseNotIntrinsic { .. } => write!(
                f,
                "an edge where two faces cross is stored as a conventional curve, though \
                 their surfaces determine it"
            ),
            // The finding never asserts that a chart image exists: a
            // fillet strut on a curved support and a diagonal chord
            // across a cylinder are SECANTS, lying in neither adjacent
            // surface. What it names is a construction that did not
            // come to rest as built.
            Self::ScaffoldAtRest { .. } => write!(
                f,
                "an edge still carries the stand-in description a construction uses before \
                 its faces exist, so the operation that built it stopped half-way"
            ),
            Self::JoinableVertexAtRest { .. } => write!(
                f,
                "two edges meeting at a vertex lie on one curve and are one edge, so the \
                 operation that finished the body did not join them. {DEFECT}"
            ),
            Self::JoinUndecidedAtRest { undecided } => match undecided.diag() {
                Some(diag) => write!(
                    f,
                    "{} is undecided ({}){}",
                    crate::boolean::JOIN_SUBJECT,
                    diag.payload(),
                    ended(at.map(|at| diag.ending_noted(
                        crate::boolean::JOIN_LEVER,
                        geom_brep::recourse::unreadable_margin_note(at)
                    )))
                ),
                // An image's refusal the join read at rest ends as the
                // join's did at a build.
                None => write!(
                    f,
                    "{}",
                    read_at(
                        &crate::boolean::JoinRefusal::Undecided(undecided.clone()),
                        // reads-at: build — a join refusal nested in a finding is the Boolean's, at
                        // a build
                        geom_brep::recourse::at_build(at)
                    )
                ),
            },
            Self::MergeableFacesAtRest { .. } => write!(
                f,
                "two faces either side of an edge lie on one surface facing one way and are one \
                 face, so the operation that finished the body did not merge them. {DEFECT}"
            ),
            Self::MergeUndecidedAtRest { refusal, .. } => match &**refusal {
                crate::merge_faces::MergeCoplanarError::Escalated { diag, .. } => write!(
                    f,
                    "{MERGE_SUBJECT} is undecided ({}){}",
                    diag.payload(),
                    ended(at.map(|at| diag.ending_noted(
                        MERGE_LEVER,
                        geom_brep::recourse::unreadable_margin_note(at)
                    )))
                ),
                crate::merge_faces::MergeCoplanarError::PairExtentUnread { .. } => write!(
                    f,
                    concat!(
                        crate::merge_faces::extent_unread!("a face's"),
                        ", so {} is unread. {}"
                    ),
                    MERGE_SUBJECT, DEFECT
                ),
                refusal => refusal.write(f, at),
            },
            Self::TangentNotIntrinsic { .. } => write!(
                f,
                "an edge where two faces meet tangentially is stored as a conventional \
                 curve, though their surfaces determine it"
            ),
            Self::NoDihedralArm { verdict, .. } => write!(
                f,
                "an edge is not {}{}",
                geom_brep::DIHEDRAL_ARM_CLAUSE,
                ended(at.map(|at| geom_brep::DIHEDRAL_ARM.recourse(verdict.arm(), at)))
            ),
            Self::LaminaWedge { .. } => write!(
                f,
                "two faces lie flat against each other from opposite sides at an edge, \
                 which no contact declaration can make valid: either the body has zero \
                 thickness here, or one face is inside-out. {}",
                geom_core::move_recourse!(
                    "so the body has thickness here; if it already has, report the \
                     inside-out face as a kernel defect"
                )
            ),
            Self::LoopRoleInverted { .. } => write!(
                f,
                "a flat face's boundary runs the wrong way round (its outline and holes are \
                 swapped, or the face is inside-out). {DEFECT}"
            ),
            Self::CurvedSenseInverted { .. } => write!(
                f,
                "a curved face is inside-out: its stored orientation disagrees with its \
                 boundary. {DEFECT}"
            ),
            Self::SeamRegionOvercovered { times, .. } => write!(
                f,
                "the faces of one sphere overlap: together they cover their region {times} \
                 times. {DEFECT}"
            ),
            Self::SeamRegionCoverUnresolved { .. } => write!(
                f,
                "whether the faces of one sphere overlap cannot be decided at this tolerance. \
                 Recourse: validate at a finer tolerance"
            ),
            Self::ChartSingularityNotAVertex { point, lies, .. } => {
                let what = singularity_noun(*point);
                match lies {
                    SingularityLies::Interior => write!(
                        f,
                        "{what} lies inside a face on that surface rather than at one of its \
                         corners. {DEFECT}"
                    ),
                    SingularityLies::InsideEdge { .. } => write!(
                        f,
                        "{what} lies inside an edge of a face on that surface rather than at \
                         one of its corners. {DEFECT}"
                    ),
                }
            }
            Self::WrapTipOffChartSingularity { .. } => write!(
                f,
                "an edge a face walks out to its tip and back stops short of that face's pole \
                 or apex, where its tip has to lie. {DEFECT}"
            ),
            Self::WrapTipWithoutChartSingularity { .. } => write!(
                f,
                "an edge a face walks out to its tip and back lies on a surface with no pole or \
                 apex, so its tip has nowhere to lie. {DEFECT}"
            ),
            Self::WrapTipUndecided { cause, .. } => write!(
                f,
                "{}",
                undecided_at(
                    cause,
                    "whether the tip of an edge a face walks out and back lies on that face's \
                     pole or apex",
                    at.map(|at| {
                        geom_brep::chart_singularity::WRAP_TIP
                            .recourse(RefusedArm::Undecided(cause), at)
                    })
                )
            ),
            Self::ChartSingularityUndecided { point, reading, .. } => {
                use geom_brep::chart_singularity::{SideUnread, Undecided};
                let what = singularity_noun(*point);
                let ending = at.map(|at| reading.recourse(at));
                match reading {
                    Undecided::Boundary(cause) => write!(
                        f,
                        "{}",
                        undecided_at(
                            cause,
                            format_args!(
                                "whether {what} lies at a corner of a face on that surface or \
                                 on its boundary"
                            ),
                            ending
                        )
                    ),
                    Undecided::Side(SideUnread::Banded(cause)) => write!(
                        f,
                        "{}",
                        undecided_at(
                            cause,
                            format_args!(
                                "which side of a face's boundary on that surface {what} lies on"
                            ),
                            ending
                        )
                    ),
                    Undecided::Side(SideUnread::Straddle) => write!(
                        f,
                        "which side of a face's boundary on that surface {what} lies on cannot \
                         be read: the reading lies within its own error bound{}",
                        ended(ending)
                    ),
                    Undecided::SplineSide => write!(
                        f,
                        "whether {what} lies in a face on that surface cannot be read: it is off \
                         the face's boundary, and no side is read through a spline chart yet{}",
                        ended(ending)
                    ),
                    Undecided::EveryPoint => write!(
                        f,
                        "where {what} lies on a face's boundary on that surface cannot be named: \
                         it is within the tolerance of every point of a circle edge, whose \
                         vertices lie off that circle{}",
                        ended(ending)
                    ),
                }
            }
            Self::NegativeVolume { .. } => write!(
                f,
                "a solid encloses negative volume, so it is inside-out. {DEFECT}"
            ),
            Self::SliverInsideOut { .. } => write!(
                f,
                "a solid is inside-out: a ray from outside it crosses into its material. \
                 Recourse: {}",
                crate::solid_contain::PointInSolidError::INSIDE_OUT_RECOURSE
            ),
            Self::VolumeUncomputable { source, .. } => {
                let MassPropsReading { why, recourse, .. } = classify_mass_props(source);
                write!(
                    f,
                    "a solid's volume could not be computed to check that it is not \
                     inside-out: {why}. {recourse}"
                )
            }
            Self::Pcurve { finding } => {
                let (why, at_rest, _) = classify_pcurve(finding);
                // Read at another door — a build's, or the import door,
                // where a row derived from the file is the file's (D4 ¶1
                // (iv)) — the finding ends by its own ending there; a
                // torn arm, which has none, by the table's.
                let recourse = match at {
                    Some(at) if !read_at_rest(at) => finding.ending(at).map_or(at_rest, Cow::Owned),
                    _ => at_rest,
                };
                write!(
                    f,
                    "a face's boundary could not be mapped onto its surface: {why}. {recourse}"
                )
            }
            Self::RingMeetsOuter { contact, .. } => write!(
                f,
                "a hole in a face touches the face's outline {}, so the face encloses no \
                 single region. {HOLE_INSIDE}",
                match contact {
                    RingContact::Vertex { .. } => "at a corner",
                    RingContact::VertexOnEdge { .. } => "where a corner meets an edge",
                    RingContact::Edge { .. } => "along an edge",
                    RingContact::OuterVertexOnEdge { .. } => {
                        "where a corner of the outline meets an edge of the hole"
                    }
                    RingContact::Circles { .. } => "where the two circles cross or touch",
                    RingContact::EdgesMeet { .. } => "where two of their edges cross or touch",
                }
            ),
            Self::RingContactEscalated { source, .. } => write!(
                f,
                concat!(
                    geom_core::undecided!("whether a hole in a face touches the face's outline"),
                    ". {}"
                ),
                at_rest(hole_inside_end(&source.margin))
            ),
            Self::RingOutsideOuter { .. } => write!(
                f,
                "a hole in a face reaches outside the face's outline. {HOLE_INSIDE}"
            ),
            Self::RingMeetsRing { contact, .. } => write!(
                f,
                "two holes in a face touch {}, so the face encloses no single region. \
                 {HOLES_APART}",
                match contact {
                    RingPairContact::Vertex { .. } => "at a corner",
                    RingPairContact::VertexOnEdge { .. }
                    | RingPairContact::OtherVertexOnEdge { .. } => {
                        "where a corner of one meets an edge of the other"
                    }
                    RingPairContact::Edge { .. } => "along an edge",
                    RingPairContact::Circles { .. } => "where the two circles cross or touch",
                    RingPairContact::EdgesMeet { .. } => {
                        "where two of their edges cross or touch"
                    }
                }
            ),
            Self::RingPairContactEscalated { source, .. } => write!(
                f,
                concat!(
                    geom_core::undecided!("whether two holes in a face touch"),
                    ". {}"
                ),
                at_rest(holes_apart_end(&source.margin))
            ),
            Self::RingInsideRing { .. } => write!(
                f,
                "a hole in a face lies inside, or crosses into, another of its holes, so the \
                 face encloses no single region. {CYCLES_NEST}"
            ),
            Self::RingPairNestingUndecided { source, .. } => {
                let (why, recourse, _) = classify_contain(source);
                write!(
                    f,
                    "whether a hole in a face lies inside another of its holes could not be \
                     decided: {why}. {recourse}"
                )
            }
            Self::PinchCornerCrossed { .. } => write!(
                f,
                "a face's boundary passes one point twice and crosses itself there, so a \
                 corner of the face holds another of its edges. {DEFECT}"
            ),
            Self::PinchCornerEscalated { source, .. } => write!(
                f,
                concat!(
                    geom_core::undecided!(
                        "whether a face's boundary crosses itself at a point it passes twice"
                    ),
                    ". {}"
                ),
                at_rest(pinch_corner_end(&source.margin))
            ),
            Self::TiedVertexUnread { cause, .. } => match cause {
                crate::TieRefused::InBand(_) => write!(
                    f,
                    concat!(
                        geom_core::undecided!(
                            "whether two edges that leave a vertex along one direction curve \
                             apart there"
                        ),
                        ". {}"
                    ),
                    at_rest(cause.end())
                ),
                crate::TieRefused::Unread => write!(
                    f,
                    "two edges leave a vertex along one direction, and how they curve apart \
                     there could not be read. {}",
                    at_rest(cause.end())
                ),
                crate::TieRefused::CurveAlike => write!(
                    f,
                    "two edges leave a vertex along one direction and curve alike there, so \
                     whether they part is not decided by their curvature. {}",
                    at_rest(cause.end())
                ),
                crate::TieRefused::Narrow(crate::TieGap::Zero) => write!(
                    f,
                    "two edges that meet at a vertex stay within the tolerance of each other \
                     along the shorter of them, and are not read as one curve there, so what \
                     lies between them is too thin to build. {}",
                    at_rest(cause.end())
                ),
                crate::TieRefused::Narrow(crate::TieGap::InBand(_)) => write!(
                    f,
                    concat!(
                        geom_core::undecided!(
                            "whether two edges that meet at a vertex stand apart along the \
                             shorter of them"
                        ),
                        ". {}"
                    ),
                    at_rest(cause.end())
                ),
            },
            Self::RingNestingUndecided { source, .. } => {
                let (why, recourse, _) = classify_contain(source);
                write!(
                    f,
                    "whether a hole in a face lies inside the face's outline could not be \
                     decided: {why}. {recourse}"
                )
            }
            Self::CycleOffFaceSide { .. } => write!(
                f,
                "a loop of a face's boundary lies outside the region another of its loops \
                 bounds, so the face encloses no single region. {CYCLES_NEST}"
            ),
            Self::CycleSideUndecided { source, .. } => write!(
                f,
                concat!(
                    geom_core::undecided!(
                        "which side of one loop of a face's boundary another lies on"
                    ),
                    ". {}"
                ),
                at_rest(cycles_nest_end(&source.margin))
            ),
            Self::EssentialCyclesUnpaired { .. } => write!(
                f,
                "a face on a torus has boundary loops running round the torus that are not \
                 the two edges of one band of it, so the face encloses no single region. \
                 {DEFECT}"
            ),
            // The region the shell bounds is the one out of range: its
            // winding counts the material there twice, or below none.
            Self::ShellWinding { bounded, .. } => write!(
                f,
                "a shell of a solid is placed where its other shells make the space it bounds \
                 count as material {bounded} times, not 0 or 1. {DEFECT}"
            ),
            Self::SolidOuterShells { outer, .. } => write!(
                f,
                "a solid holds {outer} separate pieces of material, and a solid is one piece. \
                 {DEFECT}"
            ),
            Self::VolumeSignUnresolved { limit, volume, .. } => {
                write!(
                    f,
                    "the sign of a solid's volume cannot be read: {}",
                    limit.words()
                )?;
                if let Some((lo, hi)) = volume {
                    write!(f, "; the volume lies in [{lo:e}, {hi:e}] m³")?;
                }
                write!(f, ". {}", limit.ending())
            }
            Self::ShellRoleUndecided { error, .. } => {
                f.write_str("a solid's shells cannot be wound: ")?;
                match at.map(|at| (at, error.recourse(at))) {
                    Some((_, Some(recourse))) => write!(f, "{}. {recourse}", error.payload()),
                    // A nested refusal of the shell door, at a build.
                    Some((at, None)) => write!(
                        f,
                        "{}",
                        // reads-at: build — a nested refusal of the shell door, at a build
                        read_at(error, geom_brep::recourse::at_build(Some(at)))
                    ),
                    None => write!(f, "{}", error.payload()),
                }
            }
            Self::OrientationUndecided { reading, .. } => match reading {
                OrientationUnread::Pair(pair) => write!(
                    f,
                    "which side of a solid's faces its material lies on cannot be read: {}{}",
                    crate::side_reader::PairPayload(pair),
                    ended(at.map(|at| {
                        crate::props::AIMED_PAIR.recourse(RefusedArm::Undecided(&pair.gap), at)
                    }))
                ),
                OrientationUnread::Volume {
                    margin,
                    aimed,
                    set_aside,
                } => {
                    write!(
                        f,
                        "which side of a solid's faces its material lies on cannot be read: {}",
                        crate::side_reader::UnreadRays {
                            aimed: *aimed,
                            set_aside,
                        }
                    )?;
                    // The volume's sign is certified by its enclosure
                    // alone (D10), so an enclosure holding zero about the
                    // body is the kernel's or the file's.
                    match margin {
                        Some(diag) => write!(
                            f,
                            "; and its volume's enclosure holds zero: {}. {DEFECT}",
                            crate::props::EnclosureWords(diag.margin)
                        ),
                        None => write!(f, "; and its volume's enclosure holds zero. {DEFECT}"),
                    }
                }
                OrientationUnread::Ray(source) => write!(
                    f,
                    "which side of a solid's faces its material lies on cannot be read: {}",
                    // The containment door's reading, at a build.
                    // reads-at: build — the containment door's reading, at a build
                    read_at(source, geom_brep::recourse::at_build(at))
                ),
            },
            // The position alone: a witness may carry detail after " — "
            // (the field's contract), which rides in `Debug`.
            Self::UnrecordedContact {
                contact, witness, ..
            } => write!(
                f,
                "{contact} at {} is an unrecorded contact. {}",
                witness.split(" — ").next().unwrap_or(witness),
                crate::contact::CONTACT_RECOURSE_MARKED
            ),
            Self::StaleContactDeclaration { declaration } => write!(
                f,
                "{declaration} names a contact the geometry does not have. \
                 Recourse: where you declared the contact, remove that declaration, \
                 or move the geometry so the contact exists; where an operation \
                 recorded it, this is a kernel defect: report it"
            ),
            Self::ContactContradicted { record, verdict } => write!(
                f,
                "the recorded {} contact is contradicted {}: {}. {}",
                record.class.name(),
                verdict.witness(),
                verdict.fact(),
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            // Two long edges' ends read past their rounding: the
            // precision limit, whose recourse is no move apart.
            Self::CensusEscalated { cause } => {
                let (subject, recourse) = census_escalated_words(cause);
                write!(
                    f,
                    concat!("{}", geom_core::undecided!(), ". {}"),
                    subject,
                    at_rest(recourse)
                )
            }
            Self::CensusUnsupported { subject, cause } => {
                let (why, recourse, _) = classify_census_cause(cause);
                write!(
                    f,
                    "{} could not be checked: {why}. {recourse}",
                    subject_noun(subject)
                )
            }
            Self::CensusLaneUnsupported { .. } => write!(
                f,
                "a pair of faces was not examined, because this structural \
                 check holds no certified chart-overlap lane at any scalar; nothing was \
                 decided about the geometry. Recourse: run the certified check \
                 (validate_pseudomanifold, or validate_pseudomanifold_certificate for a \
                 certificate) at a certifying scalar"
            ),
            Self::ArcEndOffCorner { gaps, .. } => write!(
                f,
                "a face's boundary reads an arc's end off its corner where certification pinned \
                 it: {gaps}. {DEFECT}"
            ),
            Self::CensusUndecidable { a, b, what, .. } => write!(
                f,
                "{} can be neither examined nor cleared: {what}",
                match (a, b) {
                    (EntityId::Face(_), EntityId::Face(_)) => "two faces of different parts",
                    (EntityId::Solid(_), EntityId::Solid(_)) => "two parts",
                    _ => "two parts of the body",
                }
            ),
            Self::FaceThroughEdgeWedge { witness, .. } => write!(
                f,
                "an edge lies in a face of its own part at {witness}, and the face passes \
                 through the material the edge bounds, so the edge pairs two faces with \
                 the face between them. {DEFECT}"
            ),
            Self::FaceThroughEdgeWedgeUndecided { witness, why, .. } => write!(
                f,
                "an edge lies in a face of its own part at {witness}, and whether the face \
                 passes through the material the edge bounds is undecided: {}",
                why.sentence()
            ),
            Self::CoincidentWedgesOverlap { witness, .. } => write!(
                f,
                "two edges lie along one line at {witness}, and the material each bounds \
                 overlaps the other's, so the line holds material twice. {DEFECT}"
            ),
            Self::CoincidentWedgesOverlapUndecided { witness, why, .. } => write!(
                f,
                "two edges lie along one line at {witness}, and whether the material each \
                 bounds overlaps the other's is undecided: {}",
                why.sentence_on_line()
            ),
            Self::BoundaryCrossesItself { witness, .. } => write!(
                f,
                "a part touches itself at {witness}, and its faces there cross each other or \
                 face both ways about one region, so they bound no one material. {DEFECT}"
            ),
            Self::BoundaryCrossesItselfUndecided { witness, why, .. } => write!(
                f,
                "a part touches itself at {witness}, and whether its faces there bound one \
                 material is undecided: {}",
                why.sentence()
            ),
            Self::InstanceInterference { .. } => write!(
                f,
                "two instances overlap: a corner of one lies inside the other \
                 (an interference fit), which no declaration can make valid. Recourse: move \
                 the instances apart"
            ),
            Self::SameSideInterference { .. } => write!(
                f,
                "two instances overlap: a face of each lies on one surface facing the same way, \
                 sharing an area that both hold material under (an interference fit), which no \
                 declaration can make valid. Recourse: move the instances apart"
            ),
            Self::TouchInterference { witness, .. } => write!(
                f,
                "two instances overlap: where they touch at {witness}, the material of each \
                 passes into the other's (an interference fit), which no declaration can make \
                 valid. Recourse: move the instances so they meet without overlapping, or apart"
            ),
            Self::CuspEdgesMissing { witness, .. } => write!(
                f,
                "two faces of one part are pinched together along a line at {witness} with \
                 material between them on both sides, and no edge lies on the line, which owes \
                 two cusp edges. {DEFECT}"
            ),
            Self::MaterialOnBothSides {
                witness, ruling, ..
            } => write!(
                f,
                "two faces of one part touch along a line at {witness} where {}, so the part's \
                 material lies on both sides of a face there. {DEFECT}",
                ruling.fact()
            ),
            Self::DanglingTopology { from, to } => {
                write!(f, "{from} references {to}, which does not resolve")
            }
            Self::DanglingGeometry { from, to } => {
                write!(f, "{from} references {to}, which does not resolve")
            }
            Self::NextPrevMismatch { half_edge } => write!(
                f,
                "half-edge {half_edge}'s next half-edge does not point back to it"
            ),
            Self::LoopCycleOverrun { loop_ } => {
                write!(f, "loop {loop_} does not close within the arena bound")
            }
            Self::ParentLoopMismatch { half_edge, owner } => write!(
                f,
                "half-edge {half_edge} is in loop {owner}'s cycle but names another \
                 loop as its parent"
            ),
            Self::UnreachableHalfEdge { half_edge } => write!(
                f,
                "half-edge {half_edge} is not reached by its loop's boundary"
            ),
            Self::EdgeHalvesIdentical { edge } => write!(
                f,
                "edge {edge}'s two half-edge slots hold the same half-edge"
            ),
            Self::EdgeSlotBackpointerMismatch { edge, half_edge } => write!(
                f,
                "edge {edge} claims half-edge {half_edge}, which points at a different \
                 edge"
            ),
            Self::HalfEdgeUnclaimed { half_edge } => {
                write!(f, "half-edge {half_edge} belongs to no edge")
            }
            Self::HalfEdgeMultiplyClaimed { half_edge, claims } => write!(
                f,
                "half-edge {half_edge} is claimed by {claims} edges, not one"
            ),
            Self::EdgeNotAntiparallel { edge } => write!(
                f,
                "edge {edge}'s half-edges do not run in opposite directions"
            ),
            Self::EmanatingStartMismatch { vertex, emanating } => write!(
                f,
                "vertex {vertex}'s outgoing half-edge {emanating} does not start at it"
            ),
            Self::EmptyLoopVertexWithEmanating {
                vertex,
                empty_loops,
            } => write!(
                f,
                "vertex {vertex} has an outgoing half-edge but is the lone vertex of \
                 {empty_loops} empty loop(s)"
            ),
            Self::LoneVertexWithIncidence { vertex, incident } => write!(
                f,
                "vertex {vertex} has no outgoing half-edge but {incident} half-edge(s) \
                 start at it"
            ),
            Self::VertexOrbitOverrun { vertex } => write!(
                f,
                "the half-edges around vertex {vertex} do not close within the arena \
                 bound"
            ),
            Self::OrbitForeignMember { vertex, half_edge } => write!(
                f,
                "the half-edges around vertex {vertex} include {half_edge}, which \
                 starts at a different vertex"
            ),
            Self::SplitVertexOrbit {
                vertex,
                orbit,
                incident,
            } => write!(
                f,
                "vertex {vertex} is non-manifold: {orbit} half-edge(s) circle it but \
                 {incident} start at it"
            ),
            Self::OuterListedAsRing { face } => {
                write!(f, "face {face} lists its outline among its holes")
            }
            Self::BackPointerMismatch {
                child,
                stored,
                owner,
            } => write!(f, "{child} points back at {stored} but is owned by {owner}"),
            Self::OrphanEntity { entity } => {
                write!(f, "{entity} belongs to nothing")
            }
            Self::MultiplyOwned { child, owners } => {
                write!(f, "{child} has {owners} owners, not one")
            }
            Self::OrphanGeometry { geometry } => {
                write!(f, "{geometry} is used by nothing")
            }
            Self::Unmovable { found } => {
                write!(f, "the finished body could not be moved: {found}")
            }
            Self::SolidWithoutShells { solid } => {
                write!(f, "solid {solid} has no shells")
            }
            Self::ShellWithoutFaces { shell } => {
                write!(f, "shell {shell} has no faces")
            }
            Self::EdgeAcrossShells {
                edge,
                shell_plus,
                shell_minus,
            } => write!(
                f,
                "edge {edge}'s two halves lie in different shells ({shell_plus} and \
                 {shell_minus})"
            ),
            Self::MissingProvenance { entity } => {
                write!(f, "{entity} has no provenance record")
            }
            Self::LeakedProvenance { entity } => {
                write!(f, "a provenance record outlives {entity}")
            }
            Self::ScaffoldingEmptyLoop { loop_ } => write!(
                f,
                "loop {loop_} is an empty construction loop left in a closed solid"
            ),
            Self::ScaffoldingStrutVertex { vertex } => write!(
                f,
                "vertex {vertex} ends a construction strut left in a closed solid"
            ),
            Self::ShellDisconnected { shell, components } => write!(
                f,
                "shell {shell} falls into {components} separate pieces, not one"
            ),
            Self::NullScaffoldShared { curve, edges } => write!(
                f,
                "construction curve {curve} is shared by {edges} edges, not one"
            ),
            Self::LeakedNullFaceRecord { face } => {
                write!(f, "a construction record outlives its face {face}")
            }
            Self::StaleNullFaceLoop { face, named_loop } => write!(
                f,
                "a construction record on face {face} names loop {named_loop}, which \
                 no longer exists"
            ),
            Self::StaleNullFaceOwnership { face, named_loop } => write!(
                f,
                "a construction record on face {face} names loop {named_loop}, which \
                 that face no longer holds"
            ),
            Self::NullEdgeAtRest { edge } => write!(
                f,
                "edge {edge} is a construction edge left in a finished body"
            ),
            Self::NullFaceAtRest { face } => write!(
                f,
                "face {face} is a construction face left in a finished body"
            ),
        }
    }
}

impl ValidationError {
    /// **What this finding is to a caller of the door whose result it
    /// refuses** ([`geom_core::ladder::Refusal`]): the class of its own
    /// words at rest, read off the one decision that picks them, never a
    /// second table beside them (`[failure.taxonomy]`, `[tolerance]`'s
    /// structural act, [`geom_brep::recourse::Standing`]):
    ///
    /// - a payload states its own standing beside its ending, and the
    ///   finding asks it (a door's certificate, a chart region, a meeting,
    ///   a containment, a measurement, a tie, a touch, a join);
    /// - a decision of the finding's own ends through one
    ///   [`geom_brep::recourse::End`] that its words render and its
    ///   standing reads;
    /// - a definite contradiction of what is stored, a broken structure,
    ///   and a payload not yet split by cause abort (a body the door built
    ///   wrong, or a finding a reader cannot class).
    ///
    /// **A margin that could not be read** stands as its arm's ending
    /// reads, like every other: ended in its lever and a note (an
    /// unreadable margin may be a defect worth reporting), it stands in
    /// band, the move its words offer; ended in a defect, it aborts. A
    /// ladder keeps such a margin as a limit ([`geom_core::ladder::Kept::of`]),
    /// which is that climb's control, not this standing.
    ///
    /// **Where a payload's ladder standing and its words part, the words
    /// decide**: a payload's own `refusal()` that a climb reads to keep or
    /// stop is that climb's control, and where its class and the ending
    /// the finding renders at rest disagree (a mass property's spanning
    /// nappe, a chart region with no outline), the finding stands as its
    /// ending reads. Each such arm follows its ending, not its ladder.
    ///
    /// Row 2 is spelled [`Refusal::Limit`] until the ladder carries its own
    /// arm (`work/onecopy/row-2-is-a-typed-standing-in-code.md`).
    /// Exhaustive at every level: no arm, the finding's or a payload's,
    /// falls through to a catch-all.
    ///
    /// # Errors
    ///
    /// [`Aborts`] for a definite finding.
    #[allow(clippy::too_many_lines)] // one arm per finding
    pub fn refusal(&self) -> Standing {
        use crate::merge_faces::MergeCoplanarError as Merge;
        // reads-at: at_rest — a finding's standing is read at the at-rest door
        let rest = Reading::AtRest;
        match self {
            // A payload's own standing, beside its ending.
            Self::ApproxCertification { error, .. } => classify_offset_fit(error).2,
            Self::EdgeCertification { error, .. } => classify_certify(error).2,
            Self::Pcurve { finding } => classify_pcurve(finding).2,
            Self::PlanarFaceResidual { .. }
            | Self::PlanarFaceEscalated { .. }
            | Self::PlanarBoundaryResidual { .. }
            | Self::PlanarBoundaryEscalated { .. } => self
                .incidence_read()
                .map_or(Err(Aborts), |read| read.standing(rest)),
            Self::VolumeUncomputable { source, .. } => classify_mass_props(source).standing,
            Self::VolumeSignUnresolved { limit, .. } => limit.end().standing(rest),
            Self::ShellRoleUndecided { error, .. } => shell_role_standing(error),
            Self::OrientationUndecided { reading, .. } => match reading {
                OrientationUnread::Pair(pair) => geom_brep::recourse::End::Sized(
                    crate::props::AIMED_PAIR,
                    RefusedArm::Undecided(&pair.gap),
                )
                .standing(rest),
                OrientationUnread::Volume { .. } => Err(Aborts),
                OrientationUnread::Ray(source) => source.refusal(),
            },
            Self::RingNestingUndecided { source, .. }
            | Self::RingPairNestingUndecided { source, .. } => classify_contain(source).2,
            Self::CensusUnsupported { cause, .. } => classify_census_cause(cause).2,
            Self::ChartSingularityUndecided { reading, .. } => reading.end().standing(rest),
            // A chart image's own refusal stands as its words read
            // (`JoinUndecided::at_rest_refusal`).
            Self::JoinUndecidedAtRest { undecided } => undecided.at_rest_refusal(),
            Self::TiedVertexUnread { cause, .. } => cause.refusal(),
            Self::FaceThroughEdgeWedgeUndecided { why, .. }
            | Self::BoundaryCrossesItselfUndecided { why, .. } => why.at_rest().1,
            Self::CoincidentWedgesOverlapUndecided { why, .. } => why.at_rest_on_line().1,
            Self::SessionBoxUncovered { cause, .. } => match cause {
                UncoveredCause::Edge(why) => why.refusal(),
                UncoveredCause::NotDescribed
                | UncoveredCause::PoisonedNet
                | UncoveredCause::InfiniteNet
                | UncoveredCause::Datum(..)
                | UncoveredCause::Unnamed(_)
                | UncoveredCause::LoneVertex
                | UncoveredCause::NoLoop(_) => Err(Aborts),
            },
            // A decision of the finding's own, through its one ending.
            Self::SliverDihedral { check, cause, .. } => check.end(cause).standing(rest),
            // Its Zero is a size the model chose, an arm too short or a gap
            // too narrow, which the decision's move lever opens, so it
            // stands as that sized decision; a tie's Zero
            // (`TieRefused::Narrow(TieGap::Zero)`) is two sides within the
            // zero of each other, which no act built reads, so unbuilt.
            Self::NoDihedralArm { verdict, .. } => {
                geom_brep::recourse::End::Sized(geom_brep::DIHEDRAL_ARM, verdict.arm())
                    .standing(rest)
            }
            Self::WrapTipUndecided { cause, .. } => geom_brep::recourse::End::Sized(
                geom_brep::chart_singularity::WRAP_TIP,
                RefusedArm::Undecided(cause),
            )
            .standing(rest),
            Self::RingContactEscalated { source, .. } => {
                hole_inside_end(&source.margin).standing(rest)
            }
            Self::RingPairContactEscalated { source, .. } => {
                holes_apart_end(&source.margin).standing(rest)
            }
            Self::CycleSideUndecided { source, .. } => {
                cycles_nest_end(&source.margin).standing(rest)
            }
            Self::PinchCornerEscalated { source, .. } => {
                pinch_corner_end(&source.margin).standing(rest)
            }
            Self::CensusEscalated { cause } => census_escalated_words(cause).1.standing(rest),
            Self::MergeUndecidedAtRest { refusal, .. } => match &**refusal {
                Merge::Escalated { diag, .. } => Ok(Refusal::Margin(*diag)),
                // Its words end in the edge-on-faces lever alone (a move),
                // so it stands as that lever's ending does.
                Merge::KeptBoundaryOffFace { .. } => {
                    geom_brep::recourse::End::lever(crate::merge_faces::EDGE_ON_FACES_LEVER)
                        .standing(rest)
                }
                // A configuration the merge does not take yet: its words end
                // "no way through yet", row 2.
                Merge::UnsupportedConfiguration { .. } | Merge::PeriodClosure { .. } => {
                    Ok(Refusal::Limit)
                }
                // The class reading's own standing: its worst cell's margin
                // in band, in band definite, a limit unread.
                Merge::ClassUnheld { refusal } => Ok(refusal.refusal()),
                // The merge's other refusals end in their own words, which
                // mix classes; none is split yet
                // (`work/embedcorner/findings-that-abort-though-not-definite.md`).
                Merge::InputNotClosed { .. }
                | Merge::ResultNotClosed { .. }
                | Merge::GroupNotClosed { .. }
                | Merge::GroupKindSplit { .. }
                | Merge::PoisonedSurfaceDescription { .. }
                | Merge::Op { .. }
                | Merge::OneRecordUncertified { .. }
                | Merge::PairExtentUnread { .. }
                | Merge::MergedFaceRoleAmbiguous { .. }
                | Merge::Band { .. }
                | Merge::Pcurve { .. }
                | Merge::Join { .. }
                | Merge::KeptBoundaryUndescribed { .. }
                | Merge::KeptBoundaryMixed { .. }
                | Merge::KeptBoundaryUndecided { .. } => Err(Aborts),
            },
            Self::MixedDihedral { stations, .. } => {
                if stations.is_first_order() {
                    Ok(Refusal::InBand)
                } else {
                    Err(Aborts)
                }
            }
            // Within the band of a half-sphere threshold.
            Self::SeamRegionCoverUnresolved { .. } => Ok(Refusal::InBand),
            Self::CensusUndecidable { reason, .. } => match reason {
                Undecidable::ThinInBand => Ok(Refusal::InBand),
                // A pair the census could not examine, or a broken part it
                // could not walk: the finding carries which only in its
                // words (`work/embedcorner/findings-that-abort-though-not-definite.md`).
                Undecidable::MayOverlap => Err(Aborts),
            },
            // A lane the kernel does not run here, or a bound it cannot
            // tighten: row 2. Where its words name a change to the model
            // that avoids the lane, row 2 still holds: the lever steps
            // round the lane, it does not make the kernel read it
            // (`finish::standing_tests::ROW_TWO_WITH_A_LEVER`).
            Self::ApproxLaneUnsupported { .. }
            | Self::SheetApexReached { .. }
            | Self::SessionBoxUnshown { .. }
            | Self::CensusLaneUnsupported { .. } => Ok(Refusal::Limit),
            // Definite: a contradiction of what is stored, a broken
            // structure, or invalid input whose words name its lever
            // (row 1(a)).
            Self::OutsideSessionBox { .. }
            | Self::PastRoundingReach { .. }
            | Self::Band { .. }
            | Self::DanglingDescription { .. }
            | Self::UncertifiableSurface { .. }
            | Self::PoisonedSurfaceDescription { .. }
            | Self::PoisonedSurfaceDatum { .. }
            | Self::PoisonedCurveDatum { .. }
            | Self::CreasedSurface { .. }
            | Self::CreasedCurve { .. }
            | Self::DescriptionNotAdjacent { .. }
            | Self::TransverseNotIntrinsic { .. }
            | Self::ScaffoldAtRest { .. }
            | Self::JoinableVertexAtRest { .. }
            | Self::MergeableFacesAtRest { .. }
            | Self::TangentNotIntrinsic { .. }
            | Self::LaminaWedge { .. }
            | Self::LoopRoleInverted { .. }
            | Self::CurvedSenseInverted { .. }
            | Self::SeamRegionOvercovered { .. }
            | Self::ChartSingularityNotAVertex { .. }
            | Self::WrapTipOffChartSingularity { .. }
            | Self::WrapTipWithoutChartSingularity { .. }
            | Self::NegativeVolume { .. }
            | Self::SliverInsideOut { .. }
            | Self::RingMeetsOuter { .. }
            | Self::RingOutsideOuter { .. }
            | Self::CycleOffFaceSide { .. }
            | Self::EssentialCyclesUnpaired { .. }
            | Self::RingMeetsRing { .. }
            | Self::RingInsideRing { .. }
            | Self::PinchCornerCrossed { .. }
            | Self::ShellWinding { .. }
            | Self::SolidOuterShells { .. }
            | Self::UnrecordedContact { .. }
            | Self::StaleContactDeclaration { .. }
            | Self::ContactContradicted { .. }
            | Self::FaceThroughEdgeWedge { .. }
            | Self::CoincidentWedgesOverlap { .. }
            | Self::BoundaryCrossesItself { .. }
            | Self::ArcEndOffCorner { .. }
            | Self::InstanceInterference { .. }
            | Self::SameSideInterference { .. }
            | Self::TouchInterference { .. }
            | Self::CuspEdgesMissing { .. }
            | Self::MaterialOnBothSides { .. }
            | Self::DanglingTopology { .. }
            | Self::DanglingGeometry { .. }
            | Self::NextPrevMismatch { .. }
            | Self::LoopCycleOverrun { .. }
            | Self::ParentLoopMismatch { .. }
            | Self::UnreachableHalfEdge { .. }
            | Self::EdgeHalvesIdentical { .. }
            | Self::EdgeSlotBackpointerMismatch { .. }
            | Self::HalfEdgeUnclaimed { .. }
            | Self::HalfEdgeMultiplyClaimed { .. }
            | Self::EdgeNotAntiparallel { .. }
            | Self::EmanatingStartMismatch { .. }
            | Self::EmptyLoopVertexWithEmanating { .. }
            | Self::LoneVertexWithIncidence { .. }
            | Self::VertexOrbitOverrun { .. }
            | Self::OrbitForeignMember { .. }
            | Self::SplitVertexOrbit { .. }
            | Self::OuterListedAsRing { .. }
            | Self::BackPointerMismatch { .. }
            | Self::OrphanEntity { .. }
            | Self::MultiplyOwned { .. }
            | Self::OrphanGeometry { .. }
            | Self::Unmovable { .. }
            | Self::SolidWithoutShells { .. }
            | Self::ShellWithoutFaces { .. }
            | Self::EdgeAcrossShells { .. }
            | Self::MissingProvenance { .. }
            | Self::LeakedProvenance { .. }
            | Self::ScaffoldingEmptyLoop { .. }
            | Self::ScaffoldingStrutVertex { .. }
            | Self::ShellDisconnected { .. }
            | Self::NullScaffoldShared { .. }
            | Self::LeakedNullFaceRecord { .. }
            | Self::StaleNullFaceLoop { .. }
            | Self::StaleNullFaceOwnership { .. }
            | Self::NullEdgeAtRest { .. }
            | Self::NullFaceAtRest { .. } => Err(Aborts),
        }
    }
}

/// [`ValidationError::ShellRoleUndecided`]'s standing: the shell-role
/// reading's own ending's class where the refusal is that reading's
/// ([`crate::props::ShellClassifyError::end`]), and a nested refusal's own
/// standing where it is a measurement's or a ray's.
fn shell_role_standing(error: &crate::props::ShellClassifyError) -> Standing {
    use crate::props::ShellClassifyError as S;
    match error {
        S::Props { source, .. } => classify_mass_props(source).standing,
        S::Ray { source, .. } => source.refusal(),
        S::Corner { volume, .. } => shell_role_standing(volume),
        // A band the run's tolerance cannot form: invalid input, row 1(a).
        S::Band { .. } => Err(Aborts),
        S::Escalated { .. }
        | S::RayInBand { .. }
        | S::ZeroVolume { .. }
        | S::Straddles { .. }
        | S::SignUnresolved { .. } => error
            .end()
            // reads-at: at_rest — a shell-role finding's standing is read at the at-rest door
            .map_or(Err(Aborts), |end| end.standing(Reading::AtRest)),
    }
}

geom_brep::ended_by_write!(ValidationError);

impl std::error::Error for ValidationError {}

/// How a ring meets its face's outer loop
/// ([`ValidationError::RingMeetsOuter`]) — the six shapes check 9's
/// contact arms can find.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(RingContactKind), vis(pub(crate)), derive(strum::EnumIter))
)]
pub enum RingContact {
    /// A vertex of the ring stands on a vertex of the outer loop.
    Vertex {
        /// The ring's vertex.
        ring_vertex: VertexKey,
        /// The outer loop's vertex it stands on.
        outer_vertex: VertexKey,
    },
    /// A vertex of the ring stands on the INTERIOR of an edge of the
    /// outer loop — the shape neither of the other two arms can see,
    /// because it is a vertex of one loop and an interior point of the
    /// other.
    VertexOnEdge {
        /// The ring's vertex.
        ring_vertex: VertexKey,
        /// The outer loop's edge it stands on.
        outer_edge: EdgeKey,
    },
    /// An edge of the ring runs ALONG an edge of the outer loop —
    /// sampled interior points of the ring's edge all lie on the outer
    /// edge's LOCUS, and (on a line, whose locus runs past the trim)
    /// at least one of them lies strictly between that edge's
    /// endpoints, so the two share a positive-length arc rather than
    /// meeting at a point.
    Edge {
        /// The ring's edge.
        ring_edge: EdgeKey,
        /// The outer loop's edge it runs along.
        outer_edge: EdgeKey,
    },
    /// A vertex of the OUTER loop stands on the interior of an edge of
    /// the ring — [`Self::VertexOnEdge`] with the roles swapped, the
    /// touch a reflex corner of the outer boundary makes against the
    /// hole.
    OuterVertexOnEdge {
        /// The outer loop's vertex.
        outer_vertex: VertexKey,
        /// The ring's edge it stands on.
        ring_edge: EdgeKey,
    },
    /// The ring and the outer loop are two WHOLE circles — each read
    /// by [`crate::contain::loop_circle`] — that cross or
    /// touch: their centre distance lies between the difference of
    /// their radii and the sum, both ends included. Named by LOOP,
    /// because a crossing need not put a ring vertex outside, or
    /// anywhere near the points where the two circles meet.
    Circles {
        /// The ring.
        ring_loop: LoopKey,
        /// The outer loop.
        outer_loop: LoopKey,
    },
    /// An edge of the ring and an edge of the outer loop share a POINT
    /// that is a vertex of neither loop: a transversal crossing or a
    /// one-point tangency. Found by intersecting the two edges' `Line`
    /// and `Circle` carriers and testing each meeting point against
    /// both edges' trims.
    EdgesMeet {
        /// The ring's edge.
        ring_edge: EdgeKey,
        /// The outer loop's edge it meets.
        outer_edge: EdgeKey,
    },
}

impl fmt::Display for RingContact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vertex {
                ring_vertex,
                outer_vertex,
            } => write!(f, "{ring_vertex} stands on the outer loop's {outer_vertex}"),
            Self::VertexOnEdge {
                ring_vertex,
                outer_edge,
            } => write!(
                f,
                "{ring_vertex} stands on the interior of the outer loop's {outer_edge}"
            ),
            Self::Edge {
                ring_edge,
                outer_edge,
            } => write!(f, "{ring_edge} runs along the outer loop's {outer_edge}"),
            Self::OuterVertexOnEdge {
                outer_vertex,
                ring_edge,
            } => write!(
                f,
                "the outer loop's {outer_vertex} stands on the interior of {ring_edge}"
            ),
            Self::Circles {
                ring_loop,
                outer_loop,
            } => write!(
                f,
                "the ring's circle {ring_loop} crosses or touches the outer loop's circle \
                 {outer_loop}"
            ),
            Self::EdgesMeet {
                ring_edge,
                outer_edge,
            } => write!(
                f,
                "{ring_edge} crosses or touches the outer loop's {outer_edge} at a point"
            ),
        }
    }
}

/// How two rings of one face meet ([`ValidationError::RingMeetsRing`]):
/// [`RingContact`]'s six shapes, read between `ring` and an earlier
/// ring `other` of the same face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(RingPairContactKind), vis(pub(crate)), derive(strum::EnumIter))
)]
pub enum RingPairContact {
    /// A vertex of `ring` stands on a vertex of `other`.
    Vertex {
        /// `ring`'s vertex.
        ring_vertex: VertexKey,
        /// `other`'s vertex it stands on.
        other_vertex: VertexKey,
    },
    /// A vertex of `ring` stands on the interior of an edge of `other`.
    VertexOnEdge {
        /// `ring`'s vertex.
        ring_vertex: VertexKey,
        /// `other`'s edge it stands on.
        other_edge: EdgeKey,
    },
    /// An edge of `ring` runs along an edge of `other`.
    Edge {
        /// `ring`'s edge.
        ring_edge: EdgeKey,
        /// `other`'s edge it runs along.
        other_edge: EdgeKey,
    },
    /// A vertex of `other` stands on the interior of an edge of `ring`.
    OtherVertexOnEdge {
        /// `other`'s vertex.
        other_vertex: VertexKey,
        /// `ring`'s edge it stands on.
        ring_edge: EdgeKey,
    },
    /// The two rings are two whole circles that cross or touch.
    Circles {
        /// `ring`'s loop.
        ring_loop: LoopKey,
        /// `other`'s loop.
        other_loop: LoopKey,
    },
    /// An edge of each crosses or touches the other at a point that is
    /// a vertex of neither.
    EdgesMeet {
        /// `ring`'s edge.
        ring_edge: EdgeKey,
        /// `other`'s edge it meets.
        other_edge: EdgeKey,
    },
}

impl RingPairContact {
    /// The pair's contact from the arms' answer for `other` read in the
    /// outer loop's seat ([`ring_outer_contact_about_as`]).
    fn of(contact: RingContact) -> Self {
        match contact {
            RingContact::Vertex {
                ring_vertex,
                outer_vertex,
            } => Self::Vertex {
                ring_vertex,
                other_vertex: outer_vertex,
            },
            RingContact::VertexOnEdge {
                ring_vertex,
                outer_edge,
            } => Self::VertexOnEdge {
                ring_vertex,
                other_edge: outer_edge,
            },
            RingContact::Edge {
                ring_edge,
                outer_edge,
            } => Self::Edge {
                ring_edge,
                other_edge: outer_edge,
            },
            RingContact::OuterVertexOnEdge {
                outer_vertex,
                ring_edge,
            } => Self::OtherVertexOnEdge {
                other_vertex: outer_vertex,
                ring_edge,
            },
            RingContact::Circles {
                ring_loop,
                outer_loop,
            } => Self::Circles {
                ring_loop,
                other_loop: outer_loop,
            },
            RingContact::EdgesMeet {
                ring_edge,
                outer_edge,
            } => Self::EdgesMeet {
                ring_edge,
                other_edge: outer_edge,
            },
        }
    }
}

impl fmt::Display for RingPairContact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vertex {
                ring_vertex,
                other_vertex,
            } => write!(f, "{ring_vertex} stands on the other ring's {other_vertex}"),
            Self::VertexOnEdge {
                ring_vertex,
                other_edge,
            } => write!(
                f,
                "{ring_vertex} stands on the interior of the other ring's {other_edge}"
            ),
            Self::Edge {
                ring_edge,
                other_edge,
            } => write!(f, "{ring_edge} runs along the other ring's {other_edge}"),
            Self::OtherVertexOnEdge {
                other_vertex,
                ring_edge,
            } => write!(
                f,
                "the other ring's {other_vertex} stands on the interior of {ring_edge}"
            ),
            Self::Circles {
                ring_loop,
                other_loop,
            } => write!(
                f,
                "the ring's circle {ring_loop} crosses or touches the other ring's circle \
                 {other_loop}"
            ),
            Self::EdgesMeet {
                ring_edge,
                other_edge,
            } => write!(
                f,
                "{ring_edge} crosses or touches the other ring's {other_edge} at a point"
            ),
        }
    }
}

/// Counts one resolved reference to `key` (dangling keys never reach
/// here). `SecondaryMap` rather than a hash map: typed per key kind and
/// deterministic to sweep, per the crate's D9 iteration invariant.
fn count_ref<K: Key>(counts: &mut SecondaryMap<K, usize>, key: K) {
    let n = counts.get(key).copied().unwrap_or(0);
    counts.insert(key, n + 1);
}

/// Counts one owning reference to `key` and remembers the owner. Only
/// the count is meaningful when it ends up ≠ 1; the remembered owner is
/// consulted for back-pointer comparison exactly when the count is 1
/// (in which case it is *the* owner).
fn count_owner<K: Key, O: Copy>(counts: &mut SecondaryMap<K, (usize, O)>, key: K, owner: O) {
    let n = counts.get(key).map_or(0, |(n, _)| *n);
    counts.insert(key, (n + 1, owner));
}

/// Each vertex's valence: the number of half-edges starting at it (a
/// self-loop contributes two), counted over resolving `start`
/// references only, so it is meaningful even on bodies with unrelated
/// tier-1 errors, with one documented echo: a dangling `start` (a pass-1
/// error) deflates its true vertex's count and can surface in tier 2 as
/// a spurious strut (module docs, cascade discipline; pinned by the
/// promoted review probe; unreachable through the public API). A vertex
/// no half-edge starts at has no entry.
fn valences<T: Real>(body: &Body<T>) -> SecondaryMap<VertexKey, usize> {
    let mut incidence: SecondaryMap<VertexKey, usize> = SecondaryMap::new();
    for (_, he) in body.half_edges.iter() {
        if body.vertices.contains_key(he.start) {
            count_ref(&mut incidence, he.start);
        }
    }
    incidence
}

/// **Whether `edge` is a wrap edge**: its stored certified carrier is
/// described as its face's wrap edge (`EdgeDescription::is_wrap`), so
/// the reading is structural and takes no ε. `false` for an edge key or
/// curve the body does not hold, or a carrier not yet certified: tier 2
/// reads it ([`closed_by_tier`] through [`wrap_tips`]) on a body tier 1
/// may refuse, where a dangling curve is tier 1's finding to report, so
/// the curve is read raw rather than as a link.
///
/// This is the one home of the wrap flag both tip readings take:
/// [`wrap_tips`] (a valence-1 end of a wrap edge) and [`wrap_tip_at`]
/// (a wrap edge whose two ends differ, met at one of them by a corner
/// it bounds both ways). Their vertex
/// readings stay two, because valence counts every half-edge at the
/// vertex: mid-run, while the Boolean mints struts at a tip, the struts
/// already minted there raise its valence past 1 and [`wrap_tips`] stops
/// reading it, where the corner still reads it. At rest the two agree on
/// every tip, which the sweep suite's
/// `the_two_tip_readings_agree_on_every_wrap_bearing_body` checks.
pub(crate) fn wraps<T: Real>(body: &Body<T>, edge: EdgeKey) -> bool {
    body.edges
        .get(edge)
        .and_then(|edge| body.curves.get(edge.curve))
        .and_then(CurveGeom::certified)
        .is_some_and(|curve| curve.description().is_wrap())
}

/// **Whether `edge`, met at `vertex`, is a wrap edge's tip there**, read
/// at one corner (the Boolean's strut facing asks it,
/// `boolean::insert::strut_faces_first`'s `tip`): a wrap edge ([`wraps`])
/// whose two ends differ, `vertex` one of them. At rest it is
/// [`wrap_tips`]' set: a corner bounded both ways by one edge of two
/// ends is that edge's halves following each other round `vertex`, so
/// its orbit holds no other edge. Why the two readings stay two is
/// [`wraps`]'.
pub(crate) fn wrap_tip_at<T: Decide>(body: &Body<T>, vertex: VertexKey, edge: EdgeKey) -> bool {
    let e = crate::live::proven(&body.edges, edge, EntityId::Edge);
    let ends = [Some(e.he_plus), body.mate(e.he_plus)]
        .map(|h| h.and_then(|h| body.get_half_edge(h)).map(|d| d.start));
    wraps(body, edge) && ends[0] != ends[1] && ends.contains(&Some(vertex))
}

/// **A body's wrap tips** (DESIGN `[topology]`, the seam clause), each
/// keyed to the one half-edge leaving it: a tip is any valence-1 end
/// ([`valences`]) of a wrap edge, the face's seam kept to its end, where
/// the face's loop walks the edge out and straight back. Both ends of a
/// lone wrap edge are tips (the one-face ball's pole-to-pole meridian).
/// The wrap flag is [`wraps`]'. Where a tip lies is tier 3's
/// (`crate::pcurves::pcurve_pass`). The valence-1 end is the vertex
/// [`crate::surface_boundary::tips`] reads off a loop (a half-edge its
/// loop follows by its own mate), counted here so that a body whose
/// rotations tier 1 has not yet closed still reads.
pub(crate) fn wrap_tips<T: Real>(body: &Body<T>) -> SecondaryMap<VertexKey, HalfEdgeKey> {
    let valence = valences(body);
    let mut tips = SecondaryMap::new();
    for (he_key, he) in body.half_edges.iter() {
        if wraps(body, he.edge) && valence.get(he.start) == Some(&1) {
            tips.insert(he.start, he_key);
        }
    }
    tips
}

/// Tier 1's full result: the error vector plus the per-shell component
/// counts when the component pass ran (`None` when its gate — passes
/// 1–7 clean — did not hold). Tier 2 reuses the counts for its c = 1
/// check instead of re-enumerating.
struct Tier1Report {
    errors: Vec<ValidationError>,
    /// `(shell, component count)` in shell-arena order.
    shell_components: Option<Vec<(ShellKey, usize)>>,
}

/// Validates a body's **tier-1** ("euler-valid") structural coherence,
/// collecting **all** failures.
///
/// The check set, the report order, the cascade discipline, and the two
/// validity tiers are documented in the [module docs](self). The empty
/// body validates vacuously. Every Euler-reachable state passes;
/// construction scaffolding is banned only by tier 2
/// ([`validate_closed`]).
///
/// # Errors
///
/// A non-empty vector of every [`ValidationError`] found, in the
/// documented deterministic order.
pub fn validate<T: Real>(body: &Body<T>) -> Result<(), Vec<ValidationError>> {
    let report = tier1(body);
    if report.errors.is_empty() {
        Ok(())
    } else {
        Err(report.errors)
    }
}

/// Validates a body as a **tier-2 "closed solid"**: all of tier 1
/// ([`validate`]) plus the at-rest bans on construction scaffolding —
/// no empty loops, no valence-1 vertices (struts), and every shell's
/// incidence complex connected (c = 1). See the [module docs](self) for
/// the ratified tier semantics (laminae are deliberately *not* banned).
///
/// Tier-2 failures are appended after all tier-1 errors, in the
/// documented order: empty loops (loop-arena order), valence-1 vertices
/// (vertex-arena order), disconnected shells (shell-arena order). The
/// connectivity check reads pass 11's component count, and so shares
/// its gate (passes 1–7 clean); a face-less shell is
/// reported by the tier-1 arity floor alone (c = 0 is not double-
/// reported here). The empty body validates vacuously.
///
/// # Errors
///
/// A non-empty vector of every [`ValidationError`] found, tier 1 first,
/// in the documented deterministic order.
pub fn validate_closed<T: Real>(body: &Body<T>) -> Result<(), Vec<ValidationError>> {
    let (mut errors, scaffolding) = closed_by_tier(body);
    errors.extend(scaffolding);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// [`validate_closed`]'s findings split by tier: `(tier 1, tier 2)`,
/// each in its documented order. A door that answers a structurally
/// broken body and a body still carrying scaffolding differently reads
/// the split here rather than classifying the variants itself.
pub(crate) fn closed_by_tier<T: Real>(
    body: &Body<T>,
) -> (Vec<ValidationError>, Vec<ValidationError>) {
    let Tier1Report {
        errors: tier1_errors,
        shell_components,
    } = tier1(body);
    let mut errors = Vec::new();

    // Tier 2, check 1: no empty loops (loop-arena order).
    for (loop_key, loop_) in body.loops.iter() {
        if matches!(loop_.boundary, LoopBoundary::Empty { .. }) {
            errors.push(ValidationError::ScaffoldingEmptyLoop { loop_: loop_key });
        }
    }

    // Tier 2, check 2: no valence-1 vertices but a wrap edge's tip
    // (vertex-arena order), read off the stored wrap flag and the
    // valences [`wrap_tips`] counts, so structural and ε-free.
    let tips = wrap_tips(body);
    for (vertex_key, valence) in valences(body).iter() {
        if *valence == 1 && !tips.contains_key(vertex_key) {
            errors.push(ValidationError::ScaffoldingStrutVertex { vertex: vertex_key });
        }
    }

    // Tier 2, check 3: c = 1 per shell (shell-arena order), from the
    // tier-1 component enumeration. c = 0 (a face-less shell) is the
    // tier-1 arity floor's report, not a disconnection.
    if let Some(per_shell) = shell_components {
        for (shell, components) in per_shell {
            if components >= 2 {
                errors.push(ValidationError::ShellDisconnected { shell, components });
            }
        }
    }

    // Tier 2, check 4 (M3 PR 1): no null entities at rest — null edges
    // (edge-arena order) and null-face records (record slot order) are
    // ch. 14/15 surgery transients, refused by name exactly like the
    // other scaffolding shapes (see `crate::null`).
    for (edge_key, edge) in body.edges.iter() {
        if matches!(
            body.curves.get(edge.curve),
            Some(CurveGeom::NullScaffold(_))
        ) {
            errors.push(ValidationError::NullEdgeAtRest { edge: edge_key });
        }
    }
    for (face_key, _) in body.null_faces.iter() {
        if body.faces.contains_key(face_key) {
            errors.push(ValidationError::NullFaceAtRest { face: face_key });
        }
    }

    (tier1_errors, errors)
}

/// Validates a body as a **tier-3 "geometric" solid** (M2 PR 3 — the
/// tier's start): all of tier 2 ([`validate_closed`]), then the
/// geometric re-checks at rest, in documented order:
///
/// 1. **Surface implementedness** (faces, arena order): a pending
///    slot reports [`ValidationError::UncertifiableSurface`], a `Nurbs`
///    net carrying a control point that is not a finite number reports
///    [`ValidationError::PoisonedSurfaceDescription`], and a net whose
///    knots hold a crease, an interior run of multiplicity at least the
///    degree, reports [`ValidationError::CreasedSurface`] (a face chart
///    is C¹ by its knot structure strictly inside its cell, DESIGN
///    `[topology]`); every analytic surface's stored datums
///    are numbers, and none of its directions is the zero vector
///    ([`ValidationError::PoisonedSurfaceDatum`]). Each scalar datum
///    lies inside its convention by its type (a radius, D3's ring
///    `R > r > 0`, a sheet's range, a half-angle), decided where the
///    surface was minted, so none is read here. Then the same
///    datum read over every edge's carrier, a `Nurbs` carrier's control
///    net included (edges, arena order):
///    [`ValidationError::PoisonedCurveDatum`]; a carrier's sizes are held
///    by their types, so none is read against a convention. A `Nurbs`
///    carrier's crease reports [`ValidationError::CreasedCurve`].
/// 2. **Carrier re-certification** (edges, arena order): every edge's
///    stored [`geom_brep::EdgeCurve`] re-runs its full D4 ¶2
///    certification — endpoint pinning against the edge's own vertices'
///    points (`he_plus` forward order), description residuals at the
///    fixed schedule, transversality for `Intersection` — with the same
///    deterministic sampling as at attachment
///    ([`ValidationError::EdgeCertification`]); then the
///    **description-adjacency coherence** check, the at-rest reading
///    (`Named::adjacent_at_rest` in `crate::attach`, which states the
///    rule) ([`ValidationError::DescriptionNotAdjacent`]).
/// 3. **Planar-face corners** (faces, arena order; per face the outer
///    loop then rings in list order, vertices in cycle order): every
///    vertex of a face whose surface is a plane is read on that plane by
///    the mint's incidence decider ([`geom_brep::read_point_incidence`];
///    [`ValidationError::PlanarFaceResidual`] /
///    [`ValidationError::PlanarFaceEscalated`]) — the stored plane
///    equations checked against their corners at rest.
/// 4. **Dihedral classification** (edges, arena order): at the interior
///    schedule samples (i = 1…7 — endpoints excluded: vertices may sit
///    on surface singularities like the cone apex, where angular
///    classification honestly poisons), the wedge between the edge's
///    two faces' surfaces classifies **definitely** — transverse corner
///    or smooth seam, never sliver
///    ([`ValidationError::SliverDihedral`]; first failing sample
///    reported, one error per edge). Implicit-form gradients only —
///    chart normals are never sampled. The extent lever arm is the
///    faces' extent (`crate::wedge_reach`: how far the farther face
///    runs from the edge's middle, never the edge's own length). The
///    same per-edge
///    classifications feed the **prefer-intrinsic enforcement** (D2;
///    ratified 2026-07-19, M2 PR 4 fix pass): an edge classifying
///    definitely Transverse at every interior sample must carry an
///    `Intersection` description
///    ([`ValidationError::TransverseNotIntrinsic`]); definitely-smooth
///    edges keep conventional descriptions, `Seam` edges are exempt by
///    kind, and escalated edges report only their `SliverDihedral`. An
///    edge transverse at one station and smooth at its neighbour is
///    refused ([`ValidationError::MixedDihedral`]).
///    **The material arm** (D1's ratified wedge table, the #131
///    second-order ruling) signs that classification with the faces'
///    material sides on the same samples: outward normals aligned is
///    the legal π seam; opposed is the wedge-0/2π pair, legal iff the
///    tangency is jet-determinate — derived from the body exactly as
///    the seam is, never read from a declaration. A collapsed κ_rel
///    there is conformal contact along the locus, which the arm does
///    not admit ([`ValidationError::LaminaWedge`]: a true lamina, or an
///    inverted face sense on a shared surface — that error's own doc
///    separates them), and an in-band κ_rel is the ordinary
///    `SliverDihedral` escalation. Samples that DISAGREE along one
///    edge escalate too, rather than falling silent.
/// 5. **Planar-boundary containment** (same edge sweep; M2 PR 3 fix
///    pass): the edge's carrier is read over the edge's span on each
///    **adjacent planar** face's plane by the mint's incidence decider
///    ([`geom_brep::read_incidence`]) — the between-vertices
///    counterpart of check 3, so an honestly certified carrier that
///    bulges off its planar face's surface is reported
///    ([`ValidationError::PlanarBoundaryResidual`] /
///    [`ValidationError::PlanarBoundaryEscalated`]; plus face first,
///    then the minus face when distinct; one error per edge–face
///    pair). Curved-face containment is NOT
///    checked (the not-yet-checked list below; #638).
/// 6. **Loop-role and sense orientation** (faces, arena order): a
///    planar face's loop windings against its outward normal
///    ([`ValidationError::LoopRoleInverted`]) and a curved face's
///    stored `sense` bit against the material side its own boundary
///    traversal encodes ([`ValidationError::CurvedSenseInverted`]).
///    Beside them, **chart singularities as vertices**: every chart
///    singularity in a face's closure is a vertex of it, so a sphere's
///    pole or a cone's apex in a face's interior or inside one of its
///    edges refuses ([`ValidationError::ChartSingularityNotAVertex`]),
///    and one whose distance to the boundary is in band, or whose side
///    the face's door reads in band, refuses as undecided
///    ([`ValidationError::ChartSingularityUndecided`]). The boundary is
///    read by `geom_brep::chart_singularity::place_on_boundary`, the
///    reading STEP import makes such a point a vertex by, and the side by
///    the face's point-in-face door at the point (`crate::one_region`):
///    it never asks whether a loop has a meridian.
/// 7. **The orientation invariant, PER SOLID** (solids, arena order):
///    each solid's own faces leave infinity outside its material, read
///    by the reader of a shell's role — a ray aimed at one of its faces
///    from beyond it, and its volume's certified sign only where no face
///    offers an aim that reads ([`ValidationError::NegativeVolume`],
///    naming the solid; [`ValidationError::OrientationUndecided`] where
///    no reading decides). The volume is walked beside it all the same,
///    for the certificate ([`ValidationError::VolumeUncomputable`] where
///    the quadrature produces no enclosure at all or the sign is still
///    indefinite when the schedule runs out). **The subject is the solid
///    and not the body**: a body's total is a sum, and a sum hides a
///    sign — an inside-out part beside a larger ordinary solid totals
///    positive.
/// 8. **Stored pcurve caches** ([`ValidationError::Pcurve`]). The same
///    joints read **every wrap edge's tip on its face's chart
///    singularity** ([`wrap_tips`]): the tip's joint vertex decided off
///    the chart's singular set refuses
///    ([`ValidationError::WrapTipOffChartSingularity`]), one on a chart
///    with no singular point refuses as such
///    ([`ValidationError::WrapTipWithoutChartSingularity`]), and one in
///    band refuses as undecided ([`ValidationError::WrapTipUndecided`]). The
///    incidence is the one the joint's turn is decided by
///    (`geom_brep::chart_singularity::vertex_at_singular_point`, which
///    check 6's at-vertex placement reads too), and a joint check 8
///    itself refuses or leaves unread reports nothing more.
/// 9. **A face's loops trim one region** — a ring disjoint from
///    and nested in its outer loop ([`ValidationError::RingMeetsOuter`]
///    and its siblings), no two rings meeting
///    ([`ValidationError::RingMeetsRing`]) or nested
///    ([`ValidationError::RingInsideRing`]), and every corner a slice of
///    its face where a loop passes one point key twice
///    ([`ValidationError::PinchCornerCrossed`]).
/// 10. **One piece per solid** (solids with more than one shell,
///     behind a clean check 7): exactly one `Outer` shell
///     ([`ValidationError::SolidOuterShells`] for two or more), and the
///     solid's shells bound winding number 0 or 1 everywhere — an
///     `Outer` shell adds `+1` inside itself, a `Void` `-1` inside its
///     cavity — read at every witness of each shell that touches no
///     other shell, from the other shells' point-in-solid answers, so a
///     shell crossing another stands at a wrong winding somewhere
///     ([`ValidationError::ShellWinding`]). An ordinary cavity
///     passes; a `Void` outside the `Outer` and a `Void` inside a `Void`
///     refuse. Silent where the walk or a shell's sign cannot answer
///     (the list below).
/// 11. **No joinable vertex** (vertices, arena order; run whatever
///     checks 1–10 found): no vertex is one where exactly two edges of
///     one curve meet and nothing else does, which a finished body has
///     joined into one edge ([`ValidationError::JoinableVertexAtRest`]),
///     read by the join's own predicate; a vertex whose reading falls
///     in the sliver band, so that whether the two are one edge is
///     undecided at this ε, refuses too
///     ([`ValidationError::JoinUndecidedAtRest`], with the tighten-ε
///     recourse). Unlike checks 7 and 10 it gates nothing and is gated
///     by nothing past tiers 1–2: it reads the boundary's marks, not
///     the geometry the other checks interpret.
/// 12. **No mergeable face pair** (edges, arena order; run whatever
///     checks 1–11 found): no two planar faces either side of an edge
///     are one plane facing one way, which a finished body has merged
///     into one face ([`ValidationError::MergeableFacesAtRest`]), read
///     by the merge's own test — one surface record and one sense, or
///     two records the plane ladder decides one over a ball enclosing
///     both faces; a pair that test cannot read refuses too
///     ([`ValidationError::MergeUndecidedAtRest`], the merge's own
///     refusal). Curved pairs are not read: a curved wall's period cut
///     and a curved run the merge records as skipped stand at rest, and
///     a face on a spline record is no plane. Gated like check 11.
///
/// **Coarse gate** (the pass-11 philosophy): the geometric passes run
/// only when tiers 1–2 are clean — structural defects void geometric
/// interpretation and already carry their own reports. Requires
/// `T: Decide` (geometric validation classifies; the structural tiers
/// never do).
///
/// # What tier 3 does NOT yet check (deferred, named)
///
/// - **Global self-intersection / minimum clearance** — M3 partial
///   (via booleans). The whole-body embedding certificate belongs to
///   the at-rest gate (`DESIGN.md` `[topology.tiers]`), not to this
///   pass, and is not built yet:
///   `work/embed/the-at-rest-gate-certifies-embedding.md`.
/// - **The doubled cusp** (two material wedges on one tangent line —
///   the kissing union, a slit interior to material) is not one
///   4-face edge but F2's coincident-distinct-edges class: each edge
///   classifies separately under check 4's material arm, and pairing
///   the two is the coincidence census's business, not this pass's.
/// - **The wedge-conditioned CONSUMERS** (fillet/chamfer, offset and
///   shell, mesh sizing, boolean sector classification, export) each
///   owe their own typed refusal for a wedge-0/2π edge: this pass
///   decides legality at rest and says nothing about what an operation
///   may then do with a legal cusp.
/// - **Face-boundary containment** (a face's loops bounding one region
///   of its surface; #638), what is covered and what is not.
///   The **planar** case is now covered between vertices by check 5
///   (sample containment against adjacent planar faces), and its
///   orientation half by check 6 (loop-role winding against the
///   outward normal, on loops of every carrier — a planar loop with a
///   spiric edge, a rational spline edge or a non-rational one past
///   the exact rule's degrees is not examined at a scalar that does
///   not certify, where that edge's area has no enclosure;
///   `work/restfront/check-6-planar-arm-skips-ellipse-and-nurbs-loops.md`).
///   A planar face's NESTING half — a ring lying inside the outer
///   loop of its own face and outside each of its other rings — is
///   check 9's nesting arm, on every planar face, through the parity
///   walk that reads each edge of the loop on its own carrier
///   ([`crate::containment::point_in_loop`]).
///   The **curved analytic** kinds' orientation half is covered by
///   check 6's curved arm (M6-6: boundary material side vs the sense
///   bit), and their NESTING half — each surface cycle on the face's side
///   of every other, a torus's essential cycles one pair — by check 9's
///   arm off the plane ([`crate::one_region`]).
///
///   What remains deferred:
///   - containment against curved surfaces: check 5's between-vertices
///     residual off the plane;
///   - off the plane, the faces and cycles the region arm cannot read,
///     each its doors' own residue: a face on a spline chart (no door
///     reads one cycle of its trim); a face with an edge of a kind its
///     door does not admit (a cylinder's or a cone's other than a line,
///     a circle or an ellipse; a sphere's other than a circle, or one
///     with no certified curve; a torus's other than a circle or a
///     spiric); a torus face one of whose cycles has no stored joint
///     element to read its winding from; and a cycle no vertex of which
///     its door places (no path settled, an arc the door reads as wound
///     past a turn, or an edge whose carrier's reading cannot cross it;
///     a face check 6 refused for its orientation is reported there and not
///     read again)
///     (`work/restfront/the-region-arm-is-silent-on-spline-faces-and-off-admits-edges.md`);
///   - on a plane, the loops that walk cannot read at a point — a NURBS
///     edge on the loop read against, a `Spiric` edge every ray from the
///     point was abandoned on, or a ring that is one whole-turn circle,
///     the nesting arm's own residue, enumerated at check 9's banner;
///   - check 9's CONTACT half off a plane and on an `Ellipse`, `Spiric`
///     or NURBS edge, where a ring crossing its outer loop at a point no
///     vertex carries is not seen;
///   - the curved arm's documented residuals: the rimless sphere band;
///     NURBS faces; a torus face no closed form parses; a cylinder or
///     sphere face whose trims no closed form parses where the
///     rotational lane refuses or escalates its side too (elsewhere the
///     lane reads it: `step-export`'s `m6_6_sense_gate` rows on the
///     tilted-section cylinder and the tilted-split washer).
/// - **A chart singularity the reading cannot place** (check 6's
///   chart-singularity arm, exempt where
///   `geom_brep::chart_singularity::place_on_boundary` answers neither a
///   place nor an undecided reading, or the face's door no side): an edge
///   on a sampled carrier (not a line or a circle) whose refinement
///   against its speed bound settles neither on nor off within its
///   budget, or one with no speed bound that holds at every scalar (a
///   rational spline among them)
///   (`work/restfront/a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt.md`),
///   and a face its door does not read or reads with no path settled (the
///   region arm's residue above).
/// - **Shell winding where the witness cannot be read** (check 10's
///   silences, the false-refusal direction it must never fail in): a
///   shell whose own signed volume does not decide a role (in-band,
///   or a quadrature schedule that runs out first), and a point-in-solid
///   walk that refuses — `KindUnsupported` on a spline or `Approx` face,
///   a partial sphere, cone or torus face outside the walk's chart
///   classes, an escalation, an exhausted ray schedule, an uncertified
///   at-infinity volume. A shell no witness of which is off every other
///   shell is silent too: the witness ladder ([`crate::stands`]) reads
///   its vertices, edge midpoints and planar face interiors, and skips
///   one that touches. And check 10 decides on one witness per shell,
///   which settles the shell only under the no-crossing premise —
///   **shells that cross** are global self-intersection's, the first
///   item of this list.
///   (`work/restfront/check-10-is-silent-where-point-in-solid-refuses`.)
///
///   A shell whose role is undecided is not counted toward check 10's
///   one-`Outer` rule either, so a solid with one decided `Outer` and
///   one undecided shell passes it.
/// - **The frame conventions no datum levers**: a line's unit `dir` and
///   a plane's unit `normal` and `u_ref` (each spans the same locus at
///   any length, so a non-unit one mis-scales a metric rather than
///   moving a locus), and a plane's `u_ref ⊥ normal` and a cone's
///   frame, whose locus movement grows with the face's extent rather
///   than with any stored datum. Check 1 refuses a zero one; the
///   axisymmetric kinds' frames are a [`geom::Frame`], rigid by its
///   type. These are not certified: `work/restfront/unlevered-frame-conventions-are-uncertified-at-rest.md`.
///   An ellipse's semi-axes carry no order to certify: its `u_ref` is
///   either principal direction.
///
/// **A coincidence is the at-rest gate's.** Two edges leaving a vertex
/// along one carrier, a line or one curve, are a coincidence, not a tie
/// (`[topology.tiers]` item 3): tier 3 hands them to the gate
/// ([`crate::finish()`]), which refuses a pair no record backs and reads
/// the sides of one a record backs. This door runs tier 3 alone and
/// refuses no coincidence.
///
/// # Errors
///
/// A non-empty vector of every failure found: tiers 1–2 verbatim if
/// any, else the tier-3 failures in the documented order — checks
/// 1–10 by number, and checks 11 and 12's verdicts last, after whatever
/// else was found (behind a certified check 7 and 10 when checks 11 and
/// 12 are all that refused, after the structural failures otherwise).
///
/// # The two halves, and why the entry carries both bounds
///
/// Tier 3 is a battery of twelve checks, ten of which any deciding
/// scalar can answer and two of which — check 7, the +V invariant, and
/// check 10, shell winding, which reads each shell's role off the same
/// kind of sign — are, through the certified quadrature, acts of
/// CERTIFICATION. So this
/// entry is two private functions composed:
///
/// - a structural phase running checks 1–6, 8, 9, 11 and 12, at every
///   [`crate::AtRestPolicy`] scalar;
/// - `validate_geometric_certified`, check 7 and then check 10 through
///   [`crate::QuadLane::certified`], bounded on the quantity they
///   actually need.
///
/// The entry is structural then certified, so its bound is the UNION,
/// and the sequencing is a fact about which failures stop the volume
/// claim: a body that fails any structural check but checks 11 and 12
/// never reaches it — checks 8 and 9 included, where the one-call
/// battery the other doors run gates check 7 on checks 1–6 only. A body
/// refused by checks 11 and 12 alone still has check 7 (and check 10
/// behind it) made: a joinable vertex or a mergeable face pair is a mark
/// on the boundary, not a fault in the geometry the volume is read off,
/// so this door reports what the one-pass doors report.
///
/// **A scalar that may not certify cannot write this call**, which is
/// the point rather than a side effect: it is not refused here, there
/// is no arm and no diagnostic. What such a scalar takes instead is
/// [`validate_geometric_structural`], the same battery holding no
/// quadrature lane: its check 7 is measured through the closed form, so a
/// dual asking it about a planar body gets a real orientation sign,
/// and a face that needed the quadrature is refused typed rather than
/// passed. It is also where every certificate a dual build compares
/// bitwise against its `f64` twin is produced. The twin is open to a
/// dual:
///
/// ```
/// use geom_core::{Dual64, Tol};
/// use topo::{Body, validate_geometric_structural};
/// fn structural(b: &Body<Dual64>, tol: Tol) {
///     let _ = validate_geometric_structural(b, tol);
/// }
/// ```
///
/// — and this entry is not, because the certified half's bound is on
/// it. The call cannot be FORMED; nothing runs and nothing refuses:
///
/// ```compile_fail,E0277
/// use geom_core::{Dual64, Tol};
/// use topo::{Body, validate_geometric};
/// fn composed(b: &Body<Dual64>, tol: Tol) {
///     let _ = validate_geometric(b, tol);
/// }
/// ```
///
/// The failing row is the guarantee and not a typo, and the row above
/// it is what says so: the two differ in exactly one identifier, and
/// every path either names resolves. So the only thing the second can
/// be failing on is the bound — `E0277`, *required by a bound in
/// `validate_geometric`*, `CertifiedEnclosure` not implemented for
/// `Dual<f64>`.
///
/// **Tier 3 is local.** Every check of the battery reads one face, edge,
/// vertex, loop or solid (checks 1-6, 8, 9, 11 and 12 an entity or a pair
/// of faces across one edge; 7 and 10 a solid), and the session box one
/// decision on the largest reach. A `⊔` of finished arrivals rests on that
/// ([`crate::Assembled::carries_its_arrivals`]): its graft is disjoint, so
/// its gate carries each arrival's verdict and asks none of them again. A
/// check added here that reads two solids, or two faces of different
/// solids, is one that gate does not ask; it is the tier-3′ census's, or
/// the gate has to ask it. Only prose holds this: the row
/// `topo`'s `at_f64_a_carried_gather_is_what_a_finish_derives` goes red
/// when such a check REFUSES one of its grafts (copies in one place,
/// overlapping, touching, apart, turned), and not when it passes there
/// or only records a fact, which every carrying gate would skip unseen
/// (`work/embedgate/tier-3s-locality-the-carried-gate-rests-on-is-held-by-prose-and-a-row-that-sees-only-a-refusing-cross-solid-check.md`).
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub fn validate_geometric<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    body: &Body<T>,
    tol: Tol,
) -> Result<(), Vec<ValidationError>> {
    validate_geometric_certificate(body, tol).map(|_| ())
}

/// **[`validate_geometric`], handing back the enclosure its check 7
/// derived** — the same pass, the same verdicts, one certified
/// quadrature.
///
/// A body that is gated at rest and then measured used to pay two
/// certified quadratures for one number: check 7 computes a full
/// [`crate::MassProperties`] to decide the +V invariant and drops it,
/// so a caller that also wants the enclosure runs the identical
/// computation again. This door returns what the gate computed.
///
/// **A SIGN, and the number on request.** What comes back is a
/// [`crate::SignCertificate`]: the enclosure check 7
/// decided on, refined exactly as far as THIS check's certification
/// needed and no further. There is no volume to read off it, by
/// construction — a quadrature stopped at the round its caller was
/// finished has not computed one — and
/// [`crate::SignCertificate::measure`] is where a caller who
/// wants the number asks for it under its own predicate, paying only the
/// rounds that were not already run.
///
/// **THE value, not a second one.** That continuation is bit-identical
/// in all four fields to [`crate::mass_properties`] on the same body
/// at the same `tol`, and that is a fact about identity rather than
/// about agreement: this door's certified quadrature and the
/// measurement door's lane quadrature are the same computation for
/// every scalar that can reach here (the measurement door's lane IS
/// `quad_lane::cut_face_rounds`), against the same
/// `Band::linear(tol)`, over the same face-arena order, over the same
/// rounds — a face left open at round `k` resumes at `k + 1`, and the
/// lanes' rounds are independent recomputations, so a window changes
/// no arithmetic.
///
/// **What is evidence for that, and at which scalar.** At `f64` the
/// identity is measured on real rational-walled bodies —
/// `sweep`'s `tcost_k3_certificate` compares all four fields as raw
/// bits, and `sign_walk_plus_v` does it over a roster whose
/// schedules run past round 0, where the gate and the continuation
/// genuinely split the rounds between them. At the other certifying
/// scalars it rests on one fact about one value: the measurement door
/// hands its walk [`crate::QuadLane::certified`], whose one field is
/// `quad_lane::cut_face_rounds` — pinned by pointer identity in `props.rs`'s
/// `wiring_rows` — and a scalar with no certification rights cannot
/// construct that value, so it cannot form this call at all. That pin
/// covers the WIRING; it does not re-prove what the quadrature
/// computes, which is the `f64` row's job.
///
/// **A refusing arm returns no certificate**: a refusal carries no
/// blessed enclosure, so the `Err` is the verdict vector exactly as
/// [`validate_geometric`]'s is — same rejections, same typed verdicts,
/// same order.
///
/// **A coincidence is the at-rest gate's.** Two edges leaving a vertex
/// along one carrier, a line or one curve, are a coincidence, not a tie
/// (`[topology.tiers]` item 3): tier 3 hands them to the gate
/// ([`crate::finish()`]), which refuses a pair no record backs and reads
/// the sides of one a record backs. This door runs tier 3 alone and
/// refuses no coincidence.
///
/// # Errors
///
/// As [`validate_geometric`].
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub fn validate_geometric_certificate<
    T: geom_core::CertifiedBounds + crate::props::CertifiedPolicy,
>(
    body: &Body<T>,
    tol: Tol,
) -> Result<crate::props::SignCertificate<'_, T>, Vec<ValidationError>> {
    // The `?` between the two halves is the composition
    // `validate_geometric_certified`'s privacy exists to enforce: no
    // caller takes the certified half without the structural one, so no
    // body is blessed by a volume claim while its geometry went
    // unchecked. The structural phase runs without check 7, so it makes
    // no certificate of its own to return.
    //
    // Checks 11 and 12 alone do not stop the certified half: a joinable
    // vertex or a mergeable face pair is a mark on the boundary, not a
    // fault in the geometry the volume is read off, so a body refused for
    // it alone still has check 7 made
    // and reported first, as the structural doors' one pass reports it
    // (`cleave_mint_doors::split_edge_splits_an_m7_8_edge_into_two_of_the_class_at_f64`
    // pins both: check 7's verdict, then check 11's).
    kept_via(
        structural_via(body, tol, StructuralPhase::BeforeCertifiedCheck7),
        || validate_geometric_certified(body, tol),
    )
    .map(|(certificate, _, handed)| {
        handed.left_to_the_gate();
        certificate
    })
}

/// **The composed door's two halves, joined**: the structural half's
/// facts beside what the certified half hands back, the certified half
/// made only behind a structural half that is clean or refused by checks
/// 11 and 12 alone (whose findings then follow the certified half's).
fn kept_via<C, T: geom_core::Real>(
    structural: Result<
        (
            Option<C>,
            crate::Tier3Facts<T>,
            crate::rest_facts::Coincidences,
        ),
        Vec<ValidationError>,
    >,
    certified: impl FnOnce() -> Result<C, Vec<ValidationError>>,
) -> Result<(C, crate::Tier3Facts<T>, crate::rest_facts::Coincidences), Vec<ValidationError>> {
    match structural {
        Ok((_, facts, handed)) => certified().map(|kept| (kept, facts, handed)),
        Err(joinable) if joinable.iter().all(ValidationError::is_maximal_form) => {
            let mut errors = certified().err().unwrap_or_default();
            errors.extend(joinable);
            Err(errors)
        }
        Err(errors) => Err(errors),
    }
}

/// **Tier 3's facts on a body that is not finished**: tier 2, the
/// session box and tier 3's local battery, check 7 not made, over
/// `body`, and what the battery decided per entity. A caller that holds
/// construction state and must ask the embedding question of it (the
/// shell's cavity, before it is inserted) gets the question's input
/// here; a finished body carries its own ([`AtRestBody::geometric`]).
///
/// Check 7 is not made: the facts are the local checks', and a cavity is
/// a void, whose volume no door of a solid's sign reads.
///
/// **A coincidence is the at-rest gate's.** Two edges leaving a vertex
/// along one carrier, a line or one curve, are a coincidence, not a tie
/// (`[topology.tiers]` item 3): tier 3 hands them to the gate
/// ([`crate::finish()`]), which refuses a pair no record backs and reads
/// the sides of one a record backs. This door runs tier 3 alone and
/// refuses no coincidence.
///
/// # Errors
///
/// The battery's findings, as [`validate_geometric_structural`] reports
/// them less check 7's.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: geometric, handing back the
// per-entity facts it decided (PR 6893, 2026-11-23)
pub fn geometric<T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy>(
    body: &Body<T>,
    tol: Tol,
) -> Result<crate::Geometric<'_, T>, Vec<ValidationError>> {
    structural_via(body, tol, StructuralPhase::BeforeCertifiedCheck7).map(|(_, facts, handed)| {
        handed.left_to_the_gate();
        crate::Geometric::new(body, std::sync::Arc::new(facts))
    })
}

/// **Tier 3's facts on construction state the merge alone separates
/// from a body at rest**, at the scalars a row builds such a body at
/// (`f64`, `Interval` and `Sym<Interval>`; one impl per scalar, so no bound names a
/// bracket): [`geometric`]'s, where the battery's one finding is check
/// 12 at exactly the edges the merge kills
/// ([`crate::test_support::glued_edges`]), a `MergeableFacesAtRest` at
/// each. Check 12 runs last and reads no entity's fact, so the facts the
/// battery kept are whole. For a row that asks the embedding question
/// of a body split by hand (a seam cut across one surface), which no
/// door builds and tier 3 refuses at rest. It runs tier 3 alone and
/// refuses no coincidence, which is the at-rest gate's
/// ([`validate_geometric`]).
#[cfg(any(test, feature = "test-support"))]
pub trait ConstructionFacts: geom_core::Real {
    /// The facts, as above.
    ///
    /// # Errors
    ///
    /// The battery's findings, where any is not check 12 at an edge the
    /// merge kills, or the merge kills an edge no finding names.
    fn geometric_but_mergeable(
        body: &Body<Self>,
        tol: Tol,
    ) -> Result<crate::Geometric<'_, Self>, Vec<ValidationError>>;
}

/// [`ConstructionFacts`] at each scalar it names.
#[cfg(any(test, feature = "test-support"))]
macro_rules! construction_facts {
    ($($t:ty),*) => {$(
        impl ConstructionFacts for $t {
            fn geometric_but_mergeable(
                body: &Body<$t>,
                tol: Tol,
            ) -> Result<crate::Geometric<'_, $t>, Vec<ValidationError>> {
                validate_closed(body)?;
                let band =
                    Band::linear(tol).map_err(|error| vec![ValidationError::Band { error }])?;
                crate::session_box::in_session_box(body, band)?;
                let mut marks = slotmap::SecondaryMap::new();
                let mut facts = crate::Tier3Facts::default();
                let mut handed = crate::rest_facts::Coincidences::default();
                let (errors, _) = tier3_local_checks_marked(
                    body,
                    &mut marks,
                    &mut facts,
                    &mut handed,
                    tol,
                    PlusVCheck::NotMade,
                    <$t as crate::props::AtRestPolicy>::offset_fit_lane(),
                );
                let mut at: Vec<crate::EdgeKey> = errors
                    .iter()
                    .filter_map(|e| match e {
                        ValidationError::MergeableFacesAtRest { edge, .. } => Some(*edge),
                        _ => None,
                    })
                    .collect();
                let mut want = crate::test_support::glued_edges(body, tol);
                at.sort();
                want.sort();
                handed.left_to_the_gate();
                if at.len() == errors.len() && at == want {
                    Ok(crate::Geometric::new(body, std::sync::Arc::new(facts)))
                } else {
                    Err(errors)
                }
            }
        }
    )*};
}

#[cfg(any(test, feature = "test-support"))]
construction_facts!(
    f64,
    geom_core::Interval,
    geom_core::Sym<geom_core::Interval>
);

/// **[`validate_geometric`] holding no certified lane** — the whole
/// twelve-check battery at every [`crate::AtRestPolicy`] scalar with a
/// bracket, a [`Dual`](geom_core::Dual) included (the bound is the
/// policy trait rather than bare `Decide` because check 1 reads the
/// offset-fit seam off it and check 2's carrier lane rides as its
/// supertrait, and `Bounds` because check 1 reads a stored datum's
/// bracket end).
///
/// Two things this door does not do, each a statement about the DOOR
/// and never about the scalar it is called at. (What IS the scalar's,
/// at this door as at every door: check 2 below, and check 8's
/// re-certification of a stored pcurve row, a certify half the scalar
/// runs where it certifies and a dual does not run,
/// [`geom_core::Real::certified`]. On a body whose stored row the base
/// evaluation refuses, this door therefore answers `Err` at the base
/// and may answer `Ok` at a dual: a dual holds no certificate, and the
/// finding is the base evaluation's, DL5.3.) **Check 7 runs through the closed
/// form alone** (`plus_v_by_sign` measuring with no lane, the one place
/// every door makes it), and **certifies its sign as every door does**:
/// through the scalar's own interval re-derivation
/// ([`crate::props::Round::certify`]), so on a body the closed form
/// computes it reads [`validate_geometric`]'s verdict; at a dual, whose
/// lane holds no values, the walk's sums against their stated rounding
/// bound. A face that needed the quadrature is refused typed
/// ([`ValidationError::VolumeUncomputable`]) rather than passed
/// unbounded. **Check 2 is the scalar's**, as at every door: each edge
/// certified again through [`geom_brep::EdgeCurve::reattach`], every
/// check at a certifying scalar (its locus read by its support) and
/// nothing at a dual.
/// Check 10 (shell winding) reads each shell's role through the same
/// reader, and refuses a several-shell solid one of whose shells needed the
/// quadrature or reads no role ([`ValidationError::ShellRoleUndecided`]).
///
/// Its check 7 is gated the way the one-call battery gates it — on
/// checks 1–6 — where the composed door gates on the whole structural
/// phase.
///
/// # Errors
///
/// As [`validate_geometric`], plus the closed form's typed refusal at
/// check 7.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: the structural door, same bound,
// same battery (PR 6893, 2026-11-23)
pub fn validate_geometric_structural<
    T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy,
>(
    body: &Body<T>,
    tol: Tol,
) -> Result<(), Vec<ValidationError>> {
    validate_geometric_certificate_structural(body, tol).map(|_| ())
}

/// [`validate_geometric_certificate`] holding no certified lane —
/// [`validate_geometric_structural`]'s certificate form, the
/// [`crate::SignCertificate`] its closed-form check 7 decided on. It
/// holds no lane, so its continuation is the closed form's own
/// measurement — [`crate::mass_properties_structural`] on the same body,
/// pads `0` (`topo/tests/geometric_cube.rs`'s
/// `the_structural_certificate_continues_to_the_closed_form` pins it).
///
/// # Errors
///
/// As [`validate_geometric_structural`].
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub fn validate_geometric_certificate_structural<
    T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy,
>(
    body: &Body<T>,
    tol: Tol,
) -> Result<crate::props::SignCertificate<'_, T>, Vec<ValidationError>> {
    structural_via(body, tol, StructuralPhase::NoLane).map(|(certificate, _, handed)| {
        handed.left_to_the_gate();
        certificate_of_a_clean_verdict(certificate)
    })
}

/// **Which of the two callers is running the structural battery**: it
/// decides whether the battery makes check 7.
#[derive(Clone, Copy)]
enum StructuralPhase {
    /// The `_structural` doors: no quadrature lane — check 7 MADE,
    /// measured through the closed form.
    NoLane,
    /// The composed [`validate_geometric`]'s first phase: check 7 NOT
    /// made, because the composed door makes it next through the
    /// certified quadrature.
    BeforeCertifiedCheck7,
}

/// The tier-3 battery for one [`StructuralPhase`] — the shared body of
/// the `_structural` doors and of the composed entry's structural phase.
///
/// Private, and for the same reason
/// [`validate_geometric_certified`] is: the public doors differ in
/// exactly what they are entitled to claim, and letting a caller pick
/// the phase would let it claim more than its bound allows.
///
/// `Ok` carries check 7's certificate — `Some` exactly when the phase
/// made it ([`certificate_of_a_clean_verdict`]'s invariant).
/// The structural phase's clean verdict: check 7's certificate where
/// the phase made it, and the per-entity facts the battery decided.
type Structural<'b, T> = (
    Option<crate::props::SignCertificate<'b, T>>,
    crate::Tier3Facts<T>,
    crate::rest_facts::Coincidences,
);

// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
fn structural_via<'b, T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy>(
    body: &'b Body<T>,
    tol: Tol,
    phase: StructuralPhase,
) -> Result<Structural<'b, T>, Vec<ValidationError>> {
    let plus_v = match phase {
        StructuralPhase::NoLane => PlusVCheck::Through(None),
        StructuralPhase::BeforeCertifiedCheck7 => PlusVCheck::NotMade,
    };
    // Coarse gate: structural tiers first, verbatim.
    validate_closed(body)?;
    let band = Band::linear(tol).map_err(|error| vec![ValidationError::Band { error }])?;
    crate::session_box::in_session_box(body, band)?;
    let mut marks = slotmap::SecondaryMap::new();
    let mut facts = crate::Tier3Facts::default();
    let mut handed = crate::rest_facts::Coincidences::default();
    let (errors, certificate) = tier3_local_checks_marked(
        body,
        &mut marks,
        &mut facts,
        &mut handed,
        tol,
        plus_v,
        <T as crate::props::AtRestPolicy>::offset_fit_lane(),
    );
    if errors.is_empty() {
        Ok((certificate, facts, handed))
    } else {
        Err(errors)
    }
}

/// **How a door reads a solid's volume bracket, outward** — check 7's
/// `VolumeSignUnresolved` carries it. A door whose scalar it reads as
/// `geom_core::Bounds` passes the reader (`outward_volume!`); the
/// unverdicted operand gate, which spells no bracket bound, passes one
/// answering `None`.
type Bracket<'f, 'b, T> = &'f dyn Fn(&crate::props::SignCertificate<'b, T>) -> Option<(f64, f64)>;

/// The outward volume bracket of a certificate, at a door holding
/// `geom_core::Bounds` (the [`Bracket`] reader): the one bracket a
/// refusal reports, [`crate::props::SignCertificate::outward_volume`].
macro_rules! outward_volume {
    () => {
        &|certificate| Some(certificate.outward_volume())
    };
}

/// **Tier 3's certifying checks** — the +V global orientation invariant
/// (check 7) and, behind it, shell winding (check 10), at a scalar with
/// certification rights.
///
/// Private, and that is the guarantee: no caller can take the
/// certified half without the structural one, so no body is ever
/// blessed by a volume claim while its geometry went unchecked. The
/// composed entry is the only way in, and its `?` is what puts the two
/// in the right order.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
fn validate_geometric_certified<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    body: &Body<T>,
    tol: Tol,
) -> Result<crate::props::SignCertificate<'_, T>, Vec<ValidationError>> {
    let band = match Band::linear(tol) {
        Ok(band) => band,
        Err(error) => return Err(vec![ValidationError::Band { error }]),
    };
    let quad = Some(CertifiedLanes::<T>::held().quad);
    let kept = plus_v_by_sign(body, band, tol, quad, outward_volume!())?;
    // Check 10, behind a clean check 7 (`shell_winding_errors`).
    let errors = shell_winding_errors(body, band, tol, quad);
    if errors.is_empty() {
        Ok(kept)
    } else {
        Err(errors)
    }
}

/// **Check 7, the whole of it** — per solid, the orientation invariant
/// read by the reader of a shell's role ([`plus_v_errors`]), beside one
/// volume walk through the lane the door holds, at SIGN level: each
/// stopped at the round where that solid's enclosure's sign stops being
/// in doubt, and the body certificate those walks assemble to.
///
/// Each round's role is certified ([`crate::props::Round::certify`]):
/// the walk's sums propose it, and the round's interval re-derivation
/// decides it. The walk's verdict reads the solid's orientation only
/// where no face of it offers an aimed ray that reads.
///
/// Every door makes check 7 here — [`validate_geometric`]
/// with [`crate::QuadLane::certified`], the battery with
/// whatever lane its door holds (none, at a `_structural` door) — so no body is admitted by one tier-3
/// door and refused by another on check 7 at the same LANE. Doors that
/// hold DIFFERENT lanes can still disagree, and that is the lanes
/// differing rather than the check: at `f64`, [`validate_geometric`]
/// (the certified quadrature) admits a rational-walled body that
/// [`validate_pseudomanifold_structural`] (no lane — the closed form)
/// refuses `VolumeUncomputable`, because the closed form refuses typed
/// on every face that needed the quadrature, exactly as the reporting
/// read over the same lane does.
///
/// Every solid's round 0, then ONE walk over the solids
/// ([`crate::props::role_walk_set`]), each solid refined only while its
/// own sign straddles, and the certificates held and then handed on: the
/// caller receives the body certificate they assemble to, continuable
/// from there by a caller who wants the number
/// ([`crate::SignCertificate::measure`]). So a body of several
/// solids reads each face once per round its solid's sign needs, never a
/// further arena-wide walk. The walk's recordings interleave the solids
/// round by round (each round takes every solid still open, in arena
/// order), so a multi-solid body's decision stream is ordered by round,
/// not by solid.
///
/// **Check 7 is clean or it is not, and the type says which**: `Ok` is
/// the body certificate — every solid derived and passed, so the parts
/// partition the face arena, which [`crate::SignCertificate::assembled`]
/// asserts — and `Err` is check 7's verdicts, never empty (it is built
/// only when one was pushed). There is no state where the check came
/// back clean without a certificate to hand on.
fn plus_v_by_sign<'b, T: crate::props::AtRestPolicy>(
    body: &'b Body<T>,
    band: Band,
    tol: Tol,
    quad: Option<T::QuadLane>,
    bracket: Bracket<'_, 'b, T>,
) -> Result<crate::props::SignCertificate<'b, T>, Vec<ValidationError>> {
    let subjects = check7_subjects(body);
    // Every solid's round 0, then one walk over the solids measured.
    let mut unmeasured = Vec::new();
    let mut parts = Vec::new();
    for (_, faces) in &subjects {
        match crate::props::SignCertificate::at_round_zero(
            body,
            faces,
            band,
            tol,
            quad,
            crate::props::FaceWalk::Mapped,
            crate::props::Budget::KERNEL,
        ) {
            Ok(certificate) => {
                unmeasured.push(None);
                parts.push(certificate);
            }
            Err(source) => unmeasured.push(Some(source)),
        }
    }
    let roles = {
        let mut members: Vec<&mut crate::props::SignCertificate<'b, T>> =
            parts.iter_mut().collect();
        crate::props::role_walk_set(&mut members, PLUS_V_SIGN)
    };
    // Each solid's bracket where its walk stopped, read outward where the
    // door reads a bracket end: an unresolved sign carries it. Read only
    // for a sign left unresolved — it is an interval re-derivation of
    // the solid's faces, which a decided sign never reports.
    let mut roles = roles.into_iter().zip(parts.iter());
    let mut errors = Vec::new();
    for ((solid, faces), unmeasured) in subjects.into_iter().zip(unmeasured) {
        let verdict = match unmeasured {
            Some(source) => {
                errors.push(ValidationError::VolumeUncomputable { solid, source });
                None
            }
            None => roles
                .next()
                .map(|(role, part)| plus_v_verdict(role, || bracket(part))),
        };
        errors.extend(plus_v_errors(body, solid, faces, verdict.as_ref(), band));
    }
    if errors.is_empty() {
        Ok(crate::props::SignCertificate::assembled(
            body, band, tol, quad, parts,
        ))
    } else {
        Err(errors)
    }
}

/// **Check 6's finding from a seam region's cover census**, named by the
/// member `face` the region was read from: an over-cover
/// ([`ValidationError::SeamRegionOvercovered`]), or a census read in the
/// band ([`ValidationError::SeamRegionCoverUnresolved`]), which nothing
/// else reads. Covered once, nothing; members whose bits disagree,
/// nothing, as that is check 4's lamina; a refused derivation, nothing,
/// as check 6's every refused derivation is exempt (the posture at the
/// check). The census parses no loop of its own (its loops are the pole
/// read's, `crate::props::ReadRegion`'s), so its one refusal is an
/// untiled count, an internal error no seam region of a body reaches.
fn census_finding(
    face: FaceKey,
    cover: Result<geom_brep::props::SeamCover, geom_brep::props::PropsError>,
) -> Option<ValidationError> {
    use geom_brep::props::SeamCover;
    match cover {
        Ok(SeamCover::Over { times }) => {
            Some(ValidationError::SeamRegionOvercovered { face, times })
        }
        Ok(SeamCover::Unresolved) => Some(ValidationError::SeamRegionCoverUnresolved { face }),
        Ok(SeamCover::Once | SeamCover::MixedSense) | Err(_) => None,
    }
}

/// The certificate a CLEAN tier-3 verdict implies.
///
/// INVARIANT: check 7 either hands back a certificate or puts its
/// verdicts in the vector ([`plus_v_by_sign`]'s `Result`), and every door
/// that reaches here gates this call on its own empty verdict vector,
/// so an empty verdict and an absent certificate cannot co-occur. The
/// other state is a bug in the composition above, not a reachable input
/// — D9's bug-state half, announced rather than papered over with a
/// fabricated value.
fn certificate_of_a_clean_verdict<C>(certificate: Option<C>) -> C {
    match certificate {
        Some(certificate) => certificate,
        None => unreachable!(
            "a clean tier-3 verdict with no certificate: check 7 is gated on a clean \
             battery and reports its own refusal as VolumeUncomputable"
        ),
    }
}

/// **Check 7's subject**: one entry per solid of
/// `body`, carrying that solid's faces in FACE-ARENA order
/// ([`Body::faces_of_solid`]).
///
/// The subject is the solid because the invariant is about a solid. A
/// body's total is a sum over its solids, and a sum hides a sign.
///
/// **A body holding ONE solid hands back the face arena itself**, in
/// arena order and entire — so the per-solid read IS the whole-body
/// read, term for term, round for round and bit for bit, and the
/// overwhelmingly common body pays nothing for the check's subject
/// having moved. That is an EQUIVALENCE and not a special case, and
/// tier 1 is what makes it one, by four checks run before this one:
/// [`ValidationError::DanglingTopology`] refuses a `Shell::solid` or a
/// `Face::shell` that does not resolve,
/// [`ValidationError::OrphanEntity`] refuses a shell no solid lists
/// and a face no shell lists, [`ValidationError::MultiplyOwned`]
/// refuses either listed twice, and
/// [`ValidationError::BackPointerMismatch`] refuses a stored
/// back-pointer that disagrees with the owner. Together: the solids
/// partition the shells and the shells partition the faces, so
/// `faces_of_solid`'s back-pointer selection and a `Solid::shells`
/// walk name the same set, and over one solid that set is the arena.
///
/// **What is strictly NEEDED for the one-solid case is narrower than
/// that.** [`ValidationError::DanglingTopology`] on `Shell::solid` and
/// on `Face::shell` alone already forces every face of the arena to
/// resolve to the one solid there is, which is the whole of what makes
/// `faces_of_solid` hand the arena back entire. The other three are
/// what the caller actually buys, and they are what carries the
/// statement from a covering to a PARTITION, which is what a body of
/// several solids needs and what [`crate::SignCertificate::assembled`]
/// asserts.
///
/// **The gate that supplies the premise is tier 2, not the battery's
/// own `if`.** Every door that reaches check 7 opens with
/// `validate_closed(body)?`, which runs tier 1 first:
/// `structural_via` — the half [`validate_geometric`] composes in
/// front of `validate_geometric_certified` — `contact_marks_via`, and
/// `pseudomanifold_certificate_via`.
/// The battery's `if errors.is_empty()` gates check 7 on the battery's
/// OWN checks 1–6, which is a different premise and not this one.
fn check7_subjects<T: Real>(body: &Body<T>) -> Vec<(SolidKey, Vec<FaceKey>)> {
    body.solids
        .iter()
        .map(|(solid_key, _)| {
            let Some(faces) = body.faces_of_solid(solid_key) else {
                unreachable!("a key read out of the solid arena does not resolve in it")
            };
            (solid_key, faces)
        })
        .collect()
}

/// **Tier 3, check 10: a solid is one piece of material** — exactly one
/// `Outer` shell, and every `Void` in that piece's material, so the
/// solid's shells bound winding number 0 or 1 everywhere
/// (`docs/DESIGN.md`, "A solid is one piece of material").
///
/// Two decided `Outer` shells under one solid refuse
/// ([`ValidationError::SolidOuterShells`]): side by side, nested, or
/// touching, they are two pieces and so two solids. Behind that count,
/// the solid's material is read by winding number: an `Outer` shell
/// adds `+1` inside itself and a `Void` adds `-1` inside the cavity it
/// bounds, and a shell standing where the others already wind the wrong
/// number refuses ([`ValidationError::ShellWinding`]) — a `Void` outside
/// the `Outer` (`-1` in its cavity), or a `Void` inside another `Void`
/// (`-1`). Check 7's per-solid total is positive on both.
///
/// **Every witness of each shell** ([`crate::stands::witness_insides_everywhere`],
/// the witness ladder read at every witness): the winding the OTHER
/// shells put on shell `s` is `Σ ±[s inside t]` over them, which must be
/// `0` if `s` is `Outer` and `1` if `s` is a `Void`. No check before this
/// one establishes that shells do not cross (the embedding certificate
/// is not built), so no one witness is taken for the shell: where two
/// read different insides, the shell crosses another, and one of them
/// stands at a wrong winding (behind one `Outer`, only one set of
/// insides winds what a role requires), which is the finding.
///
/// **A shell whose role does not read refuses the solid**
/// ([`ValidationError::ShellRoleUndecided`], naming the shell's
/// refusal): the role enters every winding verdict in its solid, so
/// none of them is made. **Silent where a witness cannot answer** —
/// check 9's posture: a shell no witness of which the ladder reads off
/// every other shell (each lies on one, or reads in band), or whose
/// walk refuses, leaves that shell's winding verdict unmade. That
/// silence is the residue [`validate_geometric`]'s not-yet-checked list
/// names.
///
/// **A shell's role is the side at infinity of its faces**
/// ([`crate::props::shell_role`]: aimed rays first, its volume's sign
/// through the lane the door made check 7 through, `quad`, only where no
/// face offers an aim that reads). Every door that makes check 10 calls
/// this behind a clean check 7: a winding read off a solid whose
/// orientation is refused would be cascade noise.
///
/// **What it costs.** A solid with one shell is skipped before anything
/// is read, so the common body pays nothing. A solid with `n > 1`
/// shells pays `n` role reads and, behind a clean count, at least
/// `n (n - 1)` point probes, with no bounding-box prefilter
/// (`work/restfront/check-10-is-quadratic-in-shells-per-solid`).
fn shell_winding_errors<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    band: Band,
    tol: Tol,
    quad: Option<T::QuadLane>,
) -> Vec<ValidationError> {
    use crate::props::ShellRole;
    use crate::stands::{EveryInside, ShellRead, witness_insides_everywhere};

    let mut errors = Vec::new();
    for (solid, record) in body.solids.iter() {
        if record.shells.len() < 2 {
            continue;
        }
        let mut reads = Vec::with_capacity(record.shells.len());
        for &shell in &record.shells {
            match ShellRead::of(body, shell, band, tol, quad) {
                Ok(read) => reads.push(read),
                Err(error) => errors.push(ValidationError::ShellRoleUndecided { solid, error }),
            }
        }
        // A shell whose role does not read leaves the solid's winding
        // unknowable; its refusal is the solid's verdict.
        if reads.len() < record.shells.len() {
            continue;
        }
        let outer = reads.iter().filter(|r| r.role == ShellRole::Outer).count();
        if outer > 1 {
            errors.push(ValidationError::SolidOuterShells { solid, outer });
            continue;
        }
        for (i, read) in reads.iter().enumerate() {
            let winding = |inside: &[bool]| -> i32 {
                reads
                    .iter()
                    .zip(inside)
                    .filter(|(_, inside)| **inside)
                    .map(|(t, _)| match t.role {
                        ShellRole::Outer => 1,
                        ShellRole::Void => -1,
                    })
                    .sum()
            };
            // The winding the shell's own contribution puts just across
            // it, and the one place its role is read.
            let (required, own) = match read.role {
                ShellRole::Outer => (0, 1),
                ShellRole::Void => (1, -1),
            };
            // A shell whose witnesses read different insides crosses
            // another, and stands at a wrong winding at one of them: one
            // `Outer` at most, so only one set of insides winds what the
            // role requires.
            let read_at = match witness_insides_everywhere(body, i, &reads, band, tol) {
                EveryInside::Read(inside) => winding(&inside),
                EveryInside::Crosses(first, other) => {
                    let first = winding(&first);
                    if first == required {
                        winding(&other)
                    } else {
                        first
                    }
                }
                EveryInside::Unread => continue,
            };
            if read_at != required {
                errors.push(ValidationError::ShellWinding {
                    solid,
                    shell: read.shell,
                    winding: read_at,
                    bounded: read_at + own,
                });
            }
        }
    }
    errors
}

/// Tier 3's local check battery (checks 1–6 + the +V invariant, check
/// 7), shared verbatim between [`validate_pseudomanifold`] and
/// [`contact_marks`] (M3 PR 6a: the tier-3′ validator runs the SAME
/// local passes — extraction, not copy-paste). Assumes the tier-1/2
/// coarse gate already passed.
///
/// Check 7 is made through `quad_lane` at SIGN level
/// ([`PlusVCheck::Through`]) — the certified quadrature from a door
/// whose bound names the right, the closed form from a `_structural`
/// door — which is what keeps this battery callable at every
/// [`crate::AtRestPolicy`] scalar, a dual included, with the certified
/// door and its `_structural` twin differing in exactly the lane they
/// hand in.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub(crate) fn tier3_local_checks<
    'b,
    T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy,
>(
    body: &'b Body<T>,
    tol: Tol,
    quad_lane: Option<T::QuadLane>,
) -> (
    Vec<ValidationError>,
    Option<crate::props::SignCertificate<'b, T>>,
) {
    let mut marks = slotmap::SecondaryMap::new();
    let mut handed = crate::rest_facts::Coincidences::default();
    let read = tier3_local_checks_marked(
        body,
        &mut marks,
        &mut crate::Tier3Facts::default(),
        &mut handed,
        tol,
        PlusVCheck::Through(quad_lane),
        <T as crate::props::AtRestPolicy>::offset_fit_lane(),
    );
    handed.left_to_the_gate();
    read
}

/// **Check 7's volume walk's whole verdict**, which is what a
/// sign-level walk stops on — never a reading of ONE round, which has an
/// arm that decides nothing. The walk measures every solid, and its
/// verdict reads the solid's orientation only where no aimed ray does
/// ([`plus_v_by_sign`]).
///
/// The difference is the bug this shape exists to make unwritable. An
/// undecided enclosure is a reason to refine, but a body whose sign
/// never became definite AND whose schedule ran out has not been
/// measured at all. So the walk's return type carries no open round:
/// the enclosure reading that yields one is turned into a verdict at the
/// moment the schedule ends, with the outstanding refusal in hand.
#[derive(Clone, Debug)]
pub(crate) enum PlusVVerdict {
    /// The volume is definitely positive.
    Pass,
    /// The volume is definitely negative.
    Refuse,
    /// Check 7 could not be made: the sign was still undecided when
    /// the certified quadrature ran out of schedule, so the body's
    /// volume is neither measurable nor sign-certifiable at this ε; or
    /// the round's interval re-derivation refused a face. The payload
    /// is that refusal.
    Uncomputable(crate::props::MassPropsError),
    /// The sign is unresolved by a limit of the measurement, not by the
    /// body ([`crate::props::SignLimit`]).
    Unresolved {
        /// What left the sign unresolved.
        limit: crate::props::SignLimit,
        /// The volume enclosure the walk stopped on, its ends read
        /// outward, where the door reads a bracket end.
        volume: Option<(f64, f64)>,
    },
    /// The sign is undecided about the body itself: in band, carrying
    /// its escalation, or straddling zero by the body's own rounding.
    Undecided(Option<Indeterminate>),
}

/// Check 7's names: the bracket's high end under `positive_volume`, the
/// refusal this check has always made, and its low end under
/// `positive_volume_enclosure`, whether the sign is already certain.
pub(crate) const PLUS_V: crate::props::RoleNames = crate::rows::PLUS_V;

/// Check 7's name on the interval re-derivation, which reads the exact
/// value of the stored geometry ([`crate::props::Round::certify`]).
pub(crate) const PLUS_V_EXACT: crate::props::RoleNames =
    crate::props::RoleNames::one("positive_volume_exact");

/// Check 7's predicate: the volume's sign, under its names.
pub(crate) const PLUS_V_SIGN: crate::props::SignNames = crate::props::SignNames {
    walk: PLUS_V,
    certified: PLUS_V_EXACT,
};

/// **Check 7's verdict off the role walk** ([`crate::props::role_walk`]):
/// a positive volume passes, a negative one refuses; where the walk
/// stopped on a refusal to measure, check 7 could not be made; where the
/// last round straddled zero at a face's world-origin width the sign is
/// unresolved, and otherwise it is undecided about the body.
fn plus_v_verdict(
    role: Result<crate::props::ShellRole, crate::props::RoleWalkRefusal>,
    volume: impl FnOnce() -> Option<(f64, f64)>,
) -> PlusVVerdict {
    use crate::props::{RoleWalkRefusal, ShellRole};
    match role {
        Ok(ShellRole::Outer) => PlusVVerdict::Pass,
        Ok(ShellRole::Void) => PlusVVerdict::Refuse,
        Err(RoleWalkRefusal::Refused(source)) => PlusVVerdict::Uncomputable(source),
        Err(RoleWalkRefusal::Unread {
            limit: Some(limit), ..
        }) => PlusVVerdict::Unresolved {
            limit,
            volume: volume(),
        },
        Err(RoleWalkRefusal::Poisoned(last) | RoleWalkRefusal::Unread { last, .. }) => {
            PlusVVerdict::Undecided(last.escalation())
        }
    }
}

/// **Check 7's verdict on `solid`, whose faces are `faces`**: the side
/// at infinity they leave, read by the reader of a shell's role
/// ([`crate::side_reader::side_at_infinity`]) — aimed rays
/// first, and the volume walk's `walked` verdict only where no face
/// offers an aim that reads. `Out` passes, `In` is inside out
/// ([`ValidationError::NegativeVolume`]), and a solid no reading decides
/// refuses ([`ValidationError::OrientationUndecided`], or the walk's
/// [`ValidationError::VolumeSignUnresolved`]). The walk's own refusal
/// to measure ([`ValidationError::VolumeUncomputable`]) is reported
/// whatever the rays read: it is the certificate's, which the door
/// hands on.
///
/// **A volume definitely negative refuses whatever the rays read**: it
/// breaks tier 3's positive-volume invariant on its own (D1 check 7:
/// definitely inside out by any reading is invalid). The two readings take
/// the face's side from different places — the rays from its sense, the
/// volume from its loops, which choose its region on the carrier — so a
/// body whose loops are wound against its faces' senses reads `Out` by
/// ray and negative by volume, and is refused as main refused it
/// (`node_probe_rows`' bicylinder minted the other way round).
fn plus_v_errors<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    solid: SolidKey,
    faces: Vec<FaceKey>,
    walked: Option<&PlusVVerdict>,
    band: Band,
) -> Vec<ValidationError> {
    use crate::side_reader::{SideUnread, side_at_infinity};
    use crate::solid_contain::SolidContainment;
    use crate::solid_contain::SolidFaces;
    let mut errors = Vec::new();
    if let Some(PlusVVerdict::Uncomputable(source)) = walked {
        errors.push(ValidationError::VolumeUncomputable {
            solid,
            source: source.clone(),
        });
    }
    if matches!(walked, Some(PlusVVerdict::Refuse)) {
        errors.push(ValidationError::NegativeVolume { solid });
        return errors;
    }
    let undecided = |reading| ValidationError::OrientationUndecided { solid, reading };
    // The walk's verdict as the reader's fallback: a side, or why not.
    let volume = || match walked {
        Some(PlusVVerdict::Pass) => Ok(SolidContainment::Out),
        Some(PlusVVerdict::Refuse) => Ok(SolidContainment::In),
        Some(PlusVVerdict::Unresolved { limit, .. }) => Err(Some(Err(*limit))),
        Some(PlusVVerdict::Undecided(reading)) => Err(Some(Ok(*reading))),
        Some(PlusVVerdict::Uncomputable(_)) | None => Err(None),
    };
    let read =
        SolidFaces::select(body, faces).and_then(|sel| side_at_infinity(body, &sel, band, volume));
    match read {
        Ok(Ok(SolidContainment::In)) => errors.push(ValidationError::NegativeVolume { solid }),
        // Uncomputable: reported above, the certificate's.
        Ok(Ok(_)) | Ok(Err(SideUnread::Fallback { volume: None, .. })) => {}
        Ok(Err(SideUnread::InBand(pair))) => {
            errors.push(undecided(OrientationUnread::Pair(Box::new(pair))));
        }
        Ok(Err(SideUnread::Fallback {
            volume: Some(Err(limit)),
            ..
        })) => {
            let volume = match walked {
                Some(PlusVVerdict::Unresolved { volume, .. }) => *volume,
                _ => unreachable!("an unresolved limit is read off the walk's Unresolved verdict"),
            };
            errors.push(ValidationError::VolumeSignUnresolved {
                solid,
                limit,
                volume,
            });
        }
        Ok(Err(SideUnread::Fallback {
            volume: Some(Ok(margin)),
            aimed,
            set_aside,
        })) => errors.push(undecided(OrientationUnread::Volume {
            margin,
            aimed,
            set_aside,
        })),
        Err(source) => errors.push(undecided(OrientationUnread::Ray(source))),
    }
    errors
}

/// **Check 4's reading of an edge's wedge**: the contact mark the
/// whole-edge fold's verdict earns ([`geom_brep::edge_wedge_over`]), and
/// the finding it raises, if any. `wrap` is a chart seam's edge, marked
/// [`ContactMark::Seam`] by its description's kind wherever its wedge
/// decided; `conventional` a description whose form claims the pair
/// under-determines the locus, which a crease refuses (D2's
/// prefer-intrinsic).
///
/// Pure, so that every verdict's finding is pinned by calling it,
/// including the pairing and end disagreements no certified geometry is
/// known to reach (`wedge_reading_table`). A settled wedge is legal at
/// rest — the crease, the seam, and the two ends, which the fold hands
/// out only where the jets separate at every station — and the lamina
/// and every mixed edge refuse. An end's legality is read at the
/// stations, not certified along the edge
/// (`work/select/a-wedge-end-is-legal-by-its-stations-not-certified-along-the-edge.md`). A mixed edge refuses rather than falls
/// silent: silence would validate a wedge end on an edge whose own
/// stations disagreed. A reading every station beside a spline face
/// agrees on, a crease the faces' normal bound does not carry across
/// some span between them or a tangency, which no span carries
/// ([`geom_brep::WedgeRung::Span`]), is unmarked
/// and raises nothing: the stations prove no defect, and the edge earns
/// no class.
pub(crate) fn wedge_reading(
    verdict: geom_brep::WedgeVerdict,
    edge: EdgeKey,
    wrap: bool,
    conventional: bool,
) -> (ContactMark, Option<ValidationError>) {
    use geom_brep::{Bend, WedgeVerdict as V};
    if let V::InBand(escalation) = verdict
        && escalation.rung() == geom_brep::WedgeRung::Span
    {
        return (ContactMark::Unmarked, None);
    }
    let mark = match verdict {
        V::InBand(_) | V::Mixed(_) => ContactMark::Unmarked,
        _ if wrap => ContactMark::Seam,
        V::Crease { .. } => ContactMark::Transverse,
        V::Seam {
            bend: Bend::Determinate,
            ..
        }
        | V::End {
            bend: Bend::Determinate,
            ..
        } => ContactMark::Tangent,
        V::Seam {
            bend: Bend::UnderDetermined,
            ..
        }
        | V::End {
            bend: Bend::UnderDetermined,
            ..
        }
        | V::Lamina => ContactMark::SmoothUnderdetermined,
    };
    let finding = match verdict {
        V::InBand(escalation) => Some(dihedral_finding(edge, escalation)),
        V::Mixed(stations) => Some(ValidationError::MixedDihedral { edge, stations }),
        V::Crease { .. } if conventional => Some(ValidationError::TransverseNotIntrinsic { edge }),
        // Conformal contact: refused, and no declaration is consulted
        // because none would cure it.
        V::Lamina => Some(ValidationError::LaminaWedge { edge }),
        V::Crease { .. } | V::Seam { .. } | V::End { .. } => None,
    };
    (mark, finding)
}

/// The per-edge tier-3 contact MARKS at rest (OQ7 level (i), M5 PR 9):
/// runs the structural coarse gate, then the tier-3 battery, and
/// returns the recorded per-edge [`ContactMark`]s (marks are only
/// meaningful on a valid body).
///
/// **This pass makes every check in ONE call**, which is why it is not
/// [`validate_geometric`] with a second return value: the whole
/// twelve-check battery runs in one call, check 7 included through the
/// certified quadrature ([`crate::QuadLane::certified`]), so its bound
/// names the certification right. Its `Err` is the battery's vector and differs
/// from the composed door's in one stated way: its check 7 is gated on
/// checks 1-6 only, where the composed door gates on the whole
/// structural phase. [`contact_marks_structural`] is the same pass
/// holding no quadrature lane, at every scalar with a bracket.
///
/// **No `_certificate` form**, and that is a roster decision rather
/// than a hole: this pass's product is the marks channel, the check-7
/// certificate has no consumer here, and a caller that wants it takes
/// [`validate_geometric_certificate`] or
/// [`validate_pseudomanifold_certificate`].
///
/// # Errors
///
/// The tier-1/2 report, else the tier-3 battery's vector — the same
/// [`ValidationError`]s in the same documented order.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub fn contact_marks<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    body: &Body<T>,
    tol: Tol,
) -> Result<slotmap::SecondaryMap<EdgeKey, ContactMark>, Vec<ValidationError>> {
    contact_marks_via(body, tol, Some(CertifiedLanes::<T>::held().quad))
}

/// **[`contact_marks`] holding NO quadrature lane** — the same pass at
/// every [`crate::AtRestPolicy`] scalar with a bracket, a
/// [`Dual`](geom_core::Dual) included, and it says less at every
/// scalar, for the reason [`validate_pseudomanifold_structural`]
/// states: check 7 runs through the closed form alone.
///
/// # Errors
///
/// As [`contact_marks`], plus the closed form's typed refusal.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub fn contact_marks_structural<
    T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy,
>(
    body: &Body<T>,
    tol: Tol,
) -> Result<slotmap::SecondaryMap<EdgeKey, ContactMark>, Vec<ValidationError>> {
    contact_marks_via(body, tol, None)
}

/// The marks pass with its quadrature lane as an argument — the shared
/// body of the certified door and its `_structural` twin.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
fn contact_marks_via<T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy>(
    body: &Body<T>,
    tol: Tol,
    quad_lane: Option<T::QuadLane>,
) -> Result<slotmap::SecondaryMap<EdgeKey, ContactMark>, Vec<ValidationError>> {
    validate_closed(body)?;
    let mut marks = slotmap::SecondaryMap::new();
    // This pass's product is the MARKS channel; its check-7 certificate
    // has no consumer here and is dropped at the one site that could
    // hand it on (`crate::validate_geometric_certificate` and
    // `crate::validate_pseudomanifold_certificate` are the returning
    // doors).
    let mut handed = crate::rest_facts::Coincidences::default();
    let (errors, _) = tier3_local_checks_marked(
        body,
        &mut marks,
        &mut crate::Tier3Facts::default(),
        &mut handed,
        tol,
        PlusVCheck::Through(quad_lane),
        <T as crate::props::AtRestPolicy>::offset_fit_lane(),
    );
    // Tier 3′'s census, which these marks feed, reads every overlap.
    handed.left_to_the_gate();
    if errors.is_empty() {
        Ok(marks)
    } else {
        Err(errors)
    }
}

/// **Whether the battery makes check 7, and through which lane** — the
/// one check of the battery that CERTIFIES is a parameter rather than a
/// dispatch, so a caller that names it says which derivation it meant.
///
/// [`PlusVCheck::NotMade`] is the composed [`validate_geometric`]'s
/// structural phase, and is not a refusal — that phase runs the battery
/// without check 7 because the composed door makes it next, through the
/// certified quadrature, and it returns no certificate. Every public
/// door's battery makes check 7 through [`plus_v_by_sign`], measured
/// with the lane it holds and certified through the scalar's own, so the
/// battery and [`validate_geometric`] decide the same question the same
/// way and differ only in which faces they can measure.
#[derive(Clone, Copy)]
pub(crate) enum PlusVCheck<T: crate::props::AtRestPolicy> {
    /// Check 7 is not made.
    NotMade,
    /// Check 7 is made at SIGN level through this lane — `None` being
    /// the closed form, which refuses typed on a face that needed the
    /// quadrature.
    Through(Option<T::QuadLane>),
}

/// Is every coordinate of a stored point a finite number? The value
/// channel of [`geom_core::is_finite_length`], per coordinate.
fn is_finite_point<T: Real>(p: &geom_core::Point3<T>) -> bool {
    use geom_core::is_finite_length as finite;
    finite(p.x) && finite(p.y) && finite(p.z)
}

/// Is a stored DIRECTION one — every component a finite number, and
/// the vector not the zero vector?
///
/// The zero question is asked through [`geom_core::is_zero_length`]
/// under that door's precondition — the length is asked
/// [`geom_core::is_finite_length`] first — so a vector whose components
/// are finite but whose NORM overflows (`(1e200, 0, 0)` at `f64`) is a
/// direction, not the zero vector, and passes. Underflowed vectors pass
/// too: not unit, but a direction. Unit-ness and orthogonality are the
/// frame's convention, held by [`geom::Frame`]'s type, not poison.
pub(crate) fn is_direction<T: Real>(v: &geom_core::Vec3<T>) -> bool {
    geom::cover::is_direction(*v)
}

/// **Check 1's poison read of an analytic surface**: every stored datum
/// that is not a finite number at this scalar, and every stored
/// direction (`normal`, `axis`, `u_ref`) that is the zero vector, in
/// field order. Empty for a surface whose every datum is a number and
/// every direction a direction — and for the spline kinds, whose datum
/// is a net that check 1 reads through [`geom::NurbsSurface::is_finite`]
/// instead.
///
/// Asked through the value channel ([`geom_core::is_finite_length`]),
/// with no bracket read and no threshold: whether a stored number is a
/// number is not a decision about geometry. The fields are
/// [`geom::Surface::data`]'s, the one walk every field-by-field
/// reader of a surface folds, so a datum a variant gains is read here
/// the day the walk names it.
///
/// **A zero direction is poison, the same argument for every one of
/// them**: a zero `normal` collapses a plane's `v_ref = normal × u_ref`;
/// a zero `axis` collapses a cylinder's `∂v`, a cone's generators and a
/// sphere's or torus's `v_ref = axis × u_ref`; a zero `u_ref` collapses
/// `radial(u)` for every axisymmetric kind and a plane's `v_ref`. None
/// of those describes the surface its variant names. [`is_direction`]
/// is the one reading.
///
/// **The two scalars answer "finite" differently on one shape**, and
/// that is `is_finite_length`'s value-channel semantics rather than
/// this read's: an interval ENCLOSURE whose upper end overflowed still
/// contains its truth and answers finite, where the same computation at
/// `f64` is `∞` and is refused. A stored datum reaches the interval
/// scalar through `Interval::from_f64` (NaN and `±∞` become NaI, which
/// is refused), so the difference bites only a datum that was COMPUTED
/// at interval type; filed as
/// `work/germ/check-1s-poison-read-takes-an-overflowed-interval-enclosure-for-a-number`.
pub(crate) fn poisoned_datums<T: Real>(surface: &Surface<T>) -> Vec<geom::SurfaceDatum> {
    let data = match surface.data() {
        geom::SurfaceData::Analytic(data) => data,
        geom::SurfaceData::Nurbs(_) | geom::SurfaceData::Approx(_) => return Vec::new(),
    };
    data.into_iter()
        .filter_map(|(datum, value)| (!datum_is_number(value)).then_some(datum))
        .collect()
}

/// **Check 1's poison read of an analytic edge carrier** — the curve
/// half of [`poisoned_datums`], through the same two readings
/// ([`geom_core::is_finite_length`] for a number, [`is_direction`] for
/// a direction) and for the same reason: a line whose `dir` is zero is
/// a point, a circle or ellipse whose `axis` or `u_ref` is zero is a
/// segment or a point, and a datum that is not a number describes
/// nothing. A `Nurbs` carrier's datum is its control net, read through
/// [`geom::NurbsCurve3::is_finite`] exactly as a surface net is: a
/// control point that is not a finite number (NaN or `±∞`) is
/// `Control`.
///
/// The fields are [`geom::Curve3::data`]'s, as the surface half's are
/// [`geom::Surface::data`]'s.
pub(crate) fn poisoned_curve_datums<T: Real>(curve: &geom::Curve3<T>) -> Vec<geom::CurveDatum> {
    let data = match curve.data() {
        geom::CurveData::Analytic(data) => data,
        geom::CurveData::Nurbs(net) => {
            return if net.is_finite() {
                Vec::new()
            } else {
                vec![geom::CurveDatum::Control]
            };
        }
        // The base opening's net is an affine image of the cyclic one,
        // so one is finite exactly where the other is.
        geom::CurveData::Periodic(p) => {
            return if p.whole_loop().is_finite() {
                Vec::new()
            } else {
                vec![geom::CurveDatum::Control]
            };
        }
    };
    data.into_iter()
        .filter_map(|(datum, value)| (!datum_is_number(value)).then_some(datum))
        .collect()
}

/// Check 1's reading of one analytic datum, surface or carrier: a point
/// finite, a direction a direction ([`is_direction`]), a number finite.
/// A number its type holds ([`geom::DatumValue::Held`]) is not read.
fn datum_is_number<T: Real>(value: geom::DatumValue<T>) -> bool {
    match value {
        geom::DatumValue::Point(p) => is_finite_point(&p),
        geom::DatumValue::Direction(v) => is_direction(&v),
        geom::DatumValue::Scalar(x) => geom_core::is_finite_length(x),
        geom::DatumValue::Held(_) => true,
    }
}

/// Check 1's datum findings on one analytic surface, named for `face`:
/// every datum [`poisoned_datums`] reads.
pub(crate) fn surface_datum_errors<T: Real>(
    face: FaceKey,
    surface: &Surface<T>,
) -> Vec<ValidationError> {
    let kind = surface.kind();
    poisoned_datums(surface)
        .into_iter()
        .map(|datum| ValidationError::PoisonedSurfaceDatum { face, kind, datum })
        .collect()
}

/// Check 1's datum findings on one edge carrier, named for `edge` —
/// the carrier half of [`surface_datum_errors`]: each datum that is
/// poison. A carrier's sizes are held by their types (a conic's
/// [`geom_core::Size`]s, a spiric's [`geom::RingTorus`]), so no datum is
/// read against a convention.
pub(crate) fn curve_datum_errors<T: Real>(
    edge: EdgeKey,
    carrier: &geom::Curve3<T>,
) -> Vec<ValidationError> {
    let kind = carrier.kind();
    poisoned_curve_datums(carrier)
        .into_iter()
        .map(|datum| ValidationError::PoisonedCurveDatum { edge, kind, datum })
        .collect()
}

/// Each crease of `knots` ([`geom_core::spline::KnotStructure::crease_runs`]),
/// ascending, as its value and multiplicity: read off the structure,
/// so exact and on no band.
fn knot_creases<T: geom_core::spline::SpanLocate>(
    knots: &geom_core::spline::Knots<T>,
) -> Vec<(f64, usize)> {
    let multiplicities = knots.structure().multiplicities();
    knots
        .structure()
        .crease_runs()
        .zip(knots.crease_values())
        .map(|(run, value)| (value.value_channel(), multiplicities[run]))
        .collect()
}

/// Check 1's crease findings on one `Nurbs` face surface, named for
/// `face`: [`ValidationError::CreasedSurface`] per crease, `u` first.
pub(crate) fn surface_crease_errors<T: geom_core::spline::SpanLocate>(
    face: FaceKey,
    net: &geom::NurbsSurface<T>,
) -> Vec<ValidationError> {
    [
        (geom_brep::ChartAxis::U, net.knot_values_u()),
        (geom_brep::ChartAxis::V, net.knot_values_v()),
    ]
    .into_iter()
    .flat_map(|(axis, knots)| {
        let degree = knots.degree();
        knot_creases(knots)
            .into_iter()
            .map(
                move |(knot, multiplicity)| ValidationError::CreasedSurface {
                    face,
                    axis,
                    knot,
                    multiplicity,
                    degree,
                },
            )
    })
    .collect()
}

/// Check 1's crease findings on one edge carrier, named for `edge`:
/// [`ValidationError::CreasedCurve`] per crease of a `Nurbs` carrier.
/// No other kind holds a crease: the analytic kinds are smooth, and a
/// periodic cubic's knots ascend strictly.
pub(crate) fn curve_crease_errors<T: geom_core::spline::SpanLocate>(
    edge: EdgeKey,
    carrier: &geom::Curve3<T>,
) -> Vec<ValidationError> {
    let geom::Curve3::Nurbs(spline) = carrier else {
        return Vec::new();
    };
    let knots = spline.knot_values();
    let degree = knots.degree();
    knot_creases(knots)
        .into_iter()
        .map(|(knot, multiplicity)| ValidationError::CreasedCurve {
            edge,
            knot,
            multiplicity,
            degree,
        })
        .collect()
}

/// [`tier3_local_checks`] with the check-4 contact marks KEPT (the
/// same pass — never classifying twice; the mark is the verdict the
/// dihedral/jet loop derives anyway), and the per-entity facts the
/// embedding question reads ([`crate::Tier3Facts`]): each face's run
/// from its edges (check 2) and from the vertices two faces can share
/// alone, each edge's class (check 4), each face's singular vertices
/// (check 6).
///
/// `plus_v` is check 7, handed in rather than dispatched ([`PlusVCheck`]
/// says why): the one check of this battery that CERTIFIES is the one
/// whose availability differs by scalar. What comes back beside the
/// verdicts is the [`crate::SignCertificate`] check 7 decided on —
/// `None` when the check was not made or a subject could not be derived
/// at all, which the vector then says.
///
/// Check 2 certifies every edge again through the scalar's edge door
/// ([`geom_brep::EdgeCurve::reattach`]): every check at a certifying
/// scalar (its locus read by its support), at every door alike, and
/// nothing at a dual.
///
/// `offset_fit` is check 1's re-derivation door for an `Approx` face
/// ([`geom_brep::OffsetFitLane`]), handed in for a THIRD reason: what
/// its absence means is
/// [`crate::AtRestPolicy::offset_fit_lane`]'s subject, not this
/// caller's rights. `None` is not a skip — the face is reported
/// [`ValidationError::ApproxLaneUnsupported`], because a surface
/// certificate is the one claim this kernel refuses to leave
/// unchecked.
///
/// Every check classifies at the run's linear band, `Band::linear(tol)`:
/// a body is validated at the ε it was built at (D2, D4), and `Tol` is
/// committed once per process, so that band is the build's.
// `plus_v` and `offset_fit` are INJECTED DERIVATIONS, each a door whose
// availability differs by caller: bundling them into one struct would
// hide behind a single name exactly the thing each parameter is here to
// make the caller state.
/// Each cycle of `face`'s region flattened ([`crate::props::loop_edges`]),
/// outer first: `Err` where the face has no outline or a loop does not
/// flatten.
fn flatten_area<T: Decide>(body: &Body<T>, face: FaceKey) -> Result<FlatLoops<T>, ()> {
    let area = body.proven_face(face).area_loops().map_err(|_| ())?;
    area.cycles()
        .map(|(lp, _)| crate::props::loop_edges(lp).map_err(|_| ()))
        .collect()
}

// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub(crate) fn tier3_local_checks_marked<
    'b,
    T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy,
>(
    body: &'b Body<T>,
    marks: &mut slotmap::SecondaryMap<EdgeKey, ContactMark>,
    facts: &mut crate::Tier3Facts<T>,
    handed: &mut crate::rest_facts::Coincidences,
    tol: Tol,
    plus_v: PlusVCheck<T>,
    offset_fit: Option<impl geom_brep::OffsetFitLaneOf<T>>,
) -> (
    Vec<ValidationError>,
    Option<crate::props::SignCertificate<'b, T>>,
) {
    let band = match Band::linear(tol) {
        Ok(band) => band,
        Err(error) => return (vec![ValidationError::Band { error }], None),
    };
    let mut errors = Vec::new();
    let mut certificate = None;

    // Every check below reads one face, edge, vertex, loop or solid: a
    // `⊔` of finished arrivals carries their verdicts on that
    // (`validate_geometric`, "Tier 3 is local"), so a check reading two
    // solids is not added here.

    // ------------------------------------------------------------------
    // Tier 3, check 1: surface implementedness (face-arena order).
    //
    // This is the consumer's described arm for a face's SURFACE, which
    // `geom`'s totality-and-poison rule requires to exist: a pending
    // slot is refused, a net that is not finite is refused as corrupt,
    // and an analytic surface's stored datums are answered by name,
    // poison first.
    //
    // An analytic surface's datum conventions (a radius above zero,
    // D3's ring `R > r > 0`, a sheet's range, a cone's half-angle inside
    // `(0, π/2)`) are held by its types, each decided where the surface
    // was minted (DESIGN `[sizes]`): a radius, ring or sheet a producer's
    // on the run's band and an import's on the file's band (the wider of
    // `ε_in` and the run's ε), a half-angle exactly, on no band.
    // Every door that mints a surface passes that mint. So check 1
    // reads only what no type holds, a datum that is no number.
    // ------------------------------------------------------------------
    for (face_key, face) in body.faces.iter() {
        // Cascade discipline: a face whose surface key does not resolve
        // is tier 1's `DanglingGeometry`, already reported, and the
        // coarse gate means we never reach here in that case.
        let Some(slot) = body.surfaces.get(face.surface) else {
            continue;
        };
        match slot.described() {
            Err(_) => {
                errors.push(ValidationError::UncertifiableSurface { face: face_key });
            }
            // A net is real geometry only if every control point is a
            // finite number; one that is not describes no locus, exactly
            // as an infinite radius does not. Real geometry's checks are
            // elsewhere — its seams at check 2, its flux at check 7.
            Ok(Surface::Nurbs(payload)) => {
                if !payload.is_finite() {
                    errors.push(ValidationError::PoisonedSurfaceDescription { face: face_key });
                }
                errors.extend(surface_crease_errors(face_key, payload));
            }
            // The approximating surface's certificate, read by its
            // support (O5): the slot's own where the face's surface is
            // the surface it was derived on and its classification the
            // run's, derived again on the stored description and fit
            // wherever a door moved it (or no lane is here to read it).
            //
            // **A derivation classifies against the RUN's ε, exactly as
            // every edge carrier is**: the surface stores no tolerance,
            // and O3's ratified claim is `≤ ε_precision`; see
            // `geom_brep::OffsetFitLane::recertify` for the argument,
            // and for why ε-tightening turning a loosely-minted surface
            // red is D4's blessed behaviour rather than a regression.
            // The witness travels; the value is read once, inside the
            // door. Nor its band: the door meters at `Band::linear(tol)`,
            // which it derives itself, NOT at this battery's `band`.
            // A slot holding no certificate has none to read: it derives.
            Ok(Surface::Approx(held_by)) => {
                match slot.offset().unwrap_or(crate::ApproxRead::Derive(held_by)) {
                    crate::ApproxRead::Read(classified, _)
                        if offset_fit.is_some_and(|lane| lane.reads(classified, tol)) =>
                    {
                        offset_read_tally::read();
                    }
                    crate::ApproxRead::Read(_, approx) | crate::ApproxRead::Derive(approx) => {
                        offset_read_tally::derived();
                        match offset_fit {
                            Some(lane) => {
                                if let Err(error) = lane.recertify(approx, tol) {
                                    errors.push(ValidationError::ApproxCertification {
                                        face: face_key,
                                        error,
                                    });
                                }
                            }
                            None => {
                                errors.push(ValidationError::ApproxLaneUnsupported {
                                    face: face_key,
                                    scalar: T::NAME,
                                });
                            }
                        }
                    }
                }
            }
            // Every analytic kind: its datums that are no number. Every
            // scalar datum a kind stores is held inside its convention by
            // its type, decided where the surface was minted.
            Ok(
                surface @ (Surface::Plane { .. }
                | Surface::Cylinder { .. }
                | Surface::Cone { .. }
                | Surface::Sphere { .. }
                | Surface::Torus { .. }
                | Surface::Spindle { .. }),
            ) => errors.extend(surface_datum_errors(face_key, surface)),
        }
    }

    // ------------------------------------------------------------------
    // Tier 3, check 1, CARRIER half (edge-arena order): every analytic
    // edge carrier's stored datums, read exactly as a surface's are,
    // for poison. Certification meters a carrier
    // against its endpoints and description, and a carrier whose datum
    // describes no curve of its kind can pass that (a circle whose
    // `axis` is zero traces the diameter it spans), so the datum is asked
    // by name here and not left to check 2's residuals.
    // ------------------------------------------------------------------
    for (edge_key, edge) in body.edges.iter() {
        let Some(curve) = body.curves.get(edge.curve).and_then(CurveGeom::certified) else {
            continue;
        };
        errors.extend(curve_datum_errors(edge_key, curve.carrier()));
        errors.extend(curve_crease_errors(edge_key, curve.carrier()));
    }

    // One wedge reader for checks 2 and 4: each face's boundary is
    // collected once, and each edge's reach is read once and shared by
    // its re-certification and its dihedral check (`crate::WedgeReach`).
    let wedges = crate::WedgeReach::new(body, band);
    let mut reaches: slotmap::SecondaryMap<EdgeKey, crate::wedge_reach::EdgeReach<'_, '_, '_, T>> =
        slotmap::SecondaryMap::new();

    // ------------------------------------------------------------------
    // Tier 3, check 2: carrier re-certification + description adjacency
    // (edge-arena order). Tier 1 guarantees every key below resolves;
    // the `else` arms are unreachable and stay silent (cascade
    // discipline — the structural report already fired, and the gate
    // above means we never get here in that case).
    // ------------------------------------------------------------------
    for (edge_key, edge) in body.edges.iter() {
        // Null scaffolding cannot reach the tier-3 passes: the coarse
        // gate ran tier 2, which refuses null entities at rest.
        let Some(curve) = body.curves.get(edge.curve).and_then(CurveGeom::certified) else {
            continue;
        };
        let Some((p_start, p_end)) = edge_endpoints(body, edge.he_plus) else {
            continue;
        };
        // Re-certification runs through the scalar's edge door
        // (`EdgeCurve::reattach`): every check at a certifying scalar, at
        // every door alike, and nothing at a dual, the wedge
        // levered at the edge's two faces' reach. The edge's locus
        // certificate is read only where the door compares its support
        // with the edge as it stands, and derived again elsewhere. It meters the chart image the body stores where
        // the op metered it (`Body::stated_pair_image`, an
        // `OnPair` rim's wall image), so rest and op read one image. The
        // body is this door's input, so a span refusal is reported.
        let stated = curve
            .description()
            .resting_pair()
            .and_then(|pair| body.stated_pair_image(edge_key, pair));
        let Ok(sides) = crate::readback::edge_sides(body, edge_key) else {
            continue;
        };
        let (t0, t1) = curve.params();
        let reach = wedges.reach(
            [sides.plus.face, sides.minus.face],
            curve.carrier(),
            (t0, t1),
        );
        reaches.insert(edge_key, reach);
        let faces = [sides.plus.face, sides.minus.face];
        let runs = wedges.runs_from_edge(faces, curve.carrier(), (t0, t1));
        for (face, run) in faces.into_iter().zip(runs) {
            facts.keep_edge_run(face, edge_key, run);
        }
        if let Err(error) = crate::policy_lane::reattach(
            crate::policy_lane::Origin::Callers,
            curve,
            p_start,
            p_end,
            |k| body.resolve_surface(k),
            reaches[edge_key].bounds(),
            band,
            stated.as_ref(),
        ) {
            errors.push(ValidationError::EdgeCertification {
                edge: edge_key,
                error,
            });
        }
        // **The transience fence** (U2's Q2 as corrected): the
        // scaffolding door is for edges whose surfaces do not exist
        // yet. This edge has two faces — the lookup above answered —
        // so it has a chart, and a scaffold here is a construction
        // that stopped half-way.
        if curve.description().is_scaffold() {
            errors.push(ValidationError::ScaffoldAtRest { edge: edge_key });
        }
        if !Named::of_description(curve.description()).adjacent_at_rest(sides) {
            errors.push(ValidationError::DescriptionNotAdjacent { edge: edge_key });
        }
    }

    // ------------------------------------------------------------------
    // Tier 3, check 3: planar-face corners on their plane (face-arena
    // order; outer loop then rings; vertices in cycle order), each read
    // by the mint's own incidence decider
    // ([`geom_brep::read_point_incidence`]: the point's distance from the
    // plane in its own frame, less its rounding), so a corner on its
    // plane far from the plane's anchor reads on, and every reading ends
    // as an incidence read ([`ValidationError::incidence_read`]).
    //
    // S10 CATEGORY C (orientation-free): a distance from the plane does
    // not depend on which side the material is.
    // ------------------------------------------------------------------
    for face in body.face_views() {
        let face_key = face.key();
        let Ok(plane @ Surface::Plane { .. }) = face.surface() else {
            continue;
        };
        for member in face.boundary() {
            let (vertex, point) = (member.vertex(), body.member_point(&member));
            match geom_brep::read_point_incidence(point, plane, band)
                .map_err(|e| geom_brep::IncidenceRead::of(&e))
            {
                Ok(()) => {}
                Err(Some(geom_brep::IncidenceRead::Undecided(cause))) => {
                    errors.push(ValidationError::PlanarFaceEscalated {
                        face: face_key,
                        vertex,
                        cause,
                    });
                }
                Err(_) => {
                    errors.push(ValidationError::PlanarFaceResidual {
                        face: face_key,
                        vertex,
                    });
                }
            }
        }
    }

    // The vertices two faces can share with no edge on them.
    facts.keep_fan_runs(body, &wedges);

    // ------------------------------------------------------------------
    // Tier 3, checks 4–5 (one edge sweep, samples shared):
    //
    // 4. The edge's wedge at interior samples (edge-arena order; the
    //    first escalating sample, one error per edge), levered at the
    //    faces' extent (`crate::wedge_reach`). Beside a spline face the
    //    wedge is read off the chart's jet at the edge's image: what the
    //    stations prove is found, what they only agree on keeps no class
    //    (see the in-loop note). A wrap edge and an edge beside a spline
    //    face fall outside the must-carry rule.
    // 5. Planar-boundary containment (M2 PR 3 fix pass, S3): the same
    //    interior carrier samples are checked against each ADJACENT
    //    face's surface when that surface is a plane — the
    //    between-vertices counterpart of check 3 (plus face first, then
    //    the minus face when distinct; first failing sample, one error
    //    per edge-face pair). Curved-face containment is NOT checked
    //    (`validate_geometric`'s not-yet-checked list; #638).
    //
    // S10:
    //
    // - **Check 4: CATEGORY A.** It hands the whole-edge fold both
    //   faces' `Face::sense` bits, and must — a crease's sign and a
    //   tangency's material side ARE the face orientation (D1's ratified
    //   wedge table, the #131 second-order ruling). The class the fold
    //   reads first takes the two SURFACES only and is invariant under
    //   `revert`; the fold's verdict is not: reverting a body maps
    //   `Cusp` ↔ `Slit` and convex ↔ concave, the ruling's own symmetry.
    // - **Check 5: CATEGORY C.** It tests `(p − origin)·n` against
    //   `Zero`, sign-invariant for the same reason as check 3.
    // ------------------------------------------------------------------
    for (edge_key, edge) in body.edges.iter() {
        // Null scaffolding cannot reach the tier-3 passes: the coarse
        // gate ran tier 2, which refuses null entities at rest.
        let Some(curve) = body.curves.get(edge.curve).and_then(CurveGeom::certified) else {
            continue;
        };
        if edge_endpoints(body, edge.he_plus).is_none() {
            continue;
        }
        let Ok(sides) = crate::readback::edge_sides(body, edge_key) else {
            continue;
        };
        let (f_plus, fs_plus) = (sides.plus.face, sides.plus.surface);
        let (f_minus, fs_minus) = (sides.minus.face, sides.minus.surface);
        let (Some(s_plus), Some(s_minus)) = (
            body.get_surface(fs_plus).ok(),
            body.get_surface(fs_minus).ok(),
        ) else {
            continue;
        };
        let (t0, t1) = curve.params();
        // The wedge is levered at the farther face's extent, never the
        // edge's own (`crate::wedge_reach`), read once by check 2 under
        // the same three guards as this loop's.
        let reach = reaches
            .get(edge_key)
            .map(|r| r.bounds())
            .unwrap_or_else(|| {
                unreachable!("check 2 read {edge_key:?}'s reach under this loop's guards")
            });
        // Check 4: the whole-edge wedge fold over the stations
        // (`geom_brep::edge_wedge_over`), read by `wedge_reading`: a
        // crease, the π seam, a wedge end or the lamina, a split or a
        // mixed edge, or an escalation, whose finding exempts the edge
        // from the rest of the check. A crease refuses a conventional
        // description (D2's prefer-intrinsic), whoever stated it; a
        // definitely-smooth edge, a seam between two faces of one surface
        // among them, keeps its conventional one (the D2 conventional
        // split).
        //
        // A spline face (`Nurbs`, or `Approx` through its fit) is read
        // off its chart's jet at the edge's image on it (C7): what its
        // stations prove, a sign or class that changes between them, a
        // lamina, an escalation, is found as an analytic face's is. A
        // crease they agree on is a class of the edge where the faces'
        // normal bound carries its sign across every span between them,
        // and is marked as an analytic face's is; a tangency they agree
        // on (a seam or a wedge end) is never carried across the spans.
        // Where nothing is carried (`geom_brep::WedgeRung::Span`) the edge
        // stays `Unmarked` with no class kept. The prefer-intrinsic demand stays off
        // them: their wall junctions keep the conventional descriptions
        // their loft and sweep builders mint (the README's
        // prefer-intrinsic paragraph).
        //
        // S10 CATEGORY A: the fold reads both faces' `Face::sense` bits,
        // and must — a crease's sign and a tangency's material side ARE
        // the face orientation. Its class reads neither, and is
        // revert-invariant; reverting a body maps `Cusp` ↔ `Slit` and
        // convex ↔ concave, the ruling's own symmetry.
        let spline_beside = s_plus.spline_chart().is_some() || s_minus.spline_chart().is_some();
        // The must-carry rule's demand keys on the description's FORM:
        // a conventional form claims the pair under-determines the
        // locus, which the rule decides whoever stated it.
        let conventional = curve.description().is_conventional() && !spline_beside;
        let Some(verdict) = crate::edge_wedge::edge_wedge_at(body, edge_key, reach, band) else {
            continue; // unreachable on tier-1 input
        };
        let wrap = curve.description().is_wrap();
        if let Some(class) = crate::EdgeClass::of(verdict) {
            facts.keep_class(edge_key, class);
        }
        let (mark, finding) = wedge_reading(verdict, edge_key, wrap, conventional);
        errors.extend(finding);
        if mark == ContactMark::Tangent
            && conventional
            && geom_brep::tangent_certificate_lane(curve.carrier(), s_plus, s_minus)
        {
            // The lane condition IS the jet certificate's per-class
            // boundary, consulted from its one home
            // (`geom_brep::tangent_certificate_lane`, C12.1): outside
            // it nothing is demanded or certified — a Line-on-Cone
            // tangency, say, is neither.
            errors.push(ValidationError::TangentNotIntrinsic { edge: edge_key });
        }
        marks.insert(edge_key, mark);
        // Check 5: planar-boundary containment against each distinct
        // adjacent planar face.
        let mut adjacent = vec![(f_plus, fs_plus)];
        if f_minus != f_plus {
            adjacent.push((f_minus, fs_minus));
        }
        // The edge's carrier read on the plane over the edge's span by the
        // mint's own incidence decider, as the edge's own read
        // ([`geom_brep::read_edge_incidence`]): a conic over the edge, not
        // its whole turn, so an arc on the face whose circle leaves it past
        // the arc's ends is on the face.
        for (face_key, surface_key) in adjacent {
            let Some(plane @ Surface::Plane { .. }) = body.get_surface(surface_key).ok() else {
                continue;
            };
            match geom_brep::read_edge_incidence(curve.carrier(), t0, t1, plane, band)
                .map_err(|e| geom_brep::IncidenceRead::of(&e))
            {
                Ok(()) => {}
                Err(Some(geom_brep::IncidenceRead::Undecided(cause))) => {
                    errors.push(ValidationError::PlanarBoundaryEscalated {
                        face: face_key,
                        edge: edge_key,
                        cause,
                    });
                }
                Err(_) => {
                    errors.push(ValidationError::PlanarBoundaryResidual {
                        face: face_key,
                        edge: edge_key,
                    });
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Tier 3, check 6: planar loop-role winding (M5 S1 fix pass) — the
    // region-bounding statement's PLANAR half, previously a documented
    // deferral of this battery: on every planar face, the outer loop
    // must wind positively around the outward normal and every cycle
    // ring negatively (empty rings bound no area and are exempt;
    // Zero/escalated windings are exempt — the check-7 posture). The
    // margin is the Newell functional `n · Σ (pᵢ−p₀)×(pᵢ₊₁−p₀)` —
    // twice the loop's signed enclosed area — through the reified
    // `bool_ring_run_winding` predicate (the same margin the boolean
    // join's ring lane and the merge role normalization decide on),
    // metered to a LENGTH by the loop's perimeter: 2A/P, the region's
    // mean width (audit F4; derivation at `crate::loop_winding`, the
    // sum's one home, the same discipline as check 7's V/A below).
    // A role inversion passes every volume gate (they are
    // role-invariant) but silently corrupts tessellation/export;
    // this closes that class structurally.
    //
    // **Scope: loops of every carrier.** A
    // bare vertex-chord Newell sum is the enclosed area only for
    // straight boundaries — a 270° sector's chord quad self-crosses — so
    // an arc enters exactly: `2A` is the chord Newell plus, per arc, its
    // conic segment `axis · a·b · (Δ − sin Δ)` (`a = b = R` for a
    // circle; an elliptic arc is the circle's affine image), odd in the
    // signed span `Δ` and therefore carrying the traversal sign, and the
    // perimeter lever is re-metered to the arcs' own lengths — exactly
    // for a circle, and for an ellipse by the upper bound `|Δ|` times the
    // larger semi-axis.
    // An upper-bound lever shrinks the metered margin `2A/P`, so a thin
    // elliptic region escalates where a circular one of the same width
    // decides; escalation is exempt, so the bound can cost a verdict
    // and never mint a wrong one. That arithmetic has
    // one home, `crate::loop_winding`, which the merge's role assigner
    // (`merge_faces`) decides on as well, so the checker falsifies a
    // role by the very functional that assigned it — so an error IN the
    // functional moves both sides together and this arm cannot see it.
    // The independent guard is a row whose roles come from another
    // derivation: `m5_s10_face_sense`'s extruded washer (roles from
    // `profile`'s containment pass, chord terms zero) and its R ≠ 1,
    // Δ ≠ π crescent, which refuse the HONEST body under a mis-signed
    // or mis-scaled arc term. A LINE-only loop is decided by the chord
    // sum alone, the correction block structurally skipped.
    //
    // A spline edge and a spiric one enter the same way, by their own
    // bulge and length bound (`crate::loop_winding`'s module docs: a
    // non-rational spline's is exact through the exact rule's degrees; a
    // rational spline's, a higher-degree one's and a spiric's a certified
    // enclosure refined to a sign).
    //
    // **The residue this arm does not examine**: a loop with an edge
    // read by its enclosure alone (a spiric, a rational spline, a
    // non-rational one past the exact rule's degrees), at a scalar that
    // does not certify, or where the enclosure reads nothing
    // (`crate::loop_winding::Unwound`). A planar face bounded so carries
    // a stored sense this arm does not falsify.
    //
    // **The S10 sense gate.** A face's outward normal is the chart
    // normal with `sense` folded in, so the winding is compared against
    // the OUTWARD normal — CATEGORY A: the chart normal alone is not
    // the face's orientation any more, and reading it raw would make
    // this check blind to exactly the corruption it exists to catch.
    // With the sign threaded, check 6 *is* the "the two encodings
    // agree" gate: `Face::sense` and the loops' stored winding are two
    // encodings of one fact (interior-left ⇒ the outer loop winds CCW
    // about the outward normal ⇒ CCW about the chart normal iff
    // `sense`), and a body where they disagree is INSIDE-OUT. Tier 3
    // refuses it here, per face, and no volume gate can: check 7 is
    // computed from the same loop windings, so an inside-out face is
    // invisible to it (flipping `sense` alone changes no winding and
    // therefore no volume). Check 6 — this planar arm and the curved
    // arm below (M6-6) — is where the sense bit is read as a claim to
    // be falsified rather than as a sign to be honored.
    // ------------------------------------------------------------------
    for (face_key, face) in body.faces.iter() {
        let Some(&Surface::Plane { frame, .. }) = body.get_surface(face.surface).ok() else {
            continue;
        };
        let normal = frame.axis();
        // The face's outward normal through the one door: the bit is
        // read here for what it CLAIMS (which side is material), and
        // the loop's stored winding is falsified against that claim.
        let outward = plane_outward_normal(face, normal).vec();
        for (role, l) in face.loop_roles() {
            let is_outer = role.is_outer();
            // Only a DEFINITE wrong sign refuses (doc on the variant:
            // the check-7 posture — Zero and escalated windings are
            // exempt, so degenerate pillows stay legal and
            // ε-tightening never flips valid → invalid).
            let wrong = if is_outer {
                Sign::Negative
            } else {
                Sign::Positive
            };
            // An empty ring and a loop the sum does not wind (banner:
            // an enclosure-only edge with no certified enclosure) are
            // not asked. Tier 3 runs on a body tier 1 cleared.
            let Some(winding) = body.planar_loop_winding(l, outward, band) else {
                continue;
            };
            if winding == Ok(wrong) {
                errors.push(ValidationError::LoopRoleInverted {
                    face: face_key,
                    r#loop: l,
                });
            }
        }
    }

    // ------------------------------------------------------------------
    // Tier 3, check 6, CURVED arm (M6-6): the sense-vs-boundary
    // material-side gate for the analytic curved kinds. The same
    // statement as the planar arm — the face's two orientation
    // encodings must agree — but the boundary's encoding is read the
    // way the flux lanes read it:
    // `geom_brep::props::boundary_material_sign_holding` reads every
    // loop, per kind: the chart Green form's sign on a cylinder or
    // torus (`props_chart_area_side`), the axial vector area's on a
    // cone (`props_cone_area_side`), and on a sphere the side of its
    // loops with positive area with holes (`props_sphere_face_area`) or,
    // without, the side of the loop holding the face's own singular
    // vertices and no other pole (`props_sphere_pole_winding`).
    // None rests
    // on an iso-rectangle premise. The final comparison is two exact
    // ±1s, genuinely combinatorial.
    //
    // Fires BEFORE check 7, which cannot see this defect on the
    // traversal-derived kinds: a lone sense flip on a cylinder, cone
    // or torus face leaves the volume BIT-IDENTICAL (M6-6 substrate
    // truth table), and a whole-body-inverted washer/cone/donut even
    // keeps its POSITIVE volume (this arm refuses their walls; the
    // planar arm above, their arc-bounded caps).
    //
    // Posture inherited (check 7): only a DEFINITE disagreement
    // refuses. A failed derivation (escalated classification,
    // degenerate/out-of-inventory boundary, an uncertifiable loop) is
    // EXEMPT here — corrupt structure is tier 1/2's job, an
    // uncomputable volume is check 7's. A cylinder or sphere face whose
    // trims no closed form parses (a section curve, an ellipse) is read
    // instead through the rotational quadrature lane's Green form
    // (`quad_lane::material_sign`): its signed chart area on the
    // cylinder, and on the sphere that area with the poles its wrap tips
    // hold; it is exempt only where the lane refuses or escalates too,
    // and on a torus, which the lane does not read for a side
    // (`step-export`'s `m6_6_sense_gate` rows pin the ellipse-trimmed
    // walls). A one-loop sphere
    // face with both poles on its loop encodes no side alone
    // (`Unencoded`), and is read through its SEAM REGION: the faces on
    // its surface entity it reaches across shared edges
    // ([`seam_region`]), whose boundary encodes a side by its area or
    // by a pole on an interior edge (`sphere_region_material_sign`).
    // Exempt: the regions that reader leaves unread, listed on
    // `CurvedSenseInverted`. A tip the face's chart image drops is
    // handed to the reader as a point the face holds, so a wrap-tip cap
    // lies on the side of its loop holding its tip's pole and not the
    // other. A face with a pole off its loop on each side and neither
    // at such a tip holds a pole under either sense, and is exempt: the
    // chart-singularity arm below refuses it.
    // ------------------------------------------------------------------
    // Every seam region of a sphere, read once: the cover census here,
    // the pole read below for a member whose own boundary encodes no side.
    let mut regions = crate::props::read_seam_regions(body, body.faces.keys(), band);
    // Each sphere, cone and spindle face's loops as this arm flattens
    // them, and each spline face's with a collapsed side, kept for the
    // chart-singularity arm below. A sphere or cone
    // face is kept once its side is read (a face whose images refuse is
    // exempt there, as here); a spindle face as soon as its loops
    // flatten, since its apex must be shown clear whatever this arm
    // reads, and one whose loops do not flatten is kept in `unflattened`
    // and refused there unshown, as a spline face with a collapsed side
    // whose loops do not flatten is.
    let mut flattened: SecondaryMap<FaceKey, FlatLoops<T>> = SecondaryMap::new();
    let mut unflattened: Vec<FaceKey> = Vec::new();
    for region in &regions {
        if let (Some(&face), Some(cover)) = (region.members.first(), region.cover.clone()) {
            errors.extend(census_finding(face, cover));
        }
    }
    for (face_key, face) in body.faces.iter() {
        // A dangling key is tier 1's; a pending face is check 1's.
        let Some(surface) = body.get_surface(face.surface).ok() else {
            continue;
        };
        if matches!(surface, Surface::Plane { .. }) || surface.spline_chart().is_some() {
            // Planar: the Newell arm above. Spline charts: the quadrature lane
            // is winding-derived end to end, bit-free by design (S10
            // module docs) — recorded residual, out of this arm's
            // scope. A spline face with a collapsed side is kept for the
            // chart-singularity arm below, which reads its loops alone.
            // One whose loops do not flatten is kept in `unflattened`, as
            // a spindle face is, and its sides refused there unshown.
            if !geom_brep::chart_singularity::singular_points(surface).is_empty() {
                match flatten_area(body, face_key) {
                    Ok(full) => {
                        flattened.insert(face_key, full);
                    }
                    Err(_) => unflattened.push(face_key),
                }
            }
            continue;
        }
        // Every loop's chart image: a cylinder face reads its side off
        // its whole boundary's chart Green form, rings included, as its
        // flux does, each loop that bounds area.
        let sheet = matches!(surface, Surface::Spindle { .. });
        let Ok(full) = flatten_area(body, face_key) else {
            if sheet {
                unflattened.push(face_key);
            }
            continue; // derivation exempt (posture above)
        };
        if sheet {
            flattened.insert(face_key, full.clone());
        }
        // The tips the images drop are the face's own: the datum of its
        // side.
        let Ok((images, held)) = full
            .iter()
            .map(|(_, cycle)| crate::props::image_with_tips(body, cycle))
            .collect::<Result<(FlatLoops<T>, Vec<Vec<geom_core::Point3<T>>>), _>>()
        else {
            continue; // derivation exempt (posture above)
        };
        let held: Vec<geom_core::Point3<T>> = held.into_iter().flatten().collect();
        // The loops that bound area on the chart, read by the closed
        // form and by the lane alike.
        let flat: Vec<crate::props::FlatLoop<T>> = images
            .iter()
            .filter(|(edges, _)| geom_brep::chart_image::bounds_area(edges))
            .cloned()
            .collect();
        let loops: Vec<&[geom_brep::props::LoopEdge<T>]> =
            flat.iter().map(|(edges, _)| edges.as_slice()).collect();
        let side = geom_brep::props::boundary_material_sign_holding(surface, &loops, &held, band);
        // A cylinder or sphere face whose trims no closed form reads is
        // read through the rotational lane, over the same chart images
        // and wrap tips (`quad_lane::material_sign`). A sphere face none
        // of whose loops bounds area is the whole surface, signed by its
        // sense (DESIGN `[topology.tiers]`): there is nothing to read
        // against the bit. A refusal or escalation of the lane leaves
        // the face exempt, as a closed form's does (the posture above;
        // the arm is outside `escalation-discards.sh`'s shape).
        let lane_side = || {
            if flat.is_empty() && matches!(surface, Surface::Sphere { .. }) {
                return None;
            }
            let lane = <T as crate::props::AtRestPolicy>::quad_lane()?;
            match crate::props::QuadLaneOf::material_sign(lane, body, surface, &flat, &held, band) {
                Ok(geom_brep::props::MaterialSign::Encoded(side)) => Some(side),
                Ok(geom_brep::props::MaterialSign::Unencoded) => None,
                Err(_) => None,
            }
        };
        if matches!(surface, Surface::Sphere { .. } | Surface::Cone { .. }) {
            flattened.insert(face_key, full);
        }
        match side {
            Ok(geom_brep::props::MaterialSign::Encoded(side)) => {
                // Two exact ±1s: the derived side is definite by
                // construction, the sense bit is stored — a discrete
                // comparison, no scalar, no band.
                if (side == Sign::Positive) != face.sense.same_sense() {
                    errors.push(ValidationError::CurvedSenseInverted { face: face_key });
                }
            }
            // The face's own boundary encodes no side: its seam region's
            // does, where the region has a boundary with a pole off it,
            // and one read serves every member. A region read that
            // refuses is exempt, as a face's is below.
            Ok(geom_brep::props::MaterialSign::Unencoded) => {
                let Some(region) = regions.iter_mut().find(|r| r.members.contains(&face_key))
                else {
                    continue; // derivation exempt (posture above)
                };
                let region = match region.side(band) {
                    Some(geom_brep::props::MaterialSign::Encoded(side)) => Some(side),
                    _ => lane_side(),
                };
                if let Some(side) = region
                    && (side == Sign::Positive) != face.sense.same_sense()
                {
                    errors.push(ValidationError::CurvedSenseInverted { face: face_key });
                }
            }
            // A REFUSED closed form is read through the rotational lane
            // instead, whose reading, where it gives one, is held
            // against the bit as the closed form's is. Where the lane
            // refuses too the face is exempt, never a disagreement (the
            // posture above, and the contract on `boundary_material_sign`
            // itself): a face that refuses here for a cause the volume
            // needs refuses there, and check 7 reports it cause-carrying
            // as `VolumeUncomputable { source }`, a report an error
            // pushed here would pre-empt, check 7 being gated on
            // `errors.is_empty()`.
            Err(_) => {
                if let Some(side) = lane_side()
                    && (side == Sign::Positive) != face.sense.same_sense()
                {
                    errors.push(ValidationError::CurvedSenseInverted { face: face_key });
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Tier 3, check 6, CHART-SINGULARITY arm (`docs/DESIGN.md`
    // `[topology.tiers]`): every chart singularity in a face's closure is
    // a vertex of it. Each sphere pole, cone apex and spindle sheet apex
    // is placed on the face's boundary by
    // `geom_brep::chart_singularity::place_on_boundary`,
    // the reading STEP import makes such a point a vertex by: at a vertex
    // passes, inside an edge refuses, and a distance in band refuses as
    // undecided, carrying its ending. Off the boundary, its side is the
    // one region arm's reading (`crate::one_region`): the face's
    // point-in-face door at the point, every surface cycle kept, which
    // places it in the face (refused) or outside it, and a reading in
    // band refuses as undecided. Exempt (the not-yet-checked list): an
    // edge on a sampled carrier whose refinement settles neither on nor
    // off, and a face no door reads or no path of whose door settles.
    // The loops are check 6's curved arm's, and "at a vertex" reads each
    // vertex's stored point.
    //
    // A sheet apex is read as a pole is: at a vertex passes, inside an
    // edge or the interior refuses. It is stricter only where it is not
    // shown outside the face, which refuses `SheetApexReached` where a
    // pole is exempt. The sheet's door leaves a point on its axis unread,
    // so an apex's side is the walk of each surface cycle's chart image
    // through the sheet's chart (`geom_brep::chart_singularity::holds`); not
    // shown outside is that walk unread, the boundary placement refusing
    // without a reading in band, or loops that do not flatten. Only a
    // reading in band stays the undecided finding, which carries its
    // ending.
    // ------------------------------------------------------------------
    let sheet_unshown = |face: FaceKey, errors: &mut Vec<ValidationError>| {
        use geom_brep::chart_singularity::{Singularity, singular_points};
        let Some(surface) = body
            .faces
            .get(face)
            .and_then(|f| body.get_surface(f.surface).ok())
        else {
            return;
        };
        for (point, _) in singular_points(surface) {
            match point {
                // A horn's cusp is both apexes, one per copy of `v`, and
                // each copy is unshown: two findings at one point.
                Singularity::SheetApexUp | Singularity::SheetApexDown => {
                    errors.push(ValidationError::SheetApexReached { face, point });
                }
                // A spline face's side, unplaced: no side is read through
                // a spline chart, and its loops gave nothing to place it on.
                Singularity::Side(_) => errors.push(ValidationError::ChartSingularityUndecided {
                    face,
                    point,
                    reading: geom_brep::chart_singularity::Undecided::SplineSide,
                }),
                Singularity::North | Singularity::South | Singularity::Apex => {}
            }
        }
    };
    for &face in &unflattened {
        sheet_unshown(face, &mut errors);
    }
    for (face_key, flat) in flattened.iter() {
        use geom_brep::chart_singularity::{
            FaceLoop, Lies, SideUnread, Undecided, place_on_boundary, singular_points,
        };
        let Some(surface) = body
            .faces
            .get(face_key)
            .and_then(|face| body.get_surface(face.surface).ok())
        else {
            continue; // unreachable: the curved arm read both
        };
        let points = singular_points(surface);
        if points.is_empty() {
            continue;
        }
        let Some(corners) = flat
            .iter()
            .map(|(_, hes)| {
                hes.iter()
                    .map(|&he| {
                        let he = body.half_edges.get(he)?;
                        body.points.get(body.vertices.get(he.start)?.point).copied()
                    })
                    .collect::<Option<Vec<_>>>()
            })
            .collect::<Option<Vec<_>>>()
        else {
            continue; // unreachable on tier-1 input
        };
        let loops: Vec<FaceLoop<'_, T>> = flat
            .iter()
            .zip(&corners)
            .map(|((edges, _), corners)| FaceLoop { edges, corners })
            .collect();
        let Ok(cycles) = crate::surface_boundary::surface_cycles(body, face_key) else {
            // A rotation that does not close: tier 1 refuses it, and a
            // sheet's apex is not shown clear of it.
            sheet_unshown(face_key, &mut errors);
            continue;
        };
        let every: Vec<usize> = (0..cycles.len()).collect();
        // A sheet's apex no door places is read by the walk of each
        // surface cycle's chart image through the sheet's chart.
        let walked = || -> Option<Vec<Vec<geom_brep::LoopEdge<T>>>> {
            cycles
                .iter()
                .map(|cycle| {
                    let image = crate::surface_boundary::chart_image(body, cycle)?;
                    crate::props::run_edges(body, &image.half_edges).ok()
                })
                .collect()
        };
        let sense = body
            .faces
            .get(face_key)
            .is_some_and(|f| f.sense.same_sense());
        for (point, x) in points {
            let face = face_key;
            let sheet_apex = matches!(
                point,
                geom_brep::chart_singularity::Singularity::SheetApexUp
                    | geom_brep::chart_singularity::Singularity::SheetApexDown
            );
            match place_on_boundary(&loops, x, band) {
                Ok(Some(Lies::InsideEdge { r#loop, edge, .. })) => {
                    let Some(he) = body.half_edges.get(flat[r#loop].1[edge]) else {
                        continue; // unreachable: the flattening resolved it
                    };
                    errors.push(ValidationError::ChartSingularityNotAVertex {
                        face,
                        point,
                        lies: SingularityLies::InsideEdge { edge: he.edge },
                    });
                }
                Ok(Some(Lies::AtVertex { r#loop, edge })) => {
                    if let Some(he) = body.half_edges.get(flat[r#loop].1[edge]) {
                        facts.keep_singular(face, he.start);
                    }
                }
                Ok(Some(_)) => {}
                Ok(None) => match crate::one_region::door_side(body, face, &every, x, band) {
                    Ok(Some(true)) => {
                        errors.push(ValidationError::ChartSingularityNotAVertex {
                            face,
                            point,
                            lies: SingularityLies::Interior,
                        });
                    }
                    // Outside. Or unplaced: a face no door reads, no path
                    // settled, or the door's own boundary reading placing
                    // the point within the zero band of an arc. That last
                    // is the distance `place_on_boundary` read off the
                    // boundary first, past the band's far edge, so it is
                    // reachable only through the two readings' rounding,
                    // which the band's gap is far wider than.
                    Ok(None) if sheet_apex => {
                        use geom_brep::chart_singularity::{Unread, holds};
                        let read = walked().map(|images| {
                            let loops: Vec<&[_]> = images.iter().map(Vec::as_slice).collect();
                            holds(
                                surface,
                                &loops,
                                geom_brep::FaceSense::of_same_sense(sense),
                                point,
                                band,
                            )
                        });
                        match read {
                            Some(Ok(false)) => {}
                            Some(Ok(true)) => {
                                errors.push(ValidationError::ChartSingularityNotAVertex {
                                    face,
                                    point,
                                    lies: SingularityLies::Interior,
                                });
                            }
                            Some(Err(Unread::Side {
                                why: SideUnread::Banded(diag),
                                ..
                            })) => {
                                errors.push(ValidationError::ChartSingularityUndecided {
                                    face,
                                    point,
                                    reading: Undecided::Side(SideUnread::Banded(diag)),
                                });
                            }
                            Some(Err(_)) | None => {
                                errors.push(ValidationError::SheetApexReached { face, point });
                            }
                        }
                    }
                    // A spline net's collapsed side the face's door does
                    // not place: no reading through a spline chart states
                    // its side yet.
                    Ok(None)
                        if matches!(point, geom_brep::chart_singularity::Singularity::Side(_)) =>
                    {
                        errors.push(ValidationError::ChartSingularityUndecided {
                            face,
                            point,
                            reading: Undecided::SplineSide,
                        });
                    }
                    Ok(Some(false) | None) => {}
                    // The door's boundary reading in band is the same
                    // distance, so it carries the boundary's ending; any
                    // other reading in band is the side's.
                    Err(diag) => {
                        let reading = if diag.predicate.is_some_and(|p| {
                            p.starts_with("curve_carrier_") || p.starts_with("curve_pair_span_")
                        }) {
                            Undecided::Boundary(diag)
                        } else {
                            Undecided::Side(SideUnread::Banded(diag))
                        };
                        errors.push(ValidationError::ChartSingularityUndecided {
                            face,
                            point,
                            reading,
                        });
                    }
                },
                // A reading in band is undecided, and so is a point within
                // the band of every point of a circle edge (its vertices
                // off the circle, which the edge's certification refuses
                // too). Any other refusal (an edge on a sampled carrier, a
                // loop the placement cannot read) exempts a pole, and
                // leaves a sheet's apex not shown clear.
                Err(why) => match Undecided::of(&why) {
                    Some(reading) => {
                        errors.push(ValidationError::ChartSingularityUndecided {
                            face,
                            point,
                            reading,
                        });
                    }
                    None if sheet_apex => {
                        errors.push(ValidationError::SheetApexReached { face, point });
                    }
                    None => {}
                },
            }
        }
    }

    // ------------------------------------------------------------------
    // Tier 3, check 7: the +V global orientation invariant (M2 PR 7).
    // Exact-B-rep signed volume, classified through the dimensionally
    // honest margin V / A_total — a *length*: the mean boundary
    // displacement the volume defect corresponds to (raw ε against a
    // volume in m³ would be dimensionally wrong; the total surface
    // area is the lever arm, since displacing the whole boundary
    // inward by ε changes V by ≈ ε·A). Definitely negative ⇒
    // orientation corruption. `Zero` and escalated margins are exempt
    // (the PR 4 posture: ε-tightening can escalate but never flips a
    // valid body to invalid — this check is an orientation probe, not
    // a thinness gate; V is monotone in the margin, so a genuinely
    // positive volume never classifies `Negative` under a tighter ε).
    // Gated on a clean report: on a geometrically corrupt body the
    // volume is meaningless cascade noise (same discipline as the
    // tier-2 gate above). `validate_geometric` states that gate as its
    // own composition instead — the `?` between its two halves — and
    // therefore gates on checks 8 and 9 too; here the gate is still the
    // `if`, because these callers run the whole battery in one pass.
    //
    // S10: the sense handling is INHERITED, not repeated here.
    // `crate::props` owns it and applies `Face::sense` at exactly
    // one site (the rimless sphere band, the sole flux sign no
    // boundary traversal encodes); every other term of the flux is
    // derived from the stored loop windings and is therefore
    // sense-invariant by derivation. Multiplying anything at this call
    // site would double-count. Note the consequence, which is why
    // check 6 exists (both arms): a lone `sense` flip changes no
    // winding, so the volume this check reads is BLIND to it — check 7
    // cannot detect an inside-out planar OR rim-bearing curved face
    // and does not claim to; its one sense-visible catch is the
    // rimless sphere band (the s_f the bit supplies), which is exactly
    // the face whose own loop encodes no side for the check-6 curved
    // arm.
    // ------------------------------------------------------------------
    if errors.is_empty() {
        // The DERIVATION and the DECISION, once each and per solid, and
        // the object they were made on kept for the caller that asked
        // for it — the same function `validate_geometric` makes check 7
        // through, so the two tiers cannot disagree on it at one lane.
        if let PlusVCheck::Through(quad) = plus_v {
            match plus_v_by_sign(body, band, tol, quad, outward_volume!()) {
                Ok(derived) => certificate = Some(derived),
                Err(verdicts) => errors.extend(verdicts),
            }
        }
    }

    // ------------------------------------------------------------------
    // Tier 3, check 8 (M5 PR 6, C4): the stored pcurve caches — the
    // certificate must be PRESENT on every half-edge of a minting
    // chart's face, the certification must REPLAY at rest where the
    // scalar certifies (a row's own certificate read only where its
    // support compares the same, derived everywhere else; a dual runs no
    // stored row's replay, `geom_core::Real::certified`), and domain
    // validity (trim containment + the
    // loop's one-branch continuity) must hold. Bodies carrying no
    // stored pcurves — every all-planar body — contribute nothing.
    // The gating runs ONE way, and both directions are worth saying.
    // This check is not gated on the volume one: a pcurve defect is
    // local evidence about a specific half-edge, not cascade noise, so
    // it is reported whatever check 7 concluded. The volume check IS
    // gated on this one at `validate_geometric`, whose composition
    // reaches check 7 only when the whole structural battery came back
    // clean — the reason being check 7's own: a volume read off a body
    // whose stored pcurves do not re-certify is a number derived from
    // geometry the pass has just refused to vouch for. In the two
    // passes that run the battery in one call the older, narrower gate
    // stands (checks 1-6 only), because they answer with one vector
    // rather than a composition.
    // ------------------------------------------------------------------
    //
    // The same joints read tier 3's wrap-tip rule (`[topology.tiers]`,
    // chart singularities as vertices): every wrap edge's tip lies on its
    // face's chart singularity, read by the incidence the joint's turn
    // is decided by (`crate::pcurves::pcurve_pass`).
    let pass = crate::pcurves::pcurve_pass(body, band);
    for finding in pass.findings {
        errors.push(ValidationError::Pcurve { finding });
    }
    for crate::pcurves::TipOff {
        face,
        edge,
        tip,
        reading,
    } in pass.tips
    {
        use crate::pcurves::TipReading;
        errors.push(match reading {
            TipReading::Off => ValidationError::WrapTipOffChartSingularity { face, edge, tip },
            TipReading::NoSingularSet => {
                ValidationError::WrapTipWithoutChartSingularity { face, edge, tip }
            }
            TipReading::Undecided(cause) => ValidationError::WrapTipUndecided {
                face,
                edge,
                tip,
                cause,
            },
        });
    }

    // ------------------------------------------------------------------
    // Tier 3, check 9: ring-vs-outer disjointness, then NESTING, then
    // ring-vs-ring disjointness and nesting, and the corners at a pinch.
    // A ring is the statement "this face's region has a hole strictly
    // inside it", and that statement has two halves. A ring that
    // stands on the outer loop — sharing a vertex position with it,
    // running along one of its edges, or crossing or touching it at a
    // point — is not a trim of any region; that is the DISJOINTNESS
    // half, the arms of `ring_outer_contact`. A ring that is cleanly
    // disjoint from the outer loop but lies OUTSIDE it is not a hole
    // either; that is the NESTING half, `ring_nesting`, and it runs on
    // the pairs the contact arms cleared. Nothing else in this
    // battery sees either half; `check_9_refuses_a_ring_that_lies_outside_its_outer_loop`
    // asserts that of checks 6 and 7 rather than arguing it here. It
    // is the CDT downstream that discovers the body is not
    // triangulable, which is a consumer reporting a producer's bug.
    //
    // Compared by POSITION, not by key: the shape this exists to catch
    // is minted by a surgery that copies a boundary and re-labels the
    // copy as a ring, so the copy carries fresh vertex and edge keys
    // standing on the original's geometry. Not gated on the volume
    // check — a loop contact is local evidence about one face — while
    // the volume check IS gated on this one at `validate_geometric`,
    // for the reason check 8 above states in full.
    //
    // **What the five arms match, and WHAT THEY DO NOT** (D4 honesty —
    // an unstated blind spot is an unverified claim). Five arms,
    // reporting six `RingContact` shapes (arm 2 names which loop's
    // vertex it found). Matched: vertex-on-vertex (arm 1,
    // kind-agnostic, positions only); a vertex of EITHER loop on the
    // interior of an edge of the other (arm 2, both directions, the
    // locus and the trim decided together on a line and an arc alike);
    // edge-along-edge (arm 3), on `Line` and `Circle` carriers; and,
    // on a PLANAR face, the two loops crossing or touching at a point
    // that is a vertex of neither — a transversal crossing or a
    // one-point tangency (circle-circle internal or external,
    // line-circle). That last shape has two arms: two WHOLE circles
    // (arm 4, both loops read by `loop_circle`) are decided
    // exactly by the centre distance against the radii's sum and
    // difference, with no trim to test; every other pair of `Line` and
    // `Circle` edges (arm 5) has its carriers' meeting points computed
    // in closed form and each tested against both edges' trims
    // (`window`: a line's span; an arc's distances to its ends and
    // apexes, never an angle, which compresses near an end). Every
    // margin escalates typed rather than reading as "disjoint", and
    // only where no gate has already cleared the pair.
    //
    // NOT matched, enumerated rather than gestured at:
    //
    // - **`Ellipse`, `Spiric` and NURBS carriers** in arms 2, 3 and
    //   5: `locus_gap` has no inversion for them and arm 5 no closed
    //   meeting point, so a contact carried by one is skipped. Arm 1
    //   still covers their endpoints.
    // - **A face on a non-planar surface** in arms 4 and 5: there is
    //   no plane to meet in. Arms 1-3 still run there. Both silences
    //   are one row
    //   (`work/restfront/check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges.md`).
    //
    // The residue is a floor, not a ceiling: what it costs is that a
    // body carrying one of those shapes validates. The shapes this
    // check exists for — a surgery re-labelling a copied boundary as a
    // ring — are all in the matched set. The shell verb's own door
    // refuses a new ring meeting its host's outer loop ahead of this
    // check, but not one meeting a ring the host already holds
    // (`work/shell/shell-glue-precondition-skips-the-hosts-existing-rings.md`).
    //
    // **The nesting half**, its instrument and ITS residue, in the
    // same honesty. The question is, for each vertex of the ring: is
    // that point inside the region the outer loop bounds? A
    // definitely-outside vertex is the witness the report names. One
    // instrument answers it, and it is not minted here:
    // [`crate::contain::loop_placement`], the face door's (`contfp`)
    // boundary pass and in-plane parity walk on the outer loop alone,
    // which read each edge on its own carrier — a line as its segment, a
    // circle or ellipse arc on its conic inside its window — so its
    // region IS the loop's region on every outer loop of lines, arcs, or
    // both, at any vertex count: the polygon, the one circle's disc, the
    // slot, the D-shaped cap whose arc bows past the chord its vertices
    // span, the half-disc whose vertices are two. Its boundary rows are
    // the face door's `bool_contact_*`, and its walk's are the walk's own
    // (`point_in_loop_*` on a loop of lines, `point_in_arc_loop_*` on an
    // arc-bearing one), pooled with `contfp` and `solid_contain`'s
    // in-face walk.
    //
    // The queries are the ring's VERTICES, exact whatever curve joins
    // them, so an arc-bearing RING is decided as readily as a
    // polygonal one — on the PREMISE that the two loops do not cross,
    // which the contact arms CHECK wherever every edge of both loops
    // is a `Line` or a `Circle`, and which is assumed on the carriers
    // they are silent on; `ring_side`'s doc is the premise's one
    // home, and says which part of it is checked on an `Ellipse`-
    // bearing loop. The queries lie in the face's plane because check
    // 5 above certifies that they do (the boundary's incidence read),
    // which is the walk's stated precondition.
    //
    // **What gates the arm is the face's SURFACE**, and nothing about
    // its outer loop: a face on a non-planar surface is silent — no
    // plane for the walk to run in — and every planar face is walked.
    // Where the walk cannot cross an edge it refuses rather than
    // answering: an outer loop carrying a NURBS edge is read only along
    // rays that definitely miss a ball holding that edge, a `Spiric`
    // edge only along rays whose crossings of it its pieces settle, and
    // a vertex from which no ray does is the walk's typed
    // `Uncrossable`. A ring the walk placed at no vertex is then
    // `RingNestingUndecided` — never `Outside`, which would answer
    // from an instrument whose region may not be the loop's, and never
    // nested, which would pass what the check could not read.
    //
    // Every vertex of the ring is read, so a ring that crosses its
    // outer loop with a vertex on each side is `RingOutsideOuter` at the
    // outside one, and one on the outer loop at every vertex is
    // `RingMeetsOuter` at the edge the walk placed it on. One shape
    // inside the gate the arm still does not catch, enumerated rather
    // than gestured at: **a ring that CROSSES its outer loop along an
    // `Ellipse`, `Spiric` or NURBS edge with no vertex outside**, an
    // edge bowing out between inside vertices — the premise above,
    // failing where the contact arms cannot see it. Every crossing
    // between `Line` and `Circle` edges is the contact half's
    // `RingMeetsOuter` before this arm runs.
    //
    // Order, and why it is that order: the nesting arm runs only on a
    // pair the contact arms cleared. A ring that MEETS its outer loop
    // is already reported by name and by shape, and asking a
    // containment question about a point on the boundary would add a
    // second, vaguer report of the same defect.
    //
    // **Two rings, and one loop against itself.** A pinch is one
    // vertex per cone (Ev, PR 4057), so no face's boundary crosses
    // between cones there: a figure-eight hole is one ring through two
    // vertices on one point key, never two rings touching. So the
    // contact arms run over every pair of rings too (`RingMeetsRing`,
    // `RingPairContactEscalated`), with the same residue, and on every
    // pair they clear on a planar face the nesting arm asks whether
    // either ring lies inside the other (`ring_pair_nesting`:
    // `RingInsideRing`, `RingPairNestingUndecided`), with the same
    // instrument, premise and residue as against the outer loop. A
    // lone-vertex ring is the point it stands at: it is read against
    // another ring's edges and region, and against another lone vertex
    // by position (`lone_rings_contact`). One residue is the walk's: a
    // ring that is one whole-turn circle on one vertex (what the Euler
    // doors' `mef` along a circle mints) is a loop it refuses
    // (`LoopUnreadable`), so a pair whose boxes meet that no vertex places
    // definitely refuses `RingPairNestingUndecided`, valid or not, as a
    // ring inside such an outer loop refuses `RingNestingUndecided`.
    // And where one loop
    // passes a point key at two or more corners, each corner must be a
    // slice of the face: its wedge holds none of that loop's other
    // edges at the point (`pinch_corner_errors`, which states its
    // residue). Two DIFFERENT loops at one point are the contact arms'
    // `Vertex` shape already, so the corner arm reads each loop alone.
    // ------------------------------------------------------------------
    // Tier 3, the tied vertex (`crate::tied_vertex`, which states what
    // it reads and what it does not): every two sides leaving a vertex
    // along one ray are decided apart one order down and kept, or
    // refused. Before the corner arm, which reads the order of two tied
    // sides at one vertex from the ties kept here (`ray_pair`).
    // ------------------------------------------------------------------
    crate::tied_vertex::tied_vertex_errors(body, band, facts, handed, &mut errors);
    for (face_key, face) in body.faces.iter() {
        let plane = plane_gate(body, face.surface);
        let normal = plane.map(|p| p.axis());
        for &ring in &face.rings {
            match ring_outer_contact_about_as(body, face.outer, ring, normal, band) {
                RingOuterVerdict::Disjoint => {
                    let Some(plane) = plane else {
                        continue; // the nesting residue, enumerated above
                    };
                    match ring_nesting(body, face.outer, ring, plane, band) {
                        RingNestingVerdict::FaceSide => {}
                        RingNestingVerdict::OffFaceSide { ring_vertex } => {
                            errors.push(ValidationError::RingOutsideOuter {
                                face: face_key,
                                ring,
                                ring_vertex,
                            });
                        }
                        RingNestingVerdict::OnLoop(contact) => {
                            errors.push(ValidationError::RingMeetsOuter {
                                face: face_key,
                                ring,
                                contact,
                            });
                        }
                        RingNestingVerdict::Undecided(source) => {
                            errors.push(ValidationError::RingNestingUndecided {
                                face: face_key,
                                ring,
                                source,
                            });
                        }
                    }
                }
                RingOuterVerdict::Contact(contact) => {
                    errors.push(ValidationError::RingMeetsOuter {
                        face: face_key,
                        ring,
                        contact,
                    });
                }
                RingOuterVerdict::Escalated(source) => {
                    errors.push(ValidationError::RingContactEscalated {
                        face: face_key,
                        ring,
                        source,
                    });
                }
            }
        }
        for (i, j) in ring_pairs(body, &face.rings, band) {
            // A lone vertex has no edge for the arms to read, so it is
            // the `ring` read against `other`'s edges.
            let (ring, other) = match (face.rings[i], face.rings[j]) {
                (ring, other) if lone_vertex(body, other).is_some() => (other, ring),
                pair => pair,
            };
            let contact = if lone_vertex(body, other).is_some() {
                lone_rings_contact(body, ring, other, band)
            } else {
                ring_outer_contact_about_as(body, other, ring, normal, band)
            };
            match contact {
                RingOuterVerdict::Disjoint => {
                    if let Some(plane) = plane {
                        errors.extend(ring_pair_nesting(body, face_key, ring, other, plane, band));
                    }
                }
                RingOuterVerdict::Contact(contact) => {
                    errors.push(ValidationError::RingMeetsRing {
                        face: face_key,
                        ring,
                        other,
                        contact: RingPairContact::of(contact),
                    });
                }
                RingOuterVerdict::Escalated(source) => {
                    errors.push(ValidationError::RingPairContactEscalated {
                        face: face_key,
                        ring,
                        other,
                        source,
                    });
                }
            }
        }
        pinch_corner_errors(body, face_key, facts, band, &mut errors);
    }

    // ------------------------------------------------------------------
    // Tier 3, check 9's arm off the plane: one region per face. Each
    // surface cycle of a curved face lies on the face's side of every
    // other, read by the face's point-in-face door cut to that cycle
    // (`crate::one_region`, which states the cuts, the readings and the
    // exemptions), past the faces check 6 refused for their orientation
    // (`orientation_refused`). On a plane the nesting arm above is that
    // statement's reading.
    // ------------------------------------------------------------------
    let inverted: Vec<FaceKey> = orientation_refused(&errors).collect();
    errors.extend(crate::one_region::region_errors(body, band, &inverted));

    // ------------------------------------------------------------------
    // Tier 3, check 10: a solid's shells bound winding 0 or 1
    // everywhere (`shell_winding_errors` carries the invariant, the
    // one-witness argument and the silences). Gated on the whole
    // battery coming back clean, for check 7's reason: a winding read
    // off a body the battery has refused is cascade noise. Each
    // shell's role is its own sign through the lane check 7 was made
    // through (`shell_winding_errors`) — so a door that makes no
    // check 7 reads no role, and this check is silent there rather
    // than made on a sign it did not derive.
    // ------------------------------------------------------------------
    if errors.is_empty()
        && let PlusVCheck::Through(quad) = plus_v
    {
        errors.extend(shell_winding_errors(body, band, tol, quad));
    }

    // ------------------------------------------------------------------
    // Tier 3, check 11: no joinable vertex at rest (`docs/DESIGN.md`,
    // maximal edges; Ev's PR 4251 ruling). Read by the join's own
    // predicate, so the check and the finishers' join cannot disagree
    // on which vertex is joinable. Tier 2 and construction state are
    // untouched: a merge's own output holds joinable vertices by
    // design, and the join that follows it is what takes them. A
    // reading in the sliver band refuses too, with the tighten-ε
    // recourse — the size is finer than the run.
    // ------------------------------------------------------------------
    errors.extend(joinable_at_rest_errors(body, band));

    // ------------------------------------------------------------------
    // Tier 3, check 12: no mergeable face pair at rest (`docs/DESIGN.md`,
    // maximal faces; Ev's PR 7891 ruling): exactly what the merge leaves.
    // Read by the merge's own test over its own enumeration, and a curved
    // pair by the merge itself on a copy, so the check and the merge
    // cannot disagree on which pair is one face. A refused reading
    // refuses too.
    // ------------------------------------------------------------------
    errors.extend(mergeable_at_rest_errors(body, band, tol));

    (errors, certificate)
}

/// Check 12's undecided subject.
const MERGE_SUBJECT: &str = "whether two faces either side of an edge are one face";

/// Check 12's geometry lever.
const MERGE_LEVER: &str = "move one face onto its neighbour's surface or clearly off it";

/// Tier 3's check 12 on its own: a [`ValidationError::MergeableFacesAtRest`]
/// for every pair the merge glues, and a
/// [`ValidationError::MergeUndecidedAtRest`] for every one it cannot
/// read, in edge-arena order ([`crate::merge_faces::unmerged_pairs`]).
pub(crate) fn mergeable_at_rest_errors<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    band: Band,
    tol: Tol,
) -> Vec<ValidationError> {
    crate::merge_faces::unmerged_pairs(body, band, tol)
        .into_iter()
        .map(|pair| match pair.refusal() {
            None => ValidationError::MergeableFacesAtRest {
                edge: pair.edge,
                faces: pair.faces,
            },
            Some(refusal) => ValidationError::MergeUndecidedAtRest {
                edge: pair.edge,
                refusal: Box::new(refusal),
            },
        })
        .collect()
}

/// Tier 3's check 11 on its own: a [`ValidationError::JoinableVertexAtRest`]
/// for every vertex the join's predicate takes, and a
/// [`ValidationError::JoinUndecidedAtRest`] for every one it reads in
/// `band`, in vertex-arena order. Answers at every scalar the join
/// reads at, so the dual result gate asks it too.
pub(crate) fn joinable_at_rest_errors<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> Vec<ValidationError> {
    crate::boolean::joinable_at_rest(body, band)
        .into_iter()
        .map(|reading| match reading {
            Ok(vertex) => ValidationError::JoinableVertexAtRest { vertex },
            Err(undecided) => ValidationError::JoinUndecidedAtRest { undecided },
        })
        .collect()
}

/// [`ring_pairs`]' query.
const RING_PAIRS: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "validate_ring_pairs",
    "the rings whose boxes meet a ring's",
);

/// The pairs `(i, j)`, `j < i`, of `rings` whose padded certified
/// boxes meet, ascending in `i` and then `j`: the order a loop over
/// every pair reads them in, less the pairs the boxes clear (D9).
///
/// A ring's box is the hull of its edges' boxes
/// ([`crate::boxes::edge_box`]: a superset of each edge's
/// locus, the poison box where an edge has none), padded by the
/// sweep's own pad, `escalate + 2·zero`. A pair is cleared only when
/// the two boxes are strictly disjoint on some axis, so the rings are
/// more than twice that apart. Every contact the arms report needs the
/// two within `zero`, and every escalation about the pair's own
/// interface within `escalate`, so no finding is reachable on a cleared
/// pair. What a cleared pair could still have drawn is an escalation
/// about the infinite CARRIERS of two far edges (arms 2 and 3 meter a
/// vertex's gap to an edge's line or circle before its trim); the boxes
/// answer the question the check asks, whether the RINGS meet, with a
/// definite no. The census's filter prunes on the same terms
/// (`census.rs`'s `Trees`). A poison box clears nothing, and a
/// lone-vertex ring's box is its point's, padded.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: check 9's broad phase over a face's
// rings (argued beside topo::census in geom-core real.rs)
fn ring_pairs<T: Decide + geom_core::Bounds>(
    body: &Body<T>,
    rings: &[LoopKey],
    band: Band,
) -> Vec<(usize, usize)> {
    if rings.len() < 2 {
        return Vec::new();
    }
    let pad = crate::boxes::sweep_pad(band);
    let (index, boxes): (Vec<usize>, Vec<bvh::Aabb>) = rings
        .iter()
        .enumerate()
        .filter_map(|(i, &ring)| {
            let ring_box = match loop_cycle_of(body, ring) {
                // cover-reader: prunes — two rings of one face whose hulled edge boxes clear are never handed to the contact arms: a bigger box costs a pair the exact arms
                Some(cycle) => cycle
                    .iter()
                    .filter_map(|&he| body.half_edges.get(he))
                    .map(|h| crate::boxes::edge_box(body, h.edge, pad))
                    .reduce(|a, b| a.hull(&b))?,
                None => crate::boxes::centred_box(
                    vertex_point(body, lone_vertex(body, ring)?)?,
                    T::zero(),
                    pad,
                ),
            };
            Some((i, ring_box))
        })
        .unzip();
    let tree = bvh::Bvh::build(&boxes);
    let mut pairs = Vec::new();
    for (k, ring_box) in boxes.iter().enumerate() {
        for m in tree.overlapping(RING_PAIRS, ring_box) {
            if m < k {
                pairs.push((index[k], index[m]));
            }
        }
    }
    pairs
}

/// **Check 9's nesting half for two rings of one face**, a pair the
/// contact arms cleared: each ring read against the other's region
/// ([`ring_side`]), where the other has one (a lone vertex bounds
/// none). A face covers neither ring's region, so a vertex of either
/// placed inside the other is [`ValidationError::RingInsideRing`],
/// whether the ring lies inside or crosses. A definite reading of
/// either is reported over the other's refusal, so the second is read
/// unless the first is definite.
fn ring_pair_nesting<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    ring: LoopKey,
    other: LoopKey,
    plane: geom::Frame<T>,
    band: Band,
) -> Option<ValidationError> {
    let mut undecided = None;
    for (ring, other) in [(ring, other), (other, ring)] {
        if lone_vertex(body, other).is_some() {
            continue;
        }
        match ring_side(body, other, ring, Bounding::Ring, plane, band) {
            RingNestingVerdict::FaceSide => {}
            RingNestingVerdict::OffFaceSide { ring_vertex } => {
                return Some(ValidationError::RingInsideRing {
                    face,
                    ring,
                    other,
                    ring_vertex,
                });
            }
            // Every vertex on `other` where the contact arms cleared the
            // pair: an edge they are silent on
            // (`work/restfront/check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges.md`).
            RingNestingVerdict::OnLoop(contact) => {
                return Some(ValidationError::RingMeetsRing {
                    face,
                    ring,
                    other,
                    contact: RingPairContact::of(contact),
                });
            }
            RingNestingVerdict::Undecided(source) => {
                undecided = undecided.or(Some(ValidationError::RingPairNestingUndecided {
                    face,
                    ring,
                    other,
                    source,
                }));
            }
        }
    }
    undecided
}

/// The vertex a lone-vertex loop stands at; `None` for a cycle, or a
/// loop that does not resolve.
fn lone_vertex<T: Real>(body: &Body<T>, r#loop: LoopKey) -> Option<VertexKey> {
    match body.loops.get(r#loop)?.boundary {
        LoopBoundary::Empty { vertex } => Some(vertex),
        LoopBoundary::Cycle { .. } => None,
    }
}

/// Check 9's contact arms for two lone-vertex rings of one face: arm 1
/// of [`ring_outer_contact_about_as`], the one arm that reads no edge.
/// They meet where their points coincide.
fn lone_rings_contact<T: geom::StoresFoot>(
    body: &Body<T>,
    ring: LoopKey,
    other: LoopKey,
    band: Band,
) -> RingOuterVerdict {
    let points = |r| lone_vertex(body, r).and_then(|v| Some((v, vertex_point(body, v)?)));
    let (Some((ring_vertex, rp)), Some((outer_vertex, op))) = (points(ring), points(other)) else {
        return RingOuterVerdict::Disjoint;
    };
    match decide("ring_outer_vertex_gap", Margin::of((rp - op).norm()), band) {
        Ok(Sign::Zero) => RingOuterVerdict::Contact(RingContact::Vertex {
            ring_vertex,
            outer_vertex,
        }),
        Ok(Sign::Positive | Sign::Negative) => RingOuterVerdict::Disjoint,
        Err(source) => RingOuterVerdict::Escalated(source),
    }
}

/// **The faces check 6 refused for their orientation**
/// (`LoopRoleInverted`, `CurvedSenseInverted`), in report order: a face
/// whose loops or sense say its region is the other side, which a reading
/// of its region would refuse again under another name. Pinch corners and
/// the region arm read past them.
fn orientation_refused(errors: &[ValidationError]) -> impl Iterator<Item = FaceKey> + '_ {
    errors.iter().filter_map(|e| match e {
        ValidationError::LoopRoleInverted { face, .. }
        | ValidationError::CurvedSenseInverted { face } => Some(*face),
        _ => None,
    })
}

/// Check 9's corner half on one face: where one of its loops passes a
/// point key at two or more corners, each corner's wedge
/// ([`wedge_holds_tied`]) holds none of that loop's other sides at the
/// point. Two LOOPS meeting at a point are the contact arms'; this
/// reads one loop against itself. One refusal per point: the first
/// corner, in the loop's order, found holding a side.
///
/// A side is a half-edge leaving the point, so a closed edge through
/// the point brings two sides, one at each end, and each is read. A
/// side that is one of the corner's own two half-edges is skipped: it
/// is that corner's bound, which a seam puts in another corner too
/// (its edge used both ways in one loop).
///
/// The wedge is read about the outward normal the face's stored sense
/// gives. A face check 6 has refused (`LoopRoleInverted`,
/// `CurvedSenseInverted`) is not read: its corners would be the
/// complements of its true ones, and an inside-out face would report
/// its inversion a second time as a crossing.
///
/// The wedge is read in the tangent plane at the point, about the
/// face's outward normal there ([`crate::face_normal::face_outward_normal_at`]),
/// so a curved face is read as a planar one wherever its chart is
/// regular: a corner of a smooth face is, to first order, a corner of
/// its tangent plane. Two of the three sides that leave one vertex
/// along one ray, a cusp corner's own two among them, are ordered one
/// order down about that normal from the tie tier 3 kept ([`TieReads::ray_pair`]);
/// a pair whose tie tier 3 refused is not read again; two straight sides
/// that coincide, and two tied sides at two vertices of one point, are
/// read at first order, which escalates in band. Silent, the residue:
/// - a face whose normal that door does not give: a cone at its apex,
///   which has none, and a NURBS or `Approx` face; a point off the
///   chart is check 3's, and a torus outside the ring convention check
///   1's;
/// - a side on a NURBS edge, which has no departure read here.
///
/// Corners are grouped by point key ([`crate::loop_points`]), so a loop
/// passing one place at two keys within band is not read here either.
/// Where that loop's two surface cycles cross, on a face tier 3's
/// one-region reading takes, a vertex of one placed off the face's side
/// of the other is `CycleOffFaceSide` ([`crate::one_region`], which reads
/// every vertex).
fn pinch_corner_errors<T: Decide>(
    body: &Body<T>,
    face_key: FaceKey,
    facts: &crate::Tier3Facts<T>,
    band: Band,
    errors: &mut Vec<ValidationError>,
) {
    if orientation_refused(errors).any(|face| face == face_key) {
        return;
    }
    let refused: Vec<(VertexKey, [EdgeKey; 2])> = errors
        .iter()
        .filter_map(|e| match e {
            ValidationError::TiedVertexUnread { vertex, edges, .. } => Some((*vertex, *edges)),
            _ => None,
        })
        .collect();
    let ties = TieReads {
        body,
        facts,
        refused: &refused,
    };
    for (lp, _) in body.proven_face(face_key).cycle_loops() {
        let corners = crate::loop_points::loop_corners(lp);
        for group in corners.groups() {
            if let Err(error) =
                pinch_corners_at(&ties, face_key, corners.cycle(), group.corners(), band)
            {
                errors.push(error);
            }
        }
    }
}

/// One corner side: the half-edge leaving the point, its edge, and
/// how it leaves there.
pub(crate) type CornerSide<T> = (HalfEdgeKey, EdgeKey, Option<Leaving<T>>);

pub(crate) use crate::star::corner::Leaving;

/// One corner of a loop at a point: its vertex, and its leaving and
/// arriving sides as departures from the point.
pub(crate) type PointCorner<T> = (VertexKey, [CornerSide<T>; 2]);

/// **Check 9's corners**: the corners of `cycle` at the indices `at`,
/// the arriving side of each the mate of the half-edge before. A corner
/// a key of which no longer resolves is left out.
pub(crate) fn point_corners<T: Decide>(
    body: &Body<T>,
    cycle: &[HalfEdgeKey],
    at: &[usize],
) -> Vec<PointCorner<T>> {
    let n = cycle.len();
    at.iter()
        .filter_map(|&i| {
            let he = cycle[i];
            let prev = mate(body, cycle[(i + n - 1) % n])?;
            let vertex = body.half_edges.get(he)?.start;
            Some((vertex, [side(body, he)?, side(body, prev)?]))
        })
        .collect()
}

/// **The normal check 9 reads a corner's wedge about**: `face_key`'s
/// outward normal at `vertex`'s point
/// ([`crate::face_normal::face_outward_normal_at`]); `None` where that
/// door gives none there (`pinch_corner_errors`' residue), a vertex the
/// door reads off the face's surface among them: that is check 3's
/// finding, and a caller that needs the normal refuses its absence
/// (`splitting::section_cones`). A torus off its convention, which
/// check 1 refuses, reads `None` here too; at a dual, see
/// [`crate::Replay`]'s "A tier-3 premise at a dual".
///
/// # Errors
///
/// The reading's escalation.
pub(crate) fn corner_normal<T: Decide>(
    body: &Body<T>,
    face_key: FaceKey,
    vertex: VertexKey,
    band: Band,
) -> Result<Option<geom_core::Vec3<T>>, Indeterminate> {
    let Some(p) = vertex_point(body, vertex) else {
        return Ok(None);
    };
    match crate::face_normal::face_outward_normal_at(body, face_key, p, band) {
        Ok(Some(nrm)) => Ok(Some(nrm.vec())),
        Err(crate::face_normal::NormalAtError::Escalated { diag, .. }) => Err(diag),
        Ok(None) | Err(_) => Ok(None),
    }
}

/// [`pinch_corner_errors`] at one point key, whose corners are the
/// half-edges of `cycle` at the indices `group` carries: the first
/// corner found holding another side, or whose reading escalated.
fn pinch_corners_at<T: Decide>(
    ties: &TieReads<'_, T>,
    face_key: FaceKey,
    cycle: &[HalfEdgeKey],
    group: &[usize],
    band: Band,
) -> Result<(), ValidationError> {
    let body = ties.body;
    let corners = point_corners(body, cycle, group);
    // Every (corner, other side) pair to read. A side that IS one of
    // the corner's own two half-edges is skipped: it lies on the
    // corner's bound, where a seam's two uses of one edge put it.
    let mut pairs = Vec::new();
    for (k, &(vertex, [(out_he, _, a), (in_he, _, b)])) in corners.iter().enumerate() {
        for (j, (_, sides)) in corners.iter().enumerate() {
            for &(he, edge, d) in sides {
                if j == k || he == out_he || he == in_he {
                    continue;
                }
                if let (Some(a), Some(b), Some(d)) = (a, b, d) {
                    pairs.push((vertex, a, b, edge, d, [out_he, in_he, he]));
                }
            }
        }
    }
    let Some(&(first, ..)) = pairs.first() else {
        return Ok(());
    };
    // No normal here: the residue (`pinch_corner_errors`).
    let Some(nrm) = corner_normal(body, face_key, first, band).map_err(|source| {
        ValidationError::PinchCornerEscalated {
            face: face_key,
            vertex: first,
            source,
        }
    })?
    else {
        return Ok(());
    };
    let order = |x, y| ties.ray_pair(nrm, x, y, band);
    for (vertex, a, b, edge, d, [out_he, in_he, he]) in pairs {
        let escalated = |source| ValidationError::PinchCornerEscalated {
            face: face_key,
            vertex,
            source,
        };
        let tied = TiedPairs {
            turn: order(out_he, in_he).map_err(escalated)?,
            after: order(out_he, he).map_err(escalated)?,
            before: order(he, in_he).map_err(escalated)?,
        };
        // A tie tier 3 refused is that refusal's: not read again here.
        if [tied.turn, tied.after, tied.before].contains(&RayPair::Refused) {
            continue;
        }
        let side = |l: &Leaving<T>| WedgeSide::of(l);
        if wedge_holds_tied(&PINCH_CORNER, nrm, side(&a), side(&b), side(&d), tied, band)
            .map_err(escalated)?
        {
            return Err(ValidationError::PinchCornerCrossed {
                face: face_key,
                vertex,
                edge,
            });
        }
    }
    Ok(())
}

/// What check 9's corner arm reads two sides' ties from: the body, the
/// ties tier 3 kept, and the pairs it refused.
struct TieReads<'a, T: Real> {
    body: &'a Body<T>,
    facts: &'a crate::Tier3Facts<T>,
    refused: &'a [(VertexKey, [EdgeKey; 2])],
}

impl<T: Decide> TieReads<'_, T> {
    /// **What check 9's corner arm reads of two sides `x`, `y` leaving
    /// one point** ([`RayPair`]), about the corner's normal `nrm`:
    /// apart where they leave along two rays
    /// ([`crate::tied_vertex::tied`]); at one vertex, ordered by the tie
    /// tier 3 kept ([`crate::tied_vertex::turn_of`]), or refused where
    /// tier 3 refused it; otherwise unread (two straight sides that
    /// coincide, two at two vertices of one point, a side with no
    /// carrier).
    ///
    /// # Errors
    ///
    /// The kept tie's turn about `nrm` in band, which escalates as the
    /// corner's own reading does.
    fn ray_pair(
        &self,
        nrm: geom_core::Vec3<T>,
        x: HalfEdgeKey,
        y: HalfEdgeKey,
        band: Band,
    ) -> Result<RayPair, Indeterminate> {
        let (Some(lx), Some(ly)) = (
            crate::tied_vertex::leaving(self.body, x),
            crate::tied_vertex::leaving(self.body, y),
        ) else {
            return Ok(RayPair::Unread);
        };
        if !crate::tied_vertex::tied(&lx, &ly, band) {
            return Ok(RayPair::TwoRays);
        }
        let (Some(vx), Some(vy)) = (
            self.body.half_edges.get(x).map(|h| h.start),
            self.body.half_edges.get(y).map(|h| h.start),
        ) else {
            return Ok(RayPair::Unread);
        };
        if vx != vy {
            return Ok(RayPair::Unread);
        }
        let edges = [lx.edge, ly.edge];
        if self
            .refused
            .iter()
            .any(|&(v, [p, q])| v == vx && ([p, q] == edges || [q, p] == edges))
        {
            return Ok(RayPair::Refused);
        }
        let Some((tie, flip)) = self
            .facts
            .ties(vx)
            .iter()
            .find_map(|tie| match tie.sides() {
                s if s == [x, y] => Some((tie, false)),
                s if s == [y, x] => Some((tie, true)),
                _ => None,
            })
        else {
            return Ok(RayPair::Unread);
        };
        match crate::tied_vertex::turn_of(tie, nrm, band) {
            Ok(sign) => Ok(RayPair::Ordered(if flip { sign.flip() } else { sign })),
            Err(Some(diag)) => Err(diag),
            Err(None) => Ok(RayPair::Unread),
        }
    }
}

/// The other half of `he`'s edge.
pub(crate) fn mate<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Option<HalfEdgeKey> {
    let e = body.edges.get(body.half_edges.get(he)?.edge)?;
    Some(if e.he_plus == he {
        e.he_minus
    } else {
        e.he_plus
    })
}

/// `he`'s edge and how it leaves `he`'s start, as its departure record
/// says ([`crate::star::Departure::of`]): a line by its chord, a conic or
/// spiric arc by its walk tangent there, each with its reach from that
/// start and its bend. `None` for the departure of a NURBS edge, the
/// residue.
pub(crate) fn side<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Option<CornerSide<T>> {
    let h = body.half_edges.get(he)?;
    let curve = certified_carrier(body, h.edge)?;
    vertex_point(body, h.start)?;
    vertex_point(body, body.half_edge_end(he)?)?;
    let departure = match curve.carrier() {
        geom::Curve3::Line(_)
        | geom::Curve3::Circle(..)
        | geom::Curve3::Ellipse(..)
        | geom::Curve3::Spiric { .. } => crate::star::Departure::of(body, h.start, he)
            .ok()
            .map(|d| Leaving::of_departure(&d)),
        geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => None,
    };
    Some((he, h.edge, departure))
}

/// **One side of a wedge reading** ([`wedge_holds_named`]): a unit
/// direction out of the wedge's point and the length a sign against it
/// is levered at, with where its ray leaves ([`geom_brep::SideLength`]):
/// every sign between two sides carries the gap between their rays'
/// origins, none where the two leave one point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WedgeSide<T: Real> {
    dir: UnitVec3<T>,
    length: WedgeLength<T>,
}

/// The length a [`WedgeSide`] is levered at.
#[derive(Clone, Copy, Debug)]
enum WedgeLength<T: Real> {
    /// One side's length: an edge's reach, unplaced or placed at the
    /// wedge's point, or a length alone.
    Reach(SideLength<T>),
    /// The middle of a corner between sides reaching `a` and `b`, its
    /// bounds' unit difference `chord` long: `chord·ab/(a + b)`, the
    /// length of the chord between the two bounds' points scaled to the
    /// harmonic mean of their reaches. It leaves where `a` does.
    Middle {
        a: SideLength<T>,
        b: SideLength<T>,
        chord: T,
    },
}

impl<T: Real> WedgeSide<T> {
    /// How an edge leaves the wedge's point, levered at its own reach.
    pub(crate) fn of(leaving: &Leaving<T>) -> Self {
        Self::along_side(leaving.dir(), leaving.reach().into())
    }

    /// The unit direction `dir` levered at `length`, its ray out of the
    /// wedge's point, for a row.
    #[cfg(test)]
    pub(crate) fn along(dir: UnitVec3<T>, length: geom_brep::LeverBounds<T>) -> Self {
        Self::along_side(dir, SideLength::of_bounds(length))
    }

    /// The unit direction `dir` levered at `side`.
    pub(crate) fn along_side(dir: UnitVec3<T>, side: SideLength<T>) -> Self {
        Self {
            dir,
            length: WedgeLength::Reach(side),
        }
    }

    /// The unit direction `dir` of a ray out of another point, levered at
    /// its edge's reach placed at the wedge's point
    /// ([`geom_brep::EdgeReach::placed_at`]).
    pub(crate) fn placed(dir: UnitVec3<T>, reach: geom_brep::PlacedReach<T>) -> Self {
        Self::along_side(dir, reach.into())
    }

    /// The side's length, where it is one side's.
    pub(crate) fn reach(self) -> Option<SideLength<T>> {
        match self.length {
            WedgeLength::Reach(l) => Some(l),
            WedgeLength::Middle { .. } => None,
        }
    }

    /// The length whose ray origin this side's signs are read against.
    fn origin(self) -> SideLength<T> {
        match self.length {
            WedgeLength::Reach(l) | WedgeLength::Middle { a: l, .. } => l,
        }
    }
}

impl<T: Decide> WedgeSide<T> {
    /// **A direction strictly inside the corner swept counterclockwise
    /// about `axis` from `from` to `to`**, wherever the corner turns under
    /// a whole turn: `axis × (from̂ − tô)`, levered at the chord between
    /// the bounds' unit points scaled to their reaches' harmonic mean.
    pub(crate) fn middle(from: Self, to: Self, axis: geom_core::Vec3<T>) -> Option<Self> {
        let (WedgeLength::Reach(a), WedgeLength::Reach(b)) = (from.length, to.length) else {
            return None;
        };
        let (dir, chord) = UnitVec3::chord(axis.cross(from.dir.get() - to.dir.get()));
        Some(Self {
            dir,
            length: WedgeLength::Middle { a, b, chord },
        })
    }

    /// `x`, a reading between `other` and this side, levered at this
    /// side's length through the both-bounds door, the gap between the two
    /// sides' rays carried ([`geom_brep::SideLength`]).
    fn decide(
        self,
        other: Self,
        names: (&'static str, &'static str),
        x: T,
        band: Band,
    ) -> Result<Sign, Indeterminate> {
        match self.length {
            WedgeLength::Reach(l) => l.decide_levered(other.origin(), names, x, band),
            WedgeLength::Middle { a, b, chord } => {
                SideLength::decide_middle((a, b), chord, other.origin(), names, x, band)
            }
        }
    }
}

/// [`wedge_holds_named`] under tier 3's pinch-corner names, for the
/// rows that read it alone.
#[cfg(test)]
fn wedge_holds<T: Decide>(
    n: geom_core::Vec3<T>,
    a: WedgeSide<T>,
    b: WedgeSide<T>,
    d: WedgeSide<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    wedge_holds_named(&PINCH_CORNER, n, a, b, d, band)
}

/// Tier 3's pinch-corner names ([`wedge_holds_named`]).
const PINCH_CORNER: WedgeNames = crate::rows::PINCH_CORNER;

/// **Whether `d` lies strictly inside the wedge swept counterclockwise
/// about `n` from `a` to `b`, read at first order**, under the caller's
/// predicate names. Each sign is how far one side's point at its length
/// stands off another's line: `n · (x̂ × ŷ)`, levered at `y`'s length
/// ([`WedgeSide`]), read through the both-bounds door, so where that
/// length is known only from both sides a sign is acted on only where
/// both read it, their straddle refusing as an in-band sign does. A side
/// along either bound is not inside, and a wedge whose bounds leave along
/// one tangent is a cusp, not read: nothing past first order is read. A
/// side the turn does not need refuses nothing.
///
/// It is not the cut's corner reading
/// ([`crate::star::corner::corner_holds`]), which levers a pair at the
/// lesser of its reaches and reads a side along a bound one order down:
/// which of the two answers a corner's question is open
/// (`work/oneround/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`).
///
/// # Errors
///
/// The escalation of a sign the verdict needed, or the straddle of its
/// two readings.
pub(crate) fn wedge_holds_named<T: Decide>(
    names: &WedgeNames,
    n: geom_core::Vec3<T>,
    a: WedgeSide<T>,
    b: WedgeSide<T>,
    d: WedgeSide<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    wedge_holds_tied(names, n, a, b, d, TiedPairs::UNREAD, band)
}

/// What a corner reading was handed about each pair of its three
/// sides, `a` its leaving bound, `b` its arriving bound and `d` the side
/// read ([`wedge_holds_tied`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TiedPairs {
    /// `b` against `a`: the corner's own turn.
    pub(crate) turn: RayPair,
    /// `d` against `a`.
    pub(crate) after: RayPair,
    /// `b` against `d`.
    pub(crate) before: RayPair,
}

impl TiedPairs {
    /// Nothing handed: every pair read at first order.
    pub(crate) const UNREAD: Self = Self {
        turn: RayPair::Unread,
        after: RayPair::Unread,
        before: RayPair::Unread,
    };
}

/// What a corner reading was handed about two of its sides
/// ([`wedge_holds_tied`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RayPair {
    /// Nothing: the pair is read at first order.
    Unread,
    /// They leave along two rays decided apart
    /// ([`crate::tied_vertex::tied`] false); read at first order.
    TwoRays,
    /// They leave along one ray, the second counterclockwise of the
    /// first about the corner's normal (Positive) or clockwise, one
    /// order down.
    Ordered(Sign),
    /// They leave along one ray, and tier 3 refused their tie
    /// (`TiedVertexUnread`): the corner reading does not read them.
    Refused,
}

/// [`wedge_holds_named`], with the order of each pair of the three
/// that leave along one ray read one order down and handed in
/// ([`TiedPairs`]); any other pair is read at first order. A side apart from both bounds of a corner
/// whose bounds are ordered one order down lies outside a horn and
/// inside the whole turn but one, unread.
///
/// # Errors
///
/// As [`wedge_holds_named`].
pub(crate) fn wedge_holds_tied<T: Decide>(
    names: &WedgeNames,
    n: geom_core::Vec3<T>,
    a: WedgeSide<T>,
    b: WedgeSide<T>,
    d: WedgeSide<T>,
    TiedPairs {
        turn,
        after,
        before,
    }: TiedPairs,
    band: Band,
) -> Result<bool, Indeterminate> {
    let off = |x: WedgeSide<T>| move |y: WedgeSide<T>| n.dot(x.dir.get().cross(y.dir.get()));
    let read = |name, x: WedgeSide<T>, y: WedgeSide<T>| {
        y.decide(x, (name, names.straddle()), off(x)(y), band)
    };
    let left_as = |name, x, y, tied: RayPair| match tied {
        RayPair::Ordered(sign) => Ok(sign == Sign::Positive),
        RayPair::Unread | RayPair::TwoRays | RayPair::Refused => {
            read(name, x, y).map(|s| s == Sign::Positive)
        }
    };
    let (after_a, before_b) = (
        left_as(names.after_leaving(), a, d, after),
        left_as(names.before_arriving(), d, b, before),
    );
    // A corner whose bounds leave along one ray is, at first order, that
    // ray: a horn holds no side apart from it, the whole turn but a horn
    // every such side.
    match (turn, after, before) {
        (RayPair::Ordered(Sign::Positive), RayPair::TwoRays, RayPair::TwoRays) => return Ok(false),
        (RayPair::Ordered(Sign::Negative), RayPair::TwoRays, RayPair::TwoRays) => return Ok(true),
        _ => {}
    }
    let turned = match turn {
        RayPair::Ordered(sign) => sign,
        RayPair::Unread | RayPair::TwoRays | RayPair::Refused => read(names.turn(), a, b)?,
    };
    match turned {
        // Under a half turn: inside both bounds.
        Sign::Positive => match (after_a, before_b) {
            (Ok(false), _) | (_, Ok(false)) => Ok(false),
            (Ok(true), Ok(true)) => Ok(true),
            (Err(e), _) | (_, Err(e)) => Err(e),
        },
        // Over a half turn: inside either.
        Sign::Negative => match (after_a, before_b) {
            (Ok(true), _) | (_, Ok(true)) => Ok(true),
            (Ok(false), Ok(false)) => Ok(false),
            (Err(e), _) | (_, Err(e)) => Err(e),
        },
        Sign::Zero => match b.decide(
            a,
            (names.straight(), names.straddle()),
            a.dir.get().dot(b.dir.get()),
            band,
        )? {
            Sign::Negative => after_a,
            Sign::Zero | Sign::Positive => Ok(false),
        },
    }
}

/// What check 9 found between `ring` and the outer loop of its face.
pub(crate) enum RingOuterVerdict {
    /// The two loops are disjoint, as far as the arms below can see
    /// (check 9's residue list).
    Disjoint,
    /// They meet, in the named shape.
    Contact(RingContact),
    /// A contact margin could not be certified either way. **Never
    /// read as "disjoint"**: an escalation is the one answer this
    /// predicate is not allowed to round toward blessing a body, and
    /// rounding it was the defect the review of this check caught.
    Escalated(Indeterminate),
}

/// The first contact between `ring` and the outer loop `outer` of the
/// same face, in the six shapes the arms below can decide
/// ([`RingContact`]).
///
/// Shared with the shell verb, which runs it as a PRECONDITION of the
/// rim glue so the refusal names the shape rather than arriving as a
/// generic at-rest report.
///
/// **Escalate-never-guess (D4 ¶3)**: the first margin that lands in
/// the ambiguity band returns [`RingOuterVerdict::Escalated`] and stops
/// the walk. Check 9 and the shell verb treat it as a refusal; the
/// split's hole nesting (`splitting::finish`) reads it as "not decided
/// disjoint" and leaves the hole its own face.
pub(crate) fn ring_outer_contact<T: geom::StoresFoot>(
    body: &Body<T>,
    outer: LoopKey,
    ring: LoopKey,
    band: Band,
) -> RingOuterVerdict {
    let normal = body
        .get_loop(outer)
        .and_then(|l| body.get_face(l.face))
        .and_then(|f| plane_gate(body, f.surface))
        .map(|plane| plane.axis());
    ring_outer_contact_about_as(body, outer, ring, normal, band)
}

/// [`ring_outer_contact`] for two loops in the plane with `normal`,
/// whatever face they bound — the split's section loops, read before
/// their faces wear the section plane. `None` is the recorded residue
/// of a face with no plane: the edge-pair arm sees nothing.
pub(crate) fn ring_outer_contact_about_as<T: geom::StoresFoot>(
    body: &Body<T>,
    outer: LoopKey,
    ring: LoopKey,
    normal: Option<geom_core::Vec3<T>>,
    band: Band,
) -> RingOuterVerdict {
    // A lone-vertex ring is the point it stands at: arms 1 and 2 read
    // it as they read a cycle's vertices, and it has no edge for the
    // rest. A lone-vertex outer loop bounds no region to meet.
    let (Some(ring_vertices), Some(outer_cycle)) =
        (body.loop_vertices(ring), loop_cycle_of(body, outer))
    else {
        return RingOuterVerdict::Disjoint;
    };
    let ring_cycle = loop_cycle_of(body, ring).unwrap_or_default();
    let outer_vertices = body.loop_vertices(outer).unwrap_or_default();

    // A separation, decided against ZERO. `Zero` is the contact:
    // metering `eps − gap` instead would put a coincident pair's margin
    // AT the band's own threshold, where it escalates rather than
    // decides.
    macro_rules! coincides {
        ($name:expr, $margin:expr) => {
            match decide($name, Margin::of($margin), band) {
                Ok(Sign::Zero) => true,
                Ok(_) => false,
                Err(source) => return RingOuterVerdict::Escalated(source),
            }
        };
    }
    // ---- Arm 1: a ring vertex standing on an outer VERTEX. ----
    //
    // Kind-agnostic: it reads points, so no carrier kind is exempt.
    // Key-shared pairs are NOT exempt either — tier 1 has no pass that
    // refuses one face's outer loop and its own ring sharing a vertex
    // key (an umbrella pinch walks a single orbit and passes every
    // pass 1-13), so exempting them here would leave exactly that
    // configuration unnetted.
    for &rv in &ring_vertices {
        let Some(rp) = vertex_point(body, rv) else {
            continue;
        };
        for &ov in &outer_vertices {
            let Some(op) = vertex_point(body, ov) else {
                continue;
            };
            if coincides!("ring_outer_vertex_gap", (rp - op).norm()) {
                return RingOuterVerdict::Contact(RingContact::Vertex {
                    ring_vertex: rv,
                    outer_vertex: ov,
                });
            }
        }
    }

    // ---- Arm 2: a vertex of either loop standing on an edge's
    // interior in the other. ----
    //
    // The shape arm 1 cannot see and arm 3 cannot either: the two loops
    // touching at a point that is a vertex of one and an interior
    // point of the other. Asked in BOTH directions — a ring vertex on
    // an outer edge, then an outer vertex on a ring edge — because
    // either loop's vertex can be the one that touches, and nothing
    // after this arm computes a meeting point at a vertex. Two margins
    // per pair ([`vertex_on_edge_interior`]): the point's gap to the
    // edge's LOCUS, and whether it lies inside the edge's TRIM — a
    // line's by lying strictly between its ends, an arc's by the
    // distance test [`window`] spells. The trim is asked on an arc as
    // on a line: a vertex on an arc's circle but past its ends is
    // nowhere on that edge.
    for (vertices, edge_cycle, ring_vertex) in [
        (&ring_vertices, &outer_cycle, true),
        (&outer_vertices, &ring_cycle, false),
    ] {
        for &v in vertices {
            let Some(vp) = vertex_point(body, v) else {
                continue;
            };
            for &ehe in edge_cycle {
                match vertex_on_edge_interior(body, ehe, vp, band) {
                    Ok(None) => {}
                    Ok(Some(edge)) => {
                        return RingOuterVerdict::Contact(if ring_vertex {
                            RingContact::VertexOnEdge {
                                ring_vertex: v,
                                outer_edge: edge,
                            }
                        } else {
                            RingContact::OuterVertexOnEdge {
                                outer_vertex: v,
                                ring_edge: edge,
                            }
                        });
                    }
                    Err(source) => return RingOuterVerdict::Escalated(source),
                }
            }
        }
    }

    // ---- Arm 3: a ring edge running ALONG an outer edge. ----
    //
    // Three INTERIOR samples of the ring edge, at the certification
    // schedule's own quarter/middle/three-quarter parameters. Three
    // shared points is the discriminator: a line and a circle, or two
    // distinct circles, meet in at most two, so agreement at three
    // interior samples is a shared LOCUS rather than a crossing.
    //
    // Sharing the locus is not yet sharing an arc — two collinear
    // edges can be disjoint on a nonconvex face, and two arcs of one
    // circle can lie on opposite sides of it — so ANY of the three
    // samples lying inside the outer edge's trim settles it
    // ([`edge_trim`]: strictly between a line's ends, or inside an
    // arc's [`window`]). Any, not
    // the middle one: a partial overlap can put the middle sample past
    // the outer edge's trim while a quarter of it lies well inside.
    for &rhe in &ring_cycle {
        let Some(redge) = body.half_edges.get(rhe).map(|h| h.edge) else {
            continue;
        };
        let Some(rgeom) = certified_carrier(body, redge) else {
            continue;
        };
        let samples: [geom_core::Point3<T>; 3] = [
            rgeom.carrier().eval(rgeom.sample_param(2)),
            rgeom.carrier().eval(rgeom.sample_param(4)),
            rgeom.carrier().eval(rgeom.sample_param(6)),
        ];
        for &ohe in &outer_cycle {
            let Some(oedge) = body.half_edges.get(ohe).map(|h| h.edge) else {
                continue;
            };
            let Some(ogeom) = certified_carrier(body, oedge) else {
                continue;
            };
            let Some((_, oseg)) = meet_segment(body, ohe) else {
                continue; // the recorded residue: Ellipse, Spiric and Nurbs carriers
            };
            // The locus and the trim are two gates, and a sample
            // definitely failing EITHER clears it: one sample
            // definitely off the locus means no shared locus, and every
            // sample definitely past the trim means no shared arc,
            // whatever the other gate's band says. Only then does an
            // in-band margin on either escalate.
            let mut locus_unsure = None;
            let mut off_locus = false;
            for &p in &samples {
                let Some(gap) = locus_gap(ogeom.carrier(), p) else {
                    off_locus = true;
                    break;
                };
                match decide("ring_outer_locus_gap", Margin::of(gap), band) {
                    Ok(Sign::Zero) => {}
                    Ok(Sign::Positive | Sign::Negative) => {
                        off_locus = true;
                        break;
                    }
                    Err(source) => locus_unsure = locus_unsure.or(Some(source)),
                }
            }
            if off_locus {
                continue;
            }
            let mut inside = false;
            let mut trim_unsure = None;
            for &p in &samples {
                match edge_trim(oseg, p, band) {
                    Window::In => inside = true,
                    Window::Out => {}
                    Window::Unsure(source) => trim_unsure = trim_unsure.or(Some(source)),
                }
            }
            if !inside && trim_unsure.is_none() {
                continue;
            }
            if let Some(source) = locus_unsure.or(if inside { None } else { trim_unsure }) {
                return RingOuterVerdict::Escalated(source);
            }
            return RingOuterVerdict::Contact(RingContact::Edge {
                ring_edge: redge,
                outer_edge: oedge,
            });
        }
    }
    ring_outer_meeting(body, outer, ring, normal, &ring_cycle, &outer_cycle, band)
}

/// Check 9's arm 2 for one pair: the edge under `he` if the vertex
/// point `p` of the OTHER loop stands on that edge's interior, `None`
/// if it does not — or if the edge is an `Ellipse`, `Spiric` or NURBS
/// carrier, the recorded residue. Two gates, decided together:
/// `p`'s gap to the edge's locus, and the trim ([`edge_trim`]:
/// strictly between a line's ends, or inside an arc's [`window`]). An
/// end of the edge counts as inside
/// an arc's trim because arm 1 has already reported a vertex standing
/// on a vertex.
fn vertex_on_edge_interior<T: geom::StoresFoot>(
    body: &Body<T>,
    he: HalfEdgeKey,
    p: geom_core::Point3<T>,
    band: Band,
) -> Result<Option<EdgeKey>, Indeterminate> {
    let Some((edge, segment)) = meet_segment(body, he) else {
        return Ok(None);
    };
    let Some(gap) = certified_carrier(body, edge).and_then(|g| locus_gap(g.carrier(), p)) else {
        return Ok(None);
    };
    // Two gates, and a definite miss on EITHER clears the pair: a
    // vertex definitely off the locus is nowhere on the edge, and one
    // definitely past the trim is nowhere on it either, however close
    // it stands to the circle or the line the edge is cut from. Only a
    // pair neither gate clears can escalate.
    match decide("ring_outer_locus_gap", Margin::of(gap), band) {
        Ok(Sign::Positive | Sign::Negative) => Ok(None),
        on_locus => match (on_locus, edge_trim(segment, p, band)) {
            (_, Window::Out) => Ok(None),
            (Err(source), _) | (_, Window::Unsure(source)) => Err(source),
            (Ok(_), Window::In) => Ok(Some(edge)),
        },
    }
}

/// Whether `p` lies inside `segment`'s trim as check 9's arms 2 and 3
/// ask it: strictly between a line's two ends, in projection — metered
/// as the LENGTH it is (the raw dot product is an area) — or inside an
/// arc's [`window`]. A line's END is outside, because a vertex there is
/// arm 1's; an arc's is inside, [`window`]'s own convention, which arm
/// 1 has also already answered.
fn edge_trim<T: geom::StoresFoot>(
    segment: MeetSegment<T>,
    p: geom_core::Point3<T>,
    band: Band,
) -> Window {
    match segment {
        MeetSegment::Line { a, b } => match decide(
            "ring_outer_segment_side",
            Margin::of((p - a).dot(p - b) / (b - a).norm()),
            band,
        ) {
            Ok(Sign::Negative) => Window::In,
            Ok(Sign::Zero | Sign::Positive) => Window::Out,
            Err(source) => Window::Unsure(source),
        },
        MeetSegment::Arc { .. } => window(segment, p, band),
    }
}

/// Check 9's arms 4 and 5: do `ring` and `outer` share a POINT that
/// arms 1–3 of [`ring_outer_contact`] do not name — a transversal
/// crossing, or a one-point tangency, at a point that is a vertex of
/// neither loop?
///
/// Run only after arms 1–3 have cleared the pair, and that order is
/// what lets both arms read a CLOSED edge: once no vertex of either
/// loop stands on the other loop (arms 1 and 2, both directions), a
/// point the two loops share is the loops meeting whichever edge's
/// end it sits at, so a candidate within the band of an edge's
/// ACTUAL end, measured as a distance, counts as inside that trim.
///
/// - **Arm 4, both loops whole circles** ([`crate::contain::loop_circle`]
///   on each): [`circle_pair`], exact without any trim.
/// - **Arm 5, every other pair of `Line` and `Circle` edges**
///   ([`segments_meet`]): the carriers' meeting points, each tested
///   against both edges' trims ([`window`]) — a line's by its span, an
///   arc's by distances to its ends and to its two apexes.
///
/// Both run in the plane with `normal` (`outer`'s face's, under
/// [`ring_outer_contact`]) and are silent without one: a non-planar
/// face has no plane to intersect in, and an `Ellipse`,
/// `Spiric` or `Nurbs` edge has no closed-form meeting point here.
/// Those are check 9's recorded residue.
///
/// A definite meeting anywhere wins over an escalation elsewhere —
/// the report names the shape it can — and an escalation with no
/// meeting found is [`RingOuterVerdict::Escalated`], never
/// `Disjoint`.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn ring_outer_meeting<T: geom::StoresFoot>(
    body: &Body<T>,
    outer: LoopKey,
    ring: LoopKey,
    normal: Option<geom_core::Vec3<T>>,
    ring_cycle: &[HalfEdgeKey],
    outer_cycle: &[HalfEdgeKey],
    band: Band,
) -> RingOuterVerdict {
    let Some(normal) = normal else {
        return RingOuterVerdict::Disjoint; // the recorded residue: no plane
    };

    // ---- Arm 4: two whole circles. ----
    // A lone-vertex loop is no circle.
    let circle = |lk: LoopKey| {
        body.cycle_loop(lk)
            .ok()
            .and_then(|lp| crate::contain::loop_circle(lp, band).ok().flatten())
    };
    if let (Some(o), Some(r)) = (circle(outer), circle(ring)) {
        return match circle_pair(
            circles_of(
                o.frame().origin(),
                o.radius(),
                r.frame().origin(),
                r.radius(),
            ),
            band,
        ) {
            Ok(CirclePair::Apart | CirclePair::Nested) => RingOuterVerdict::Disjoint,
            Ok(
                CirclePair::ExternallyTangent
                | CirclePair::InternallyTangent
                | CirclePair::Crossing,
            ) => RingOuterVerdict::Contact(RingContact::Circles {
                ring_loop: ring,
                outer_loop: outer,
            }),
            Err(source) => RingOuterVerdict::Escalated(source),
        };
    }

    // ---- Arm 5: an edge pair meeting at a point. ----
    // Resolved once: the pair loop below is O(ring × outer).
    let outer_segments: Vec<(EdgeKey, MeetSegment<T>)> = outer_cycle
        .iter()
        .filter_map(|&ohe| meet_segment(body, ohe))
        .collect();
    let mut escalated: Option<Indeterminate> = None;
    for &rhe in ring_cycle {
        let Some((ring_edge, rseg)) = meet_segment(body, rhe) else {
            continue; // the recorded residue: Ellipse, Spiric and Nurbs carriers
        };
        for &(outer_edge, oseg) in &outer_segments {
            match segments_meet(rseg, oseg, normal, band) {
                EdgePair::Apart => {}
                EdgePair::Meet => {
                    return RingOuterVerdict::Contact(RingContact::EdgesMeet {
                        ring_edge,
                        outer_edge,
                    });
                }
                EdgePair::Unsure(source) => escalated = escalated.or(Some(source)),
            }
        }
    }
    escalated.map_or(RingOuterVerdict::Disjoint, RingOuterVerdict::Escalated)
}

/// How two coplanar circles sit, from their centre distance `d`
/// against the sum and the difference of their radii — two decides,
/// and nothing about any trim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CirclePair {
    /// `d > R + r`: each lies outside the other.
    Apart,
    /// `d = R + r`: they touch at one point, each outside the other.
    ExternallyTangent,
    /// `|R − r| < d < R + r`: they cross at two points.
    Crossing,
    /// `d = |R − r|`: they touch at one point, one inside the other.
    InternallyTangent,
    /// `d < |R − r|`: one lies strictly inside the other. Which one
    /// is the nesting arm's question, not this one's.
    Nested,
}

/// The circles `(c1, r1)` and `(c2, r2)`, which lie in one plane, as
/// [`circle_pair`] decides them and arm 5 places their meeting points.
fn circles_of<T: Real>(
    c1: geom_core::Point3<T>,
    r1: T,
    c2: geom_core::Point3<T>,
    r2: T,
) -> geom_core::Circles<T> {
    geom_core::Circles::new((c2 - c1).norm(), r1, r2)
}

/// [`CirclePair`] for two coplanar circles. The outer decide runs first
/// and settles two circles far apart on its own; an escalation on
/// either is returned rather than read as either side of it.
fn circle_pair<T: Decide>(
    circles: geom_core::Circles<T>,
    band: Band,
) -> Result<CirclePair, Indeterminate> {
    match decide(
        "ring_outer_circles_apart",
        Margin::of(circles.external()),
        band,
    )? {
        Sign::Positive => return Ok(CirclePair::Apart),
        Sign::Zero => return Ok(CirclePair::ExternallyTangent),
        Sign::Negative => {}
    }
    Ok(
        match decide(
            "ring_outer_circles_nested",
            Margin::of(circles.nested()),
            band,
        )? {
            Sign::Positive => CirclePair::Nested,
            Sign::Zero => CirclePair::InternallyTangent,
            Sign::Negative => CirclePair::Crossing,
        },
    )
}

/// One edge as check 9's arm 5 reads it: a `Line` by its two end
/// points, a `Circle` by its carrier and parameter window.
#[derive(Clone, Copy)]
enum MeetSegment<T: Real> {
    /// A straight edge from `a` to `b`.
    Line {
        /// One end.
        a: geom_core::Point3<T>,
        /// The other end.
        b: geom_core::Point3<T>,
    },
    /// An arc of a circle, over `[t0, t1]` of its carrier.
    Arc {
        /// The circle, as its carrier holds it.
        circle: geom::Circle<T>,
        /// The window's start.
        t0: T,
        /// The window's end.
        t1: T,
    },
}

/// The edge under `he` as a [`MeetSegment`], or `None` for a carrier
/// arm 5 has no meeting point for (`Ellipse`, `Spiric`, `Nurbs`) or an
/// edge it cannot resolve.
fn meet_segment<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Option<(EdgeKey, MeetSegment<T>)> {
    let edge = body.half_edges.get(he)?.edge;
    let geom = certified_carrier(body, edge)?;
    let segment = match *geom.carrier() {
        geom::Curve3::Line(_) => {
            let (a, b) = edge_endpoints(body, he)?;
            MeetSegment::Line { a, b }
        }
        geom::Curve3::Circle(circle) => {
            let (t0, t1) = geom.params();
            MeetSegment::Arc { circle, t0, t1 }
        }
        _ => return None,
    };
    Some((edge, segment))
}

/// Whether two edges share a point, as arm 5 decides it.
enum EdgePair {
    /// Definitely not.
    Apart,
    /// Definitely: a point lies on both carriers and inside both trims.
    Meet,
    /// A margin that could turn a candidate meeting point into a
    /// meeting landed in the band — kept, never read as `Apart`.
    Unsure(Indeterminate),
}

/// Whether a point on an edge's carrier lies inside its trim.
enum Window {
    /// Inside, an end included.
    In,
    /// Definitely past an end.
    Out,
    /// A trim margin landed in the band.
    Unsure(Indeterminate),
}

/// A meeting arc's stored centre, which arm 5 decides on: the line's
/// and the other circle's meeting are posed about it.
#[expect(
    clippy::disallowed_methods,
    reason = "the circle's stored centre, read by arm 5's decisions (the line's foot and reach, `circles_of`'s pair): owed a reading through the position (work/conic/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
fn arc_centre<T: Real>(circle: &geom::Circle<T>) -> geom_core::Point3<T> {
    circle.frame().origin()
}

/// Arm 5 for one pair of edges lying in the plane whose unit normal is
/// `normal`. Two lines are decided by orientation, with no meeting
/// point computed; a pair with an arc computes its candidate meeting
/// points in closed form and hands them to [`meet_at`].
fn segments_meet<T: geom::StoresFoot>(
    first: MeetSegment<T>,
    second: MeetSegment<T>,
    normal: geom_core::Vec3<T>,
    band: Band,
) -> EdgePair {
    match (first, second) {
        (MeetSegment::Line { a: a0, b: a1 }, MeetSegment::Line { a: b0, b: b1 }) => {
            lines_meet(a0, a1, b0, b1, normal, band)
        }
        (MeetSegment::Line { a, b }, arc @ MeetSegment::Arc { circle, .. })
        | (arc @ MeetSegment::Arc { circle, .. }, MeetSegment::Line { a, b }) => {
            let (center, radius) = (arc_centre(&circle), circle.radius_size());
            let e = UnitVec3::squared(b - a);
            // The foot of the centre on the line, and the half-chord
            // either side of it.
            let foot = geom::Line { origin: a, dir: e }.foot(center);
            let h = (center - foot).norm();
            let radius = radius.get();
            let half_chord = ((radius - h) * (radius + h)).max(T::zero()).sqrt();
            let (existence, candidates) =
                match decide("ring_outer_meet_reach", Margin::of(radius - h), band) {
                    Ok(Sign::Negative) => return EdgePair::Apart,
                    Ok(Sign::Positive) => (
                        None,
                        vec![foot + e.get() * half_chord, foot - e.get() * half_chord],
                    ),
                    // Tangent within the band: the foot is the touching
                    // point, and the two chord ends — as far apart as
                    // `√(2·r·band)` — are asked as well, so a crossing
                    // this shallow cannot slip past a trim the foot
                    // itself misses.
                    Ok(Sign::Zero) => (
                        None,
                        vec![
                            foot,
                            foot + e.get() * half_chord,
                            foot - e.get() * half_chord,
                        ],
                    ),
                    Err(source) => (
                        Some(source),
                        vec![
                            foot,
                            foot + e.get() * half_chord,
                            foot - e.get() * half_chord,
                        ],
                    ),
                };
            meet_at(
                existence,
                &candidates,
                MeetSegment::Line { a, b },
                arc,
                band,
            )
        }
        (
            first @ MeetSegment::Arc { circle: k1, .. },
            second @ MeetSegment::Arc { circle: k2, .. },
        ) => {
            let (c1, c2) = (arc_centre(&k1), arc_centre(&k2));
            let circles = circles_of(c1, k1.radius(), c2, k2.radius());
            let (existence, tangent) = match circle_pair(circles, band) {
                Ok(CirclePair::Apart | CirclePair::Nested) => return EdgePair::Apart,
                Ok(CirclePair::Crossing) => (None, false),
                Ok(CirclePair::ExternallyTangent | CirclePair::InternallyTangent) => (None, true),
                Err(source) => (Some(source), true),
            };
            let d = circles.d();
            if tangent {
                // Concentric within the band with radii equal within
                // it is ONE circle, and two arcs of one circle share a
                // point only if an end of one lies in the other's
                // trim — a vertex on a vertex (arm 1) or on an edge's
                // interior (arm 2, both directions), all reported
                // before this arm runs. So the pair is apart; the
                // direction to a touching point is undefined there
                // anyway, and this is settled before dividing by it.
                match decide("ring_outer_meet_centres", Margin::of(d), band) {
                    Ok(Sign::Positive) => {}
                    Ok(Sign::Zero | Sign::Negative) => return EdgePair::Apart,
                    Err(source) => return EdgePair::Unsure(existence.unwrap_or(source)),
                }
            }
            // The radical line's foot on the centre line, and the
            // half-chord either side of it. A secant's half-chord is
            // read unclamped: two of its four factors are the margins
            // just decided definite and the other two are sums of
            // non-negatives, so its square is positive at every
            // scalar. At a tangency, or with the existence margin in
            // the band, the foot is the touching point and the chord
            // ends are asked too, as on a line; there the circles may
            // stand apart or nested by up to the band, where the chord
            // does not exist and its ends are the foot.
            let placed = circles.at(c1, c2);
            let v = normal.cross(placed.direction());
            let half_chord = if tangent {
                circles.half_chord_squared().max(T::zero()).sqrt()
            } else {
                circles.half_chord()
            };
            let [left, right] = placed.chord_ends(v, half_chord);
            let candidates = if tangent {
                vec![placed.foot(), left, right]
            } else {
                vec![left, right]
            };
            meet_at(existence, &candidates, first, second, band)
        }
    }
}

/// Whether two segments' projections lie apart past the band on
/// either one's axis (the **`ring_outer_meet_gap`** row, [`lines_meet`]):
/// on `a`'s unit `ea` first, then on `b`'s `eb` where `a`'s did not
/// decide. Either axis apart holds every pair of points apart, so the
/// reading is the pair's, whichever segment is named first.
fn gaps_apart<T: Decide>(
    (ea, a): (
        geom_core::Vec3<T>,
        (geom_core::Point3<T>, geom_core::Point3<T>),
    ),
    (eb, b): (
        geom_core::Vec3<T>,
        (geom_core::Point3<T>, geom_core::Point3<T>),
    ),
    band: Band,
) -> bool {
    let apart = |unit, first, second| {
        let along = on_one_line(unit, first, second, T::zero());
        decide("ring_outer_meet_gap", Margin::of(along.apart()), band) == Ok(Sign::Positive)
    };
    apart(ea, a, b) || apart(eb, b, a)
}

/// Two straight edges `[a0, a1]` and `[b0, b1]` in one plane. First the
/// gap between their projections on either one's axis ([`gaps_apart`],
/// [`geom_core::one_line`]): projections apart past the band hold every
/// pair of points apart by as much, whatever the ends' sides would read.
/// The four points are the body's stored vertex positions
/// ([`edge_endpoints`]). Then the four
/// orientation margins of each one's ends against the other's line —
/// signed lengths, `(p − o) × ê · n̂`. Both ends strictly on one side of
/// the other's line separates them. Both of one's ends ON the other's
/// line make the pair collinear, and the question is whether the two
/// spans overlap. Otherwise an end on the other's line is a meeting
/// where the other's span holds it; with no end on a line, the ends
/// straddle both ways, a proper crossing. With every end on a line
/// held off its span past the band, each end lies past the band from
/// the other segment, by its side or by its span, and two segments
/// that do not cross are as far apart as their nearest end: apart.
fn lines_meet<T: Decide>(
    a0: geom_core::Point3<T>,
    a1: geom_core::Point3<T>,
    b0: geom_core::Point3<T>,
    b1: geom_core::Point3<T>,
    normal: geom_core::Vec3<T>,
    band: Band,
) -> EdgePair {
    let ea = (a1 - a0).normalize();
    let eb = (b1 - b0).normalize();
    if gaps_apart((ea, (a0, a1)), (eb, (b0, b1)), band) {
        return EdgePair::Apart;
    }
    let side = |p: geom_core::Point3<T>, o: geom_core::Point3<T>, e: geom_core::Vec3<T>| {
        decide(
            "ring_outer_meet_side",
            Margin::of((p - o).cross(e).dot(normal)),
            band,
        )
    };
    let on_a = [side(b0, a0, ea), side(b1, a0, ea)];
    let on_b = [side(a0, b0, eb), side(a1, b0, eb)];
    let separated = |pair: &[Result<Sign, Indeterminate>; 2]| {
        matches!(
            pair,
            [Ok(Sign::Positive), Ok(Sign::Positive)] | [Ok(Sign::Negative), Ok(Sign::Negative)]
        )
    };
    if separated(&on_a) || separated(&on_b) {
        return EdgePair::Apart;
    }
    if let Some(&Err(source)) = on_a.iter().chain(&on_b).find(|r| r.is_err()) {
        return EdgePair::Unsure(source);
    }
    let collinear =
        |pair: &[Result<Sign, Indeterminate>; 2]| matches!(pair, [Ok(Sign::Zero), Ok(Sign::Zero)]);
    // How far `[p0, p1]` reaches into `[o0, o1]` along `e`, a point of
    // overlap being a meeting: the one reading's overlap
    // ([`geom_core::one_line`]), decided past its charge both ways — a
    // meeting where even its lower bound reaches the band's zero, apart
    // where even its upper bound is definitely negative, and the bounds'
    // straddle otherwise.
    let overlap = |row: &'static str,
                   (o0, o1): (geom_core::Point3<T>, geom_core::Point3<T>),
                   e: geom_core::Vec3<T>,
                   (p0, p1): (geom_core::Point3<T>, geom_core::Point3<T>)| {
        let along = on_one_line(e, (o0, o1), (p0, p1), T::zero());
        let lower = match decide_reported(row, Margin::of(along.overlap().lower_end()), band) {
            Ok(d) if matches!(d.sign, Sign::Positive | Sign::Zero) => return EdgePair::Meet,
            Ok(d) => d,
            Err(source) => return EdgePair::Unsure(source),
        };
        match decide_reported(row, Margin::of(along.overlap().upper_end()), band) {
            Ok(d) if d.sign == Sign::Negative => EdgePair::Apart,
            Ok(upper) => EdgePair::Unsure(geom_core::k_stats::straddle(row, lower, upper, band)),
            Err(source) => EdgePair::Unsure(source),
        }
    };
    if collinear(&on_a) {
        return overlap("ring_outer_meet_overlap", (a0, a1), ea, (b0, b1));
    }
    if collinear(&on_b) {
        return overlap("ring_outer_meet_overlap", (b0, b1), eb, (a0, a1));
    }
    // An end on the other's line meets it only where the other's span
    // holds it, read as a point span along the other's axis.
    let ends = [
        (on_a[0], (a0, a1), ea, b0),
        (on_a[1], (a0, a1), ea, b1),
        (on_b[0], (b0, b1), eb, a0),
        (on_b[1], (b0, b1), eb, a1),
    ];
    let mut open = None;
    let mut on_line = false;
    for (on, span, e, p) in ends {
        if !matches!(on, Ok(Sign::Zero)) {
            continue;
        }
        on_line = true;
        match overlap("ring_outer_meet_end", span, e, (p, p)) {
            EdgePair::Meet => return EdgePair::Meet,
            EdgePair::Unsure(source) => open = open.or(Some(source)),
            EdgePair::Apart => {}
        }
    }
    match open {
        Some(source) => EdgePair::Unsure(source),
        None if on_line => EdgePair::Apart,
        None => EdgePair::Meet,
    }
}

/// Arm 5's verdict on candidate meeting points of two edges' carriers:
/// a candidate inside both trims is a meeting. `existence` is the
/// escalation, if any, of the margin that said the carriers meet at
/// all — with one, a candidate inside both trims is `Unsure` rather
/// than a meeting, and a candidate definitely past either trim is
/// still ruled out, which is what keeps a near-tangency far from both
/// edges from escalating.
fn meet_at<T: geom::StoresFoot>(
    existence: Option<Indeterminate>,
    candidates: &[geom_core::Point3<T>],
    first: MeetSegment<T>,
    second: MeetSegment<T>,
    band: Band,
) -> EdgePair {
    let mut open: Option<Indeterminate> = None;
    for &p in candidates {
        let wa = window(first, p, band);
        if matches!(wa, Window::Out) {
            continue;
        }
        let diag = match (wa, window(second, p, band)) {
            (_, Window::Out) => continue,
            (Window::In, Window::In) => match existence {
                None => return EdgePair::Meet,
                Some(source) => source,
            },
            (Window::Unsure(source), _) | (_, Window::Unsure(source)) => {
                existence.unwrap_or(source)
            }
            (Window::Out, _) => continue,
        };
        open = open.or(Some(diag));
    }
    open.map_or(EdgePair::Apart, EdgePair::Unsure)
}

/// Whether `p`, a point on `segment`'s carrier, lies inside its trim —
/// an end included, since arm 5 runs only once no vertex arm has
/// spoken ([`ring_outer_meeting`]).
///
/// A line's trim is its two signed spans from its ends, each a length
/// at unit speed. An arc's is the span's own reading of where a point
/// sits against its ends ([`geom_brep::curve_pair::Span::place`]): an
/// end by the point's chord to it, otherwise the side of each end by the
/// foot's parameter in metres. It decides no carrier membership: `p` is
/// a point on the carrier (or a candidate whose distance from it the
/// caller has already decided), so its distance from the circle says
/// nothing about the trim, and deciding it first let an in-band radius
/// escalate a point half a turn away from the arc. An end's
/// neighbourhood reads inside.
fn window<T: geom::StoresFoot>(
    segment: MeetSegment<T>,
    p: geom_core::Point3<T>,
    band: Band,
) -> Window {
    match segment {
        MeetSegment::Line { a, b } => {
            let len = (b - a).norm();
            let s0 = geom::Line {
                origin: a,
                dir: UnitVec3::squared(b - a),
            }
            .param(p);
            let spans = [
                decide("ring_outer_meet_span", Margin::of(s0), band),
                decide("ring_outer_meet_span", Margin::of(len - s0), band),
            ];
            if spans.iter().any(|s| matches!(s, Ok(Sign::Negative))) {
                return Window::Out;
            }
            match spans.iter().find_map(|s| s.err()) {
                Some(source) => Window::Unsure(source),
                None => Window::In,
            }
        }
        MeetSegment::Arc { circle, t0, t1 } => {
            let carrier = geom::Curve3::Circle(circle);
            let span = geom_brep::curve_pair::Span::new(&carrier, (t0, t1));
            match span.place(p, geom::mid_param(t0, t1), band) {
                Ok(geom_brep::curve_pair::Place::Inside | geom_brep::curve_pair::Place::End(_)) => {
                    Window::In
                }
                Ok(geom_brep::curve_pair::Place::Past) => Window::Out,
                Err(refusal) => Window::Unsure(refusal.escalation().unwrap_or_else(|_| {
                    unreachable!("a circle's foot is its nearest point: its place walks nothing")
                })),
            }
        }
    }
}

/// **Check 9's plane gate**: the frame of a face's `Plane` chart, the
/// plane its edge-meeting arms ([`ring_outer_contact`]) and its nesting
/// arm walk the face's loops in, or `None` where both are silent: there
/// is otherwise no plane for the arms to run in. The outer loop's CLASS
/// is not gated on: [`crate::containment::point_in_loop`]
/// reads every edge on its own carrier and refuses itself where it
/// cannot ([`crate::PointInLoopError::Uncrossable`]).
fn plane_gate<T: Real>(
    body: &Body<T>,
    surface: crate::geometry::SurfaceKey,
) -> Option<geom::Frame<T>> {
    match body.get_surface(surface).ok() {
        Some(&Surface::Plane { frame, .. }) => Some(frame),
        _ => None,
    }
}

/// Where check 9's nesting half placed a ring against another loop of
/// its own face: its outer loop, or another ring.
#[derive(Debug)]
enum RingNestingVerdict {
    /// Nothing to report. Either every vertex of the ring placed was
    /// placed definitely on the face's side of the loop (inside the
    /// outer loop's region, as a ring claims to be; outside another
    /// ring's), the rest on the loop; or no vertex placed, none refused,
    /// and at least one went unread (a vertex whose point does not
    /// resolve, or a ring whose vertices do not walk, which tiers 1 and
    /// 2 refuse first), the rest on the loop.
    FaceSide,
    /// A named ring vertex is definitely off the face's side of the
    /// loop, so the ring is not a hole of the face's region: it lies
    /// outside the outer loop or inside another ring, or crosses the
    /// loop.
    OffFaceSide {
        /// The witness.
        ring_vertex: VertexKey,
    },
    /// Every vertex of the ring read lies ON the loop: the two loops
    /// meet, where the boundary pass placed the first vertex (on an
    /// edge's interior of the loop, or on one of its vertices).
    OnLoop(RingContact),
    /// No vertex was placed either way and at least one query
    /// REFUSED: the first refusal by rank, kept. **Never read as
    /// the face's side**: the same escalate-never-guess posture the
    /// contact half takes, one question over.
    Undecided(ContainError),
}

/// Which loop of a face a ring is read against, and so which side of
/// it the face's region lies on: inside its outer loop, outside each
/// of its rings.
#[derive(Clone, Copy)]
enum Bounding {
    /// The face's outer loop.
    Outer,
    /// Another of the face's rings, whose region is a hole the face
    /// does not cover.
    Ring,
}

/// Does `ring` lie inside the region `outer` bounds, both loops of one
/// planar face whose chart [`plane_gate`] read as `plane`? [`ring_side`]
/// against the outer loop. Run only on a pair [`ring_outer_contact`]
/// has cleared, and only behind [`plane_gate`]; the banner at check 9
/// states both and enumerates what they leave out.
fn ring_nesting<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    outer: LoopKey,
    ring: LoopKey,
    plane: geom::Frame<T>,
    band: Band,
) -> RingNestingVerdict {
    ring_side(body, outer, ring, Bounding::Outer, plane, band)
}

/// Does `ring` lie on the face's side of `against`, another loop of one
/// planar face whose chart [`plane_gate`] read as `plane`, `role`
/// saying which: its outer loop ([`ring_nesting`]) or another ring
/// ([`ring_pair_nesting`])? Below, "the outer loop" stands for
/// `against`, `RingMeetsOuter` for `RingMeetsRing` against a ring, and
/// "inside" for the face's side.
///
/// **Every vertex of the ring is read**
/// ([`crate::loop_side::inside_at_every_vertex`], the validator's
/// reading): a ring disjoint from the outer boundary is a connected
/// curve in one component of the plane minus that boundary, so its
/// vertices place alike, whatever curve joins them, arcs and whole
/// circles included; but that premise is what check 9 checks, so no
/// vertex is taken for the rest. A ring whose vertices place on both
/// sides crosses the outer loop and is [`RingNestingVerdict::OffFaceSide`]
/// at a vertex placed outside, whichever the walk reads first. A ring
/// every vertex of which reads on the outer loop meets it
/// ([`RingNestingVerdict::OnLoop`]). A vertex on the boundary beside
/// vertices placed inside says nothing more: its contact is the contact
/// arms' question, and they have cleared it where they can see it. A
/// crossing that places no vertex outside (an edge bowing out between
/// inside vertices) is the contact arms' alone.
///
/// The contact arms that run first check the premise on a planar face
/// whose two loops carry only `Line` and `Circle` edges: any point the
/// two loops share is a `RingMeetsOuter`, at a vertex of either loop
/// (arms 1 and 2, arm 2 in both directions, a lone-vertex ring's one
/// vertex included), along a shared arc (arm 3), or at a point that is
/// a vertex of neither (arm 4 for two whole circles, arm 5 for every
/// other edge pair). Where a loop carries an `Ellipse`, `Spiric` or
/// NURBS edge the premise is checked only in part: a vertex of one loop
/// on a vertex of the other is still arm 1's, but arms 2, 3 and 5 have
/// no locus or meeting point for that edge (check 9's banner lists the
/// residue), and a ring vertex on such an edge reaches the walk, whose
/// boundary pass reads it on that edge's own carrier and window.
///
/// **One instrument, every class**: [`crate::contain::loop_placement`],
/// the face door's boundary pass and walk on the outer loop alone, which
/// read each outer edge on its own carrier (a line as its segment, a
/// circle or ellipse arc on its conic inside its window), so the region
/// it decides IS the loop's region, whatever mix of lines and arcs the
/// loop carries. It names the outer vertex or edge a boundary point lies
/// on, which the meeting is reported at. Like the face door it certifies
/// no plane: the ring's vertices lie in the face's plane by check 5. An
/// outer edge on a spiric or
/// spline carrier is read piece by piece, and where its pieces run out
/// before the query is placed against it the walk refuses
/// ([`crate::PointInLoopError::Uncrossable`]): that refusal
/// settles nothing at its vertex, and a ring no vertex of which was
/// placed is [`RingNestingVerdict::Undecided`]. The one-circle class
/// is held by `a_query_near_a_short_arcs_end_is_placed_not_escalated`
/// and the disc-class rows here and in `topo_ring_nesting`.
///
/// **Why a `Disc`-class ring gets no second instrument** — the one
/// home of this argument; check 9's banner and `docs/KERNEL-VERBS.md`
/// point here. The shape the premise excludes — a ring arc bowing past
/// the outer circle while every ring vertex sits inside — is a
/// CROSSING, and the only case the two-circle closed form (centre
/// distance plus ring radius against the outer radius) adds over the
/// vertices is exactly that one. Reported here it would be a
/// `RingOutsideOuter` with no vertex outside to name; its home is the
/// contact half, as the loops MEETING — [`RingContact::Circles`] from
/// arm 4 when both loops are whole circles, [`RingContact::EdgesMeet`]
/// from arm 5 otherwise.
///
/// An EMPTY ring is a lone vertex — `kemr`'s mint — and that vertex is
/// the one query. Such a ring bounds no region, but it stands
/// somewhere, and a lone-vertex ring planted outside its face's outer
/// loop, or inside another ring, is the same defect as any other ring
/// there.
fn ring_side<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    against: LoopKey,
    ring: LoopKey,
    role: Bounding,
    plane: geom::Frame<T>,
    band: Band,
) -> RingNestingVerdict {
    use crate::loop_side::VertexPlaced;
    // The walk places a vertex against `against`'s region; the reading
    // asks whether it is on the face's side.
    let on_face_side = |inside_against: bool| match (role, inside_against) {
        (Bounding::Outer, true) | (Bounding::Ring, false) => VertexPlaced::Inside,
        (Bounding::Outer, false) | (Bounding::Ring, true) => VertexPlaced::Outside,
    };
    let queries = body.loop_vertices(ring).unwrap_or_default();
    // A ring vertex lies in the face's plane (check 5), the walk's
    // in-plane precondition.
    match crate::loop_side::inside_at_every_vertex(&queries, |rv| {
        let Some(rp) = vertex_point(body, rv) else {
            return geom_core::ladder::Rung::Passes;
        };
        let placed =
            crate::contain::loop_placement(body, against, plane.axis(), rp, band).map(|at| {
                use crate::contain::FaceContainment;
                match at {
                    FaceContainment::In => on_face_side(true),
                    FaceContainment::Out => on_face_side(false),
                    FaceContainment::OnEdge(outer_edge) => {
                        VertexPlaced::On(RingContact::VertexOnEdge {
                            ring_vertex: rv,
                            outer_edge,
                        })
                    }
                    FaceContainment::OnVertex(outer_vertex) => {
                        VertexPlaced::On(RingContact::Vertex {
                            ring_vertex: rv,
                            outer_vertex,
                        })
                    }
                }
            });
        crate::loop_side::of_reading(placed, ContainError::refusal)
    }) {
        crate::loop_side::EveryVertex::Inside | crate::loop_side::EveryVertex::NoAnswer => {
            RingNestingVerdict::FaceSide
        }
        crate::loop_side::EveryVertex::Outside { at } => {
            RingNestingVerdict::OffFaceSide { ring_vertex: at }
        }
        crate::loop_side::EveryVertex::OnBoundary { on, .. } => RingNestingVerdict::OnLoop(on),
        crate::loop_side::EveryVertex::Undecided(source) => RingNestingVerdict::Undecided(source),
    }
}

/// An edge's certified carrier, or `None` on a null or unresolvable
/// one.
fn certified_carrier<T: Real>(body: &Body<T>, edge: EdgeKey) -> Option<&geom_brep::EdgeCurve<T>> {
    body.get_edge(edge)
        .and_then(|e| body.get_curve_geom(e.curve))
        .and_then(CurveGeom::certified)
}

/// The distance from `p` to a carrier's INFINITE locus, in closed
/// form and without a single comparison. `None` for a kind this
/// inversion does not implement — check 9's recorded residue,
/// `Ellipse` and `Nurbs`.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn locus_gap<T: Real>(carrier: &geom::Curve3<T>, p: geom_core::Point3<T>) -> Option<T> {
    match carrier {
        geom::Curve3::Line(line) => Some(line.distance(p)),
        // The distance from a point to a full circle: the in-plane
        // radial defect and the out-of-plane offset, in quadrature.
        geom::Curve3::Circle(circle) => {
            let (center, axis) = (circle.frame().origin(), circle.axis_unit());
            let radius = circle.radius();
            let (along, rho) = geom::Line {
                origin: center,
                dir: axis,
            }
            .height_and_distance(p);
            let radial = rho - radius;
            Some((radial.powi(2) + along.powi(2)).sqrt())
        }
        _ => None,
    }
}

/// A loop's half-edge cycle, or `None` for an empty loop (which bounds
/// nothing and can meet nothing).
fn loop_cycle_of<T: Real>(body: &Body<T>, r#loop: LoopKey) -> Option<Vec<HalfEdgeKey>> {
    body.loop_halves(r#loop).filter(|cycle| !cycle.is_empty())
}

/// The point a vertex stands at.
fn vertex_point<T: Real>(body: &Body<T>, vertex: VertexKey) -> Option<geom_core::Point3<T>> {
    body.points.get(body.vertices.get(vertex)?.point).copied()
}

/// **Tier 3′** (F1/F2): the pseudomanifold at-rest validator for
/// bodies that touch — tier 3's full local battery **plus** the global
/// coincidence census tier 3 defers, certified against the body's
/// contact records.
///
/// Structure (D1):
/// 1. Coarse-gate on tiers 1–2 (as [`validate_geometric`]).
/// 2. All of tier 3's local checks, shared verbatim
///    ([`tier3_local_checks`]) — the whole twelve-check battery in one
///    call, check 7 included through the certified quadrature, and its
///    check-7 gate is the battery-internal one (checks 1-6) rather than
///    [`validate_geometric`]'s composition.
/// 3. The **global coincidence census** (only when the local checks are
///    clean — census geometry on a locally corrupt body is cascade
///    noise, the check-7 discipline): every cross-entity position
///    coincidence among distinct entities — vertex-vertex,
///    vertex-on-face (interior), vertex-on-edge (interior), proper
///    edge-face / edge-edge crossings, and the segment-granularity
///    overlaps (edge-edge collinear, edge-on-face) reconstructed per
///    the D3 rule (see [`crate::census`] module docs). The sweeps
///    examine only the pairs whose padded boxes overlap — one C10
///    tree per entity class, the boolean edge×face sweep's own boxes
///    and pad (`escalate + 2·zero`) — and a pair the filter clears is
///    DECIDED by that definite box-disjointness answer, not skipped;
///    the exact sweep's escalations and refusals about the CARRIERS
///    of such a pair (a marginal angle between far edges, a ray walk
///    on a far coplanar vertex, a vertex in band of a line past the
///    edge's end) are therefore not raised. `census::Trees` carries
///    the derivation.
/// 4. The certification diff, both directions: every census finding
///    must be backed by a declaration
///    ([`ValidationError::UnrecordedContact`] otherwise — the
///    validator never blesses discovered contacts; F1: no
///    scan-to-bless) and every declaration must be geometrically
///    confirmed ([`ValidationError::StaleContactDeclaration`]
///    otherwise).
///
/// With `contacts` empty the census must find nothing, and 3′ ≡ tier 3
/// plus the census actually run (pinned by the acceptance suite).
///
/// Since M9-2 the census reaches beyond the exact planar sweeps: the
/// conformal face-pair arm (shared-carrier opposed-sense curved pairs
/// through the chart-region predicate), face-granularity backing from
/// face–face records, and the record certifiers (chart-region overlap
/// for a face–face record). ASM R2-b
/// consumes THIS gate (ASM-R2-SPEC-DRAFT:39-58): the records the
/// at-rest census writes for the touches between copies land in the
/// product body's [`crate::boolean::ContactRecords`] — same currency,
/// no adapter — and validate here.
///
/// # Errors
///
/// A non-empty vector of every failure found: tiers 1–2 verbatim if
/// any, else tier-3 local failures, else census/certification
/// failures in deterministic sweep order.
///
/// # What this door checks, and which door does less
///
/// **Check 7 and the census read through the certified lanes**, which is
/// why this door's bound names the certification right. It is the door a
/// certifying caller wants, and the
/// callers in the tree take it: [`AtRestBody::validate_pseudomanifold`]
/// (its census over a kept verdict, the whole door over none), which
/// is [`crate::AtRestPolicy`]'s `f64`, `Probe`, `Interval` and `Sym`
/// arms, `step-import`'s aggregate gate,
/// the `pncad` prelude's re-export and through it `pncad-py`'s
/// `Body.validate_pseudomanifold` (monomorphic at `f64`) and the tour's
/// scenes. [`validate_pseudomanifold_structural`] is the same pass holding
/// neither of the two lanes this door holds (the quadrature lane and the
/// chart-region door), and is the door a
/// [`Dual`](geom_core::Dual) body goes through the tier-3′ pass by.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub fn validate_pseudomanifold<T: geom_core::CertifiedBounds + crate::props::CertifiedPolicy>(
    body: &Body<T>,
    contacts: &crate::boolean::ContactRecords,
    tol: Tol,
) -> Result<(), Vec<ValidationError>> {
    validate_pseudomanifold_certificate(body, contacts, tol).map(|_| ())
}

/// **[`validate_pseudomanifold`] holding neither of its two lanes** — no
/// quadrature lane ([`crate::QuadLane`]) and no chart-region door
/// ([`crate::RegionLane`]) — the tier-3′ pass at every
/// [`crate::AtRestPolicy`] scalar with a bracket, a
/// [`Dual`](geom_core::Dual) included. This door is what keeps the
/// tier-3′ pass callable at a scalar that may not certify, which is the
/// capability H-R3 protects.
///
/// Two things this door does not do, each a statement about the DOOR
/// and never about the scalar it is called at — the `f64` caller of
/// this door gets exactly what the dual caller gets. **Check 7 runs
/// through the closed form alone**: a face that needs the certified
/// quadrature refuses typed ([`ValidationError::VolumeUncomputable`])
/// rather than passing unbounded, and the sign is certified through the
/// scalar's own interval re-derivation as at the certified door
/// ([`validate_geometric_structural`] says more). **The census examines no
/// chart-region candidate and backs no crossing by a declared pair**:
/// the pass hands the census no region door, so its two chart-region
/// arms refuse rather than examine — the conformal face-pair arm on
/// every same-key opposed-sense curved pair, and the record
/// confirm arm on every patch record whose pair passes Door 1 — each
/// as [`ValidationError::CensusLaneUnsupported`] naming the pair; and
/// it confirms no face pair, so the planar face-pair arm finds none and
/// every meeting of the cells bounding a seat is read and reported as
/// [`ValidationError::UnrecordedContact`] where [`validate_pseudomanifold`]
/// confirms the seat's pair and lets it answer for those inside its
/// overlap's closure, with the declaration in hand. The declaration is not found wrong; it is not
/// read.
///
/// # Errors
///
/// As [`validate_pseudomanifold`], plus the closed form's typed refusal
/// at check 7, plus the census's
/// `CensusLaneUnsupported` on every conformal candidate and every
/// Door-1-verified patch record, and an `UnrecordedContact` on every
/// meeting a confirmed pair would have answered for.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub fn validate_pseudomanifold_structural<
    T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy,
>(
    body: &Body<T>,
    contacts: &crate::boolean::ContactRecords,
    tol: Tol,
) -> Result<(), Vec<ValidationError>> {
    validate_pseudomanifold_certificate_structural(body, contacts, tol).map(|_| ())
}

/// **[`validate_pseudomanifold`], handing back the certificate its
/// check 7 decided on** — the tier-3′ door's certificate form, and
/// [`validate_geometric_certificate`]'s claim verbatim one tier up: the
/// same pass, the same verdicts, and one certified walk per SOLID,
/// which is check 7's subject, each stopped at the round where that
/// solid's SIGN is certain.
///
/// **A SIGN, and the number on request.** What comes back is a
/// [`crate::SignCertificate`], the per-solid walks assembled into
/// face-arena order, whatever the body's solid count — so a body of
/// several solids pays one read of each face and no further
/// arena-wide one. A caller that wants the number calls
/// [`crate::SignCertificate::measure`], which pays only the
/// rounds the check did not, and whose `Ok` under a resolution is
/// bit-identical to [`crate::mass_properties`] on the same body at the
/// same `tol` and resolution wherever no face stood past it.
///
/// **This door is the one the import path pays.** `step-import`'s
/// aggregate gate runs it over every assembled body and continues the
/// certificate for the enclosure it ships, so the cost of the number is
/// spelled at that call site rather than folded into the gate.
///
/// # Errors
///
/// As [`validate_pseudomanifold`].
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub fn validate_pseudomanifold_certificate<
    'b,
    T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
>(
    body: &'b Body<T>,
    contacts: &crate::boolean::ContactRecords,
    tol: Tol,
) -> Result<crate::props::SignCertificate<'b, T>, Vec<ValidationError>> {
    let lanes = CertifiedLanes::<T>::held();
    pseudomanifold_certificate_via(body, contacts, tol, Some(lanes.quad), Some(lanes.region))
}

/// [`validate_pseudomanifold_structural`]'s certificate form — the
/// [`crate::SignCertificate`] its closed-form check 7 decided on.
///
/// **At a [`Dual`](geom_core::Dual) this is where the difference from
/// [`validate_geometric_certificate`] shows.** The certified door is
/// bounded on `CertifiedBounds`, so a dual cannot form it at all (the
/// `compile_fail` guarantee); this one holds none of the three lanes
/// [`validate_pseudomanifold_structural`] names — the quadrature's
/// absence is the one the certificate shows: the closed form answers,
/// and a face that needs the quadrature refuses TYPED rather than
/// passing unbounded. So a certificate handed back at a dual is a
/// closed-form body's: every face finished at round 0, its pads `0`,
/// and its continuation the fold of what it already holds. The region door's absence
/// shows in the error vector, at every scalar, exactly as at the
/// `()`-returning twin.
///
/// # Errors
///
/// As [`validate_pseudomanifold_structural`].
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
pub fn validate_pseudomanifold_certificate_structural<
    'b,
    T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy,
>(
    body: &'b Body<T>,
    contacts: &crate::boolean::ContactRecords,
    tol: Tol,
) -> Result<crate::props::SignCertificate<'b, T>, Vec<ValidationError>> {
    pseudomanifold_certificate_via(body, contacts, tol, None, None)
}

/// **The bar a finished body's gate paid on its contact records**
/// ([`AtRestBody::bar`]; `[topology.tiers]`: a result "names the bar it
/// paid (tier 3, or 3′) rather than letting one verdict mean both").
///
/// A deciding door's gate raises one kind of meeting its records do not
/// state: the coincidences tier 3 finds, two edges leaving a vertex
/// along one carrier, which it refuses unrecorded. It searches for no
/// other
/// (`work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`),
/// so tier 3′ here is tier 3′ over what the body holds and those
/// coincidences and, at a `⊔`, between its arrivals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    /// **Tier 3.** The body holds no record the census confirmed
    /// against a search: either it holds none and nothing was read past
    /// tier 3, or at least one record it holds is held on its citation
    /// alone, the census having no lane that reads its pair.
    Tier3,
    /// **Tier 3′ over its records.** The census read every record the
    /// body holds and confirmed each; at a `⊔` of two arrivals or more,
    /// it also decided every meeting between two arrivals.
    Tier3Prime,
}

impl Bar {
    /// **A deciding door's gate's**, from its reading of the records it
    /// was handed, `holds_none` where it was handed none. It takes the
    /// reading, so no bar is named before the records are read.
    fn of_gate(holds_none: bool, read: &crate::census::Confirmation) -> Self {
        if holds_none || !read.no_lane.is_empty() {
            Self::Tier3
        } else {
            Self::Tier3Prime
        }
    }

    /// **A `⊔`'s gate's**, from its reading of what the arrivals
    /// carried (`carried_none` where they carried none) and from the
    /// census it ran between them, `joined` arrivals: tier 3′ only where every carried record confirmed, the
    /// census had something to decide (two arrivals, or a record), and
    /// it left no finding. It takes the census's finished report, so a
    /// join's bar cannot be named ahead of the reading that decides it,
    /// which is how one came to stand beside an undecided meeting.
    fn of_join(
        carried_none: bool,
        read: &crate::census::Confirmation,
        census: &crate::census::RecordedAtRest,
        joined: usize,
    ) -> Self {
        let decided = joined >= 2 || !carried_none;
        if decided && read.no_lane.is_empty() && census.findings.is_empty() {
            Self::Tier3Prime
        } else {
            Self::Tier3
        }
    }
}

/// **A finished body at a scalar with certification rights**, and tier
/// 3's verdict on it kept beside it — so a tier-3′ pass over the same
/// body pays the census alone — with the certificate its check 7
/// decided on, so a reader measures it through the rounds the gate ran
/// ([`AtRestBody::measure`]).
///
/// **It keeps that certificate's quadrature runs alive**, one per face
/// at the round check 7 stopped at, for as long as the body is held:
/// they are what a measurement continues from, and the only place they
/// exist once the finish returns. They are shared (`Arc`), so a clone of
/// the finished body does not copy them, and [`AtRestBody::into_body`]
/// drops them with the verdict.
///
/// It is constructed by the certifying scalars' [`AtRestPolicy::finish`]
/// (`[topology.tiers]`), which runs [`validate_geometric`] and keeps its
/// `Ok`, and from finished bodies alone: their move
/// ([`AtRestBody::moved_by`]) and a `⊔` of them
/// ([`crate::Assembled::carries_its_arrivals`]), which carry verdicts a
/// finish derived; a scalar without certification rights cannot construct one
/// (its finished type is [`crate::Replay`]). Nothing else can reach
/// inside: the body is read through [`Deref`](core::ops::Deref) and
/// never borrowed mutably, and [`AtRestBody::into_body`] hands it back
/// only by giving up the verdict. So a kept verdict is carried only to
/// the body it was derived on, to that body's image under an isometry
/// (moved with it through `finish::moved_kept`, the one door every mover
/// of a kept verdict goes through: this body's move, a `⊔` arrival's graft
/// at its motion, and a `⊔` replay's move), and into a `⊔`'s graft beside
/// other arrivals, re-keyed to the cells the graft minted for its own.
///
/// The verdict needs no tolerance beside it: [`Tol`] is the run's one
/// committed-ε witness, so the tolerance a later door is handed is the
/// one the gate ran at. **It does not carry the symbolic session**: at
/// `Sym<T>` a decision reads the thread's `geom_core::sym` session,
/// whose budget and rules decide which margins discharge as exact, so a
/// verdict kept under one session and read under another is the first
/// session's verdict (no caller does that today).
///
/// [`AtRestPolicy::finish`]: crate::AtRestPolicy::finish
///
/// **Nothing outside the gate pairs a body with records and calls the
/// pair finished.** The fields are private, so no literal builds one:
///
/// ```compile_fail,E0451
/// let body: topo::Body<f64> = topo::Body::new();
/// let records = topo::ContactRecords::default();
/// let _ = topo::AtRestBody { body, records };
/// ```
///
/// and the constructors behind `finish` and `finish_assembled` are the
/// crate's own:
///
/// ```compile_fail,E0624
/// let body: topo::Body<f64> = topo::Body::new();
/// let _ = topo::AtRestBody::validate(topo::Built::of(body), geom_core::Tol::witness());
/// ```
///
/// ```compile_fail,E0624
/// let assembled = topo::Assembled::<f64>::new(
///     topo::Body::new(),
///     topo::ContactRecords::default(),
///     std::sync::Arc::new(|_| None),
/// );
/// let _ = topo::AtRestBody::validate_assembled(assembled, geom_core::Tol::witness());
/// ```
///
/// A finished body's records change only in what they cite
/// ([`crate::FinishedBody::try_recite`]); no door hands one a record its
/// gate did not read:
///
/// ```compile_fail,E0599
/// fn add(body: &mut topo::AtRestBody<f64>, record: topo::Cited<topo::Contact>) {
///     body.records_mut().extend([record]);
/// }
/// ```
///
/// **A sweep leaf's finish record** (`AtRestPolicy::leaf`, the box
/// scalars' switch): at `f64` and `Probe` a door behind the switch (the
/// sweep doors, the twist, the mirror, the `⊔` graft) finishes its leaf
/// where it builds it, with the finish's decisions held off that node's
/// verdict log and kept here, and the one taker door ([`crate::take`])
/// relogs them where it takes the body. The box scalars' leaf is tier 2
/// alone and its taker finishes it there, logged (a `⊔`'s gate once per
/// value, relogged at each take), so both lanes log the finish at the
/// taker (`docs/predicate-dimension-audit.md` F34).
#[derive(Clone)]
pub struct AtRestBody<T: crate::props::AtRestPolicy> {
    body: Body<T>,
    records: crate::boolean::ContactRecords,
    bar: Bar,
    sign: std::sync::Arc<crate::props::KeptSign<T>>,
    /// Tier 3's per-entity facts ([`crate::Tier3Facts`]).
    facts: std::sync::Arc<crate::Tier3Facts<T>>,
    held: Option<std::sync::Arc<geom_core::k_stats::Recorded>>,
}

// bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's roster,
// or a pass those doors share
impl<T: crate::props::CertifiedPolicy<Finished = AtRestBody<T>> + geom_core::CertifiedBounds>
    AtRestBody<T>
{
    /// **[`validate_geometric`] over `body`, keeping the verdict** — the
    /// certifying scalars' [`crate::AtRestPolicy::finish`]. Every decision
    /// it takes is a check ([`geom_core::k_stats::checking`]): it reads a
    /// body already built, so another sign can only refuse it.
    ///
    /// # Errors
    ///
    /// As [`validate_geometric`], verbatim; the body is dropped with the
    /// refusal.
    pub(crate) fn validate(
        built: crate::finish::Built<T>,
        tol: Tol,
    ) -> Result<Self, Vec<ValidationError>> {
        crate::finish::count_finish();
        let crate::finish::Built { body, records } = built;
        let (sign, facts, handed) = geom_core::k_stats::checking(|| {
            kept_via(
                structural_via(&body, tol, StructuralPhase::BeforeCertifiedCheck7),
                || validate_geometric_certified(&body, tol),
            )
            .map(|(certificate, facts, handed)| (certificate.into_parts(), facts, handed))
        })?;
        // The records, each read where it lies: one the census read and
        // did not confirm refuses; one no lane reads is held on its
        // citation, and the bar says so. Each coincidence tier 3 handed
        // on is backed by a record, whose confirmation reads its sides,
        // or refuses. The confirm is a check like tier 3's.
        let band = linear_band(tol)?;
        let mut read = geom_core::k_stats::checking(|| {
            crate::census::confirm_only(
                &body,
                &records,
                band,
                Some(CertifiedLanes::<T>::held().region),
            )
        });
        read.refused.extend(crate::census::unbacked(
            &body,
            &handed.into_pairs(),
            &records.edge_edge().collect::<Vec<_>>(),
        ));
        if !read.refused.is_empty() {
            return Err(read.refused);
        }
        let bar = Bar::of_gate(records.is_empty(), &read);
        Ok(Self {
            body,
            records,
            bar,
            sign: std::sync::Arc::new(sign),
            facts: std::sync::Arc::new(facts),
            held: None,
        })
    }

    /// **A `⊔`'s tier 3, carried from its arrivals**
    /// ([`Self::validate_assembled`]): check 7's certificate assembled from
    /// each arrival's runs, re-keyed into the graft, through
    /// [`crate::SignCertificate::assembled`], which checks they share one
    /// band, tolerance and lane and partition the graft's face arena; and
    /// tier 3's facts, each arrival's re-keyed into the graft, side by
    /// side. Every arrival was finished at the run's one tolerance, the
    /// gate's `tol`, and so at its `band`; the assembly asserts it.
    fn carried(
        body: &Body<T>,
        band: Band,
        tol: Tol,
        kept: Vec<crate::finish::KeptArrival<T>>,
    ) -> (crate::props::KeptSign<T>, crate::Tier3Facts<T>) {
        // The gate's own lane, as its derive arm reads it
        // (`validate_geometric_certified`); every arrival was finished by
        // this scalar's gate through the same lane, and the assembly
        // asserts each part's against it.
        let quad = Some(CertifiedLanes::<T>::held().quad);
        let mut facts = crate::Tier3Facts::default();
        let mut parts = Vec::with_capacity(kept.len());
        for arrival in kept {
            parts.push(arrival.sign.of(body));
            facts.absorb(arrival.facts);
        }
        let sign =
            crate::props::SignCertificate::assembled(body, band, tol, quad, parts).into_parts();
        (sign, facts)
    }

    /// **Tier 3 over a `⊔`'s graft, carried or derived, then its census
    /// as the deciding operation** ([`crate::census::record_at_rest`]).
    /// Tier 3 is carried from the arrivals where every one came finished
    /// (`Arrivals::carries`, [`Self::carried`]) and derived over the graft
    /// otherwise; the census runs after either. The certifying
    /// scalars' [`crate::AtRestPolicy::finish_assembled`]. The finished
    /// body holds the records its arrivals carried and each touch the
    /// census recorded between two of them; what the census reports
    /// besides is handed back, and none of it refuses.
    ///
    /// # Errors
    ///
    /// As [`validate_geometric`], verbatim, and the band's.
    pub(crate) fn validate_assembled(
        assembled: crate::finish::Assembled<T>,
        tol: Tol,
    ) -> Result<crate::finish::Censused<T>, Vec<ValidationError>> {
        let crate::finish::Assembled {
            body,
            carried,
            arrivals,
        } = assembled;
        let band = linear_band(tol)?;
        // Tier 3 is local (`validate_geometric`), and a disjoint graft
        // shares no cell between arrivals, so where every arrival came
        // finished (`Arrivals::carries`, at the run's one tolerance, the
        // gate's) the graft's tier 3 is theirs: carried, none of it
        // derived again. Otherwise it is derived.
        let (arrivals, kept) = arrivals.into_parts();
        let carried_verdict = kept.map(|kept| Self::carried(&body, band, tol, kept));
        let (sign, facts) = match carried_verdict {
            Some(verdict) => verdict,
            None => {
                crate::finish::count_finish();
                let (sign, facts, handed) = geom_core::k_stats::checking(|| {
                    kept_via(
                        structural_via(&body, tol, StructuralPhase::BeforeCertifiedCheck7),
                        || validate_geometric_certified(&body, tol),
                    )
                    .map(|(certificate, facts, handed)| (certificate.into_parts(), facts, handed))
                })?;
                // The census below finds every overlap, each coincidence
                // tier 3 handed on among them, and reports an unrecorded
                // one as a finding at `Bar::Tier3` without refusing it, as
                // it reports every meeting it finds here. A carried
                // verdict hands on none: each arrival's own gate took its
                // coincidences, and a disjoint graft ties no new vertex.
                handed.left_to_the_gate();
                (sign, facts)
            }
        };
        let region = CertifiedLanes::<T>::held().region;
        // What the arrivals carried in, confirmed where the graft put it
        // as a deciding door's gate confirms its own: a record that does
        // not confirm here is the graft's defect, and refuses. A check,
        // as there.
        let read = geom_core::k_stats::checking(|| {
            crate::census::confirm_only(&body, &carried, band, Some(region))
        });
        if !read.refused.is_empty() {
            return Err(read.refused);
        }
        let recorded = crate::census::record_at_rest(
            &body,
            &carried,
            |records| crate::census::census_and_certify(&body, records, band, tol, Some(region)),
            &|solid| arrivals.get(&solid).copied(),
        );
        let joined = arrivals
            .values()
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let bar = Bar::of_join(carried.is_empty(), &read, &recorded, joined);
        // A record the census minted beside a finding is still a touch
        // it decided, with its row, and is held; what the findings take
        // away is the bar ([`crate::census::RecordedAtRest::records`]).
        let mut records = carried;
        records.extend(recorded.records.rows().iter().cloned());
        // The census numbers the rows it hands back from 0 and the
        // arrivals' records cite their arrival, so every row a record
        // cites is one of them.
        if let Some(k) = records.cites_past(recorded.rows.len()) {
            unreachable!(
                "a `⊔`'s record cites row {k}, though its census returns {}",
                recorded.rows.len()
            );
        }
        Ok(crate::finish::Censused {
            body: Self {
                body,
                records,
                bar,
                sign: std::sync::Arc::new(sign),
                facts: std::sync::Arc::new(facts),
                held: None,
            },
            rows: recorded.rows,
            findings: recorded.findings,
        })
    }
}

impl<T: crate::props::AtRestPolicy> AtRestBody<T> {
    /// **Its contact records**: the ones its gate confirmed
    /// ([`crate::FinishedBody::records`]).
    #[must_use]
    pub fn records(&self) -> &crate::boolean::ContactRecords {
        &self.records
    }

    /// **The bar its gate paid on its records** ([`Bar`]). A move's
    /// image is named no higher than its source
    /// (`Self::at_the_bar_of`).
    #[must_use]
    pub const fn bar(&self) -> Bar {
        self.bar
    }

    /// This body, the image of `source` under an isometry and finished
    /// again where it stands, named no higher than `source` and no
    /// higher than its own gate read of a record.
    ///
    /// The source bounds it from above: the image's gate reads the
    /// records again but does not see what a `⊔`'s census decided
    /// between the source's arrivals, so it can name tier 3′ where the
    /// source names tier 3.
    ///
    /// Its own gate bounds it where it held a record on its citation:
    /// nothing shows that a record the source's gate confirmed cannot
    /// read as no lane's where the image stands (a lane is chosen on
    /// relations decided in a band, and the image's coordinates are the
    /// source's moved in floating point), and a body is never named
    /// above what its own gate read of its records.
    ///
    /// An image that holds no record read nothing lower: its gate names
    /// tier 3 only because it was handed none, as its source was, and
    /// what the source's bar says beyond that (a `⊔`'s census between
    /// arrivals that touch nowhere) an isometry does not change. It
    /// takes the source, not a bar, so no caller names a bar no gate
    /// computed.
    pub(crate) fn at_the_bar_of(self, source: &Self) -> Self {
        let own = if self.records.is_empty() {
            source.bar
        } else {
            self.bar
        };
        let bar = match (own, source.bar) {
            (Bar::Tier3Prime, Bar::Tier3Prime) => Bar::Tier3Prime,
            (Bar::Tier3, _) | (_, Bar::Tier3) => Bar::Tier3,
        };
        Self { bar, ..self }
    }

    /// This body as a gate that held one of its records on its citation
    /// would name it: a row's stand-in for such an image.
    #[cfg(test)]
    pub(crate) fn named_tier_3_for_tests(self) -> Self {
        Self {
            bar: Bar::Tier3,
            ..self
        }
    }

    /// **Maps its records' citations**
    /// ([`crate::ContactRecords::try_recited`]): each record keeps its
    /// two cells, which are what the gate confirmed, and cites what `f`
    /// makes of each citation. A citation names a row or a record of the
    /// op that holds the body, so a holder that renumbers those re-cites
    /// here. A refusal leaves it as it was.
    ///
    /// # Errors
    ///
    /// As [`crate::ContactRecords::try_recited`].
    pub(crate) fn try_recite<E>(
        &mut self,
        f: impl FnMut(crate::Backing) -> Result<Vec<crate::Backing>, E>,
        uncited: impl FnOnce(usize) -> E,
    ) -> Result<(), E> {
        self.records = self.records.clone().try_recited(f, uncited)?;
        Ok(())
    }

    /// **This finished body holding its finish's record** for the taker
    /// that takes it ([`crate::take`]): the sweep leaf's switch at the
    /// point scalars (F34).
    pub(crate) fn holding(self, record: geom_core::k_stats::Recorded) -> Self {
        Self {
            held: Some(std::sync::Arc::new(record)),
            ..self
        }
    }

    /// **This finished body under an isometry**, finished
    /// ([`crate::FinishedBody::moved`]): the body's data mapped with every
    /// certificate carried, check 7's kept certificate moved with it, the
    /// held finish record carried, and every family not up to isometry
    /// asked again of the image. `finish` is the one place a verdict is
    /// derived; this derives none.
    ///
    /// # Errors
    ///
    /// [`crate::MoveError::Map`] where the data map refuses.
    /// [`crate::MoveError::NotFinished`] holding the session-box finding,
    /// or the band's where the tolerance forms none, beside completion's
    /// refusal of a row the image derives again: a reflection's rows
    /// ([`crate::mirror`] drops them) and a stretched line's net rows.
    pub fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, crate::MoveError>
    where
        T: crate::props::AtRestPolicy,
    {
        // Logged, at every scalar: the finish is carried, and nothing
        // else asks the image (`FinishedBody::MOVE_LOGS_ITS_ASK`).
        let body = crate::finish::moved_and_asked(&self.body, iso, true, tol)?;
        let (sign, facts) = crate::finish::moved_kept(&self.sign, &self.facts, &self.body, iso)
            .map_err(crate::MoveError::Map)?;
        Ok(Self {
            body,
            records: self.records.clone(),
            bar: self.bar,
            sign: std::sync::Arc::new(sign),
            facts: std::sync::Arc::new(facts),
            held: self.held.clone(),
        })
    }

    /// **Its kept certificate's reference points**, in run order: where
    /// each face's flux is read about. A row compares a carried
    /// certificate's against one derived on the same body, to see that
    /// what was kept moved with the body.
    #[cfg(any(test, feature = "test-support"))]
    #[doc(hidden)]
    #[must_use]
    pub fn kept_reference_points(&self) -> Vec<geom_core::Point3<T>> {
        self.sign.reference_points()
    }

    /// **Its tier-3 verdict, for a `⊔`'s gate to carry**
    /// ([`crate::FinishedBody::kept_verdict`]).
    pub(crate) fn kept_verdict(&self) -> crate::finish::KeptVerdict<T>
    where
        T: crate::props::AtRestPolicy,
    {
        crate::finish::KeptVerdict {
            sign: std::sync::Arc::clone(&self.sign),
            facts: std::sync::Arc::clone(&self.facts),
            held: self.held.clone(),
        }
    }

    /// **This body with tier 3's facts on it**: what the embedding
    /// question takes ([`crate::clearance::embedded`]).
    #[must_use]
    pub fn geometric(&self) -> crate::Geometric<'_, T> {
        crate::Geometric::new(&self.body, std::sync::Arc::clone(&self.facts))
    }

    /// **Relogs the held finish record** into this thread's open frame:
    /// the taker's half of [`AtRestBody::holding`]. Nothing where none is
    /// held.
    pub(crate) fn relog_held(&self) {
        if let Some(record) = &self.held {
            geom_core::k_stats::relog(record);
        }
    }

    /// The body, the verdict given up.
    #[must_use]
    pub fn into_body(self) -> Body<T> {
        self.body
    }

    /// **The body measured under `question` through its finish's
    /// certificate**: [`crate::SignCertificate::measure`] continued from
    /// the rounds check 7 took, so it pays only the rounds the gate did
    /// not run. The certificate is left as it was, so each call continues
    /// from the gate's rounds; its band is `Band::linear` of the finish's
    /// `tol`, and its lane the certified quadrature.
    ///
    /// The question is a new one on a surface the gate already read, so
    /// its budget is spent past the gate's rounds: `Budget::readings(1)`
    /// buys a reading's worth of refinement here, and none at
    /// [`crate::mass_properties`], which spends it reading the surface.
    ///
    /// # Errors
    ///
    /// As [`crate::SignCertificate::measure`].
    pub fn measure(
        &self,
        question: crate::Question<T>,
    ) -> Result<crate::MassMeasurement<T>, crate::MassPropsError>
    where
        T: geom_core::Bounds,
    {
        self.sign.of(&self.body).measure(question)
    }

    /// **[`validate_pseudomanifold`] over this body**, the same pass with
    /// the same verdicts, with the local battery taken from the kept
    /// verdict rather than run again.
    ///
    /// The tier-1/2 gate and the battery are already known clean:
    /// [`validate_geometric`] passed on these bits, and the battery
    /// [`validate_pseudomanifold`] runs is the same twelve checks through
    /// the same lanes. The two gate check 7 differently (the door
    /// roster's difference), and a gate only decides which refusals a
    /// failing body reports: on a body every check passes, both run every
    /// check through the lanes [`CertifiedLanes::held`] spells once for
    /// both doors. So what is left is the census.
    ///
    /// # Errors
    ///
    /// As [`validate_pseudomanifold`].
    // bounds: at-rest — 2026-09-02, the certified at-rest validator: a door of the module doc's
    // roster, or a pass those doors share
    pub fn validate_pseudomanifold(
        &self,
        contacts: &crate::boolean::ContactRecords,
        tol: Tol,
    ) -> Result<(), Vec<ValidationError>>
    where
        T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
    {
        census_verdict(
            &self.body,
            contacts,
            linear_band(tol)?,
            tol,
            Some(CertifiedLanes::<T>::held().region),
        )
    }
}

/// The advice a refusal that meets construction scaffolding in a body
/// ends in.
pub const SCAFFOLDING_RECOURSE: &str = "finish that edit first";

/// What every door refusing an inside-out operand says after naming the
/// operand: true of a solid check 7 decides negative, of a shell check 10
/// finds bounding negative material, and of a solid a ray reads
/// inside-out.
pub const INSIDE_OUT_REFUSAL: &str = concat!(
    "is inside-out, as a whole or in one of its shells, so faces there point into its \
     material and bound negative volume, and it is refused. Recourse: ",
    crate::solid_contain::inside_out_recourse!()
);

#[cfg(any(test, feature = "test-support"))]
impl AtRestBody<f64> {
    /// **Where this finished body and `other` differ**: the body's every
    /// stored record ([`crate::copy_out::stored_differences`]), and the
    /// finish's own products, each by its `Debug` (an `f64` prints its
    /// bits), the facts `Debug` on this type leaves out included.
    #[must_use]
    pub fn finished_differences(&self, other: &AtRestBody<f64>) -> Vec<String> {
        let Self {
            body,
            records,
            bar,
            sign,
            facts,
            held,
        } = self;
        let mut out = crate::copy_out::stored_differences(body, &other.body);
        let mut differ = |name: &str, a: String, b: String| {
            if a != b {
                out.push(format!("finish: {name}"));
            }
        };
        differ(
            "records",
            format!("{records:?}"),
            format!("{:?}", other.records),
        );
        differ("bar", format!("{bar:?}"), format!("{:?}", other.bar));
        differ(
            "sign",
            format!("{:?}", sign.of(body)),
            format!("{:?}", other.sign.of(&other.body)),
        );
        differ("facts", format!("{facts:?}"), format!("{:?}", other.facts));
        differ("held", format!("{held:?}"), format!("{:?}", other.held));
        out
    }
}

impl<T: crate::props::AtRestPolicy> fmt::Debug for AtRestBody<T> {
    /// The body, its certificate as [`crate::SignCertificate`]'s render
    /// reads it over this body, and whether it holds a finish record.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            body,
            records,
            bar,
            sign,
            held,
            facts: _,
        } = self;
        f.debug_struct("AtRestBody")
            .field("body", body)
            .field("records", records)
            .field("bar", bar)
            .field("sign", &sign.of(body))
            .field("held", &held.is_some())
            .finish()
    }
}

impl<T: crate::props::AtRestPolicy> core::ops::Deref for AtRestBody<T> {
    type Target = Body<T>;

    fn deref(&self) -> &Body<T> {
        &self.body
    }
}

/// The tier-3′ pass with its two lanes as arguments — the shared
/// body of the certified door and its `_structural` twin. The region
/// lane is the census's: `None` is the census's own typed refusal at
/// its two chart-region arms
/// ([`ValidationError::CensusLaneUnsupported`]) and a `false` at the
/// crossing rung's backing consult — the `_structural` twin's path,
/// and a [`Dual`](geom_core::Dual)'s only one.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: a tier-3' pass reaching
// census::census_and_certify under 2026-07-29 (M5 PR 8), the driver amendment
fn pseudomanifold_certificate_via<
    'b,
    T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy,
>(
    body: &'b Body<T>,
    contacts: &crate::boolean::ContactRecords,
    tol: Tol,
    quad_lane: Option<T::QuadLane>,
    region: Option<T::RegionLane>,
) -> Result<crate::props::SignCertificate<'b, T>, Vec<ValidationError>> {
    validate_closed(body)?;
    let band = linear_band(tol)?;
    // Tier 3's gate, then its local battery, verbatim: neither reads a
    // contact record, so with empty records 3′ is tier 3 exactly. The
    // records are the census's. The session box is tier 3's first
    // predicate ([`structural_via`]), so a body past it refuses here as
    // there, and a tier-3′ pass records the one decision a finish then a
    // census over a kept verdict records.
    crate::session_box::in_session_box(body, band)?;
    let (errors, certificate) = tier3_local_checks(body, tol, quad_lane);
    if !errors.is_empty() {
        return Err(errors);
    }
    census_verdict(body, contacts, band, tol, region)?;
    Ok(certificate_of_a_clean_verdict(certificate))
}

/// **Tier 3′'s census over a body whose battery is clean** — the one
/// tail of both tier-3′ paths: [`pseudomanifold_certificate_via`] after
/// its own battery, and [`AtRestBody::validate_pseudomanifold`] over a
/// kept verdict.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: the census tail both tier-3' paths
// end in, reaching census::census_and_certify under 2026-07-29 (M5 PR 8), the driver amendment
fn census_verdict<T: geom_core::Decide + crate::props::AtRestPolicy + geom_core::Bounds>(
    body: &Body<T>,
    contacts: &crate::boolean::ContactRecords,
    band: Band,
    tol: Tol,
    region: Option<T::RegionLane>,
) -> Result<(), Vec<ValidationError>> {
    let errors = crate::census::census_and_certify(body, contacts, band, tol, region);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// `Band::linear(tol)`, its refusal as the verdict vector every door
/// returns it in.
fn linear_band(tol: Tol) -> Result<Band, Vec<ValidationError>> {
    Band::linear(tol).map_err(|error| vec![ValidationError::Band { error }])
}

/// **The certified lanes, spelled once**: the quadrature checks 7 and 10
/// decide through, and the chart-region
/// door the census's two chart-region arms examine through. The
/// certified doors read their lanes here, so the tier-3 verdict
/// [`AtRestBody`] keeps and the tier-3′ pass that reads it hold the same
/// lanes by construction.
struct CertifiedLanes<T: geom_core::Certifies> {
    quad: crate::props::QuadLane<T>,
    region: crate::chart_region::RegionLane<T>,
}

// bounds: at-rest — 2026-09-02, the certified at-rest validator: CertifiedLanes::held, the one
// spelling of the certified lanes the doors hold
impl<T: geom_core::Certifies + geom_core::CertifiedBounds> CertifiedLanes<T> {
    fn held() -> Self
    where
        T: geom_brep::ScalarLanes,
    {
        Self {
            quad: crate::props::QuadLane::certified(),
            region: crate::chart_region::RegionLane::certified(),
        }
    }
}

/// The endpoint points of an edge in `he_plus` forward order, or `None`
/// on (tier-1-impossible) unresolvable links.
fn edge_endpoints<T: Real>(
    body: &Body<T>,
    he_plus: HalfEdgeKey,
) -> Option<(geom_core::Point3<T>, geom_core::Point3<T>)> {
    let plus = body.half_edges.get(he_plus)?;
    let end_vertex = body.half_edge_end(he_plus)?;
    let p_start = *body.points.get(body.vertices.get(plus.start)?.point)?;
    let p_end = *body.points.get(body.vertices.get(end_vertex)?.point)?;
    Some((p_start, p_end))
}

#[cfg(test)]
std::thread_local! {
    /// Whole-body tier-1 derivations run on this thread, counted under
    /// `cfg(test)` (`edge_join::join_door::a_join_sweeps_tier_1_once_however_many_it_joins`).
    pub(crate) static TIER1_DERIVATIONS: core::cell::Cell<usize> =
        const { core::cell::Cell::new(0) };
}

/// The tier-1 pass pipeline (see [`validate`] and the module docs).
fn tier1<T: Real>(body: &Body<T>) -> Tier1Report {
    #[cfg(test)]
    TIER1_DERIVATIONS.with(|n| n.set(n.get() + 1));
    let mut errors = Vec::new();

    // Reference/ownership counters, filled by pass 1 and consumed by the
    // later passes. Only keys that resolve are counted; dangling keys are
    // reported in pass 1 and count toward nothing.
    let mut shell_owners: SecondaryMap<_, (usize, _)> = SecondaryMap::new();
    let mut face_owners: SecondaryMap<_, (usize, _)> = SecondaryMap::new();
    let mut loop_owners: SecondaryMap<_, (usize, _)> = SecondaryMap::new();
    let mut vertex_incidence: SecondaryMap<VertexKey, usize> = SecondaryMap::new();
    let mut vertex_empty_loops: SecondaryMap<VertexKey, usize> = SecondaryMap::new();
    let mut point_refs: SecondaryMap<_, usize> = SecondaryMap::new();
    let mut curve_refs: SecondaryMap<_, usize> = SecondaryMap::new();
    let mut surface_refs: SecondaryMap<_, usize> = SecondaryMap::new();

    // ------------------------------------------------------------------
    // Pass 1: reference resolution, solids → shells → faces → loops →
    // half-edges → edges → vertices; within an entity, field-declaration
    // order.
    // ------------------------------------------------------------------
    for (solid_key, solid) in body.solids.iter() {
        for &shell in &solid.shells {
            if body.shells.contains_key(shell) {
                count_owner(&mut shell_owners, shell, solid_key);
            } else {
                errors.push(ValidationError::DanglingTopology {
                    from: EntityId::Solid(solid_key),
                    to: EntityId::Shell(shell),
                });
            }
        }
    }
    for (shell_key, shell) in body.shells.iter() {
        for &face in &shell.faces {
            if body.faces.contains_key(face) {
                count_owner(&mut face_owners, face, shell_key);
            } else {
                errors.push(ValidationError::DanglingTopology {
                    from: EntityId::Shell(shell_key),
                    to: EntityId::Face(face),
                });
            }
        }
        if !body.solids.contains_key(shell.solid) {
            errors.push(ValidationError::DanglingTopology {
                from: EntityId::Shell(shell_key),
                to: EntityId::Solid(shell.solid),
            });
        }
    }
    for (face_key, face) in body.faces.iter() {
        if body.surfaces.contains_key(face.surface) {
            count_ref(&mut surface_refs, face.surface);
        } else {
            errors.push(ValidationError::DanglingGeometry {
                from: EntityId::Face(face_key),
                to: GeomRef::Surface(face.surface),
            });
        }
        for loop_ in face.loop_keys() {
            if body.loops.contains_key(loop_) {
                count_owner(&mut loop_owners, loop_, face_key);
            } else {
                errors.push(ValidationError::DanglingTopology {
                    from: EntityId::Face(face_key),
                    to: EntityId::Loop(loop_),
                });
            }
        }
        if !body.shells.contains_key(face.shell) {
            errors.push(ValidationError::DanglingTopology {
                from: EntityId::Face(face_key),
                to: EntityId::Shell(face.shell),
            });
        }
    }
    for (loop_key, loop_) in body.loops.iter() {
        match loop_.boundary {
            LoopBoundary::Empty { vertex } => {
                if body.vertices.contains_key(vertex) {
                    count_ref(&mut vertex_empty_loops, vertex);
                } else {
                    errors.push(ValidationError::DanglingTopology {
                        from: EntityId::Loop(loop_key),
                        to: EntityId::Vertex(vertex),
                    });
                }
            }
            LoopBoundary::Cycle { first } => {
                if !body.half_edges.contains_key(first) {
                    errors.push(ValidationError::DanglingTopology {
                        from: EntityId::Loop(loop_key),
                        to: EntityId::HalfEdge(first),
                    });
                }
            }
        }
        if !body.faces.contains_key(loop_.face) {
            errors.push(ValidationError::DanglingTopology {
                from: EntityId::Loop(loop_key),
                to: EntityId::Face(loop_.face),
            });
        }
    }
    for (he_key, he) in body.half_edges.iter() {
        if !body.edges.contains_key(he.edge) {
            errors.push(ValidationError::DanglingTopology {
                from: EntityId::HalfEdge(he_key),
                to: EntityId::Edge(he.edge),
            });
        }
        if body.vertices.contains_key(he.start) {
            count_ref(&mut vertex_incidence, he.start);
        } else {
            errors.push(ValidationError::DanglingTopology {
                from: EntityId::HalfEdge(he_key),
                to: EntityId::Vertex(he.start),
            });
        }
        if !body.loops.contains_key(he.parent_loop) {
            errors.push(ValidationError::DanglingTopology {
                from: EntityId::HalfEdge(he_key),
                to: EntityId::Loop(he.parent_loop),
            });
        }
        for link in [he.next, he.prev] {
            if !body.half_edges.contains_key(link) {
                errors.push(ValidationError::DanglingTopology {
                    from: EntityId::HalfEdge(he_key),
                    to: EntityId::HalfEdge(link),
                });
            }
        }
    }
    for (edge_key, edge) in body.edges.iter() {
        for slot in [edge.he_plus, edge.he_minus] {
            if !body.half_edges.contains_key(slot) {
                errors.push(ValidationError::DanglingTopology {
                    from: EntityId::Edge(edge_key),
                    to: EntityId::HalfEdge(slot),
                });
            }
        }
        if body.curves.contains_key(edge.curve) {
            count_ref(&mut curve_refs, edge.curve);
        } else {
            errors.push(ValidationError::DanglingGeometry {
                from: EntityId::Edge(edge_key),
                to: GeomRef::Curve(edge.curve),
            });
        }
    }
    // Geometry-to-geometry references (M2 PR 3): an edge curve's
    // description names surfaces by key (`Intersection`/`Seam`); those
    // references must resolve, and they anchor their surfaces for the
    // pass-8 orphan count exactly like a face's reference does (the
    // removal guard `remove_surface_if_orphaned` honors the same rule).
    for (curve_key, curve) in body.curves.iter() {
        for surface in Named::of(curve).keys() {
            if body.surfaces.contains_key(surface) {
                count_ref(&mut surface_refs, surface);
            } else {
                errors.push(ValidationError::DanglingDescription {
                    from: GeomRef::Curve(curve_key),
                    to: GeomRef::Surface(surface),
                });
            }
        }
    }
    for (vertex_key, vertex) in body.vertices.iter() {
        if body.points.contains_key(vertex.point) {
            count_ref(&mut point_refs, vertex.point);
        } else {
            errors.push(ValidationError::DanglingGeometry {
                from: EntityId::Vertex(vertex_key),
                to: GeomRef::Point(vertex.point),
            });
        }
        if let Some(emanating) = vertex.emanating
            && !body.half_edges.contains_key(emanating)
        {
            errors.push(ValidationError::DanglingTopology {
                from: EntityId::Vertex(vertex_key),
                to: EntityId::HalfEdge(emanating),
            });
        }
    }

    // ------------------------------------------------------------------
    // Pass 2: half-edge chain coherence — next/prev inverses, cycle
    // walks, reachability.
    // ------------------------------------------------------------------
    for (he_key, he) in body.half_edges.iter() {
        if let Some(next) = body.half_edges.get(he.next)
            && next.prev != he_key
        {
            errors.push(ValidationError::NextPrevMismatch { half_edge: he_key });
        }
    }
    // Which loops' cycles closed, and which half-edges were reached by
    // their own parent's cycle (gates for the reachability check).
    let mut loop_closed: SecondaryMap<LoopKey, ()> = SecondaryMap::new();
    let mut reached_by_parent: SecondaryMap<HalfEdgeKey, ()> = SecondaryMap::new();
    for (loop_key, loop_) in body.loops.iter() {
        // loop-discard: unaudited — no arm that asks the same question of the same pair is named
        let LoopBoundary::Cycle { first } = loop_.boundary else {
            continue;
        };
        match body.loop_walk(first) {
            Walk::Closed(members) => {
                loop_closed.insert(loop_key, ());
                for member in members {
                    // Walk members always resolve (the walk checked).
                    let Some(he) = body.half_edges.get(member) else {
                        continue;
                    };
                    if he.parent_loop == loop_key {
                        reached_by_parent.insert(member, ());
                    } else {
                        errors.push(ValidationError::ParentLoopMismatch {
                            half_edge: member,
                            owner: loop_key,
                        });
                    }
                }
            }
            // Broken: a stale link mid-cycle — pass 1 reported it.
            Walk::Broken { .. } => {}
            Walk::Overrun => {
                errors.push(ValidationError::LoopCycleOverrun { loop_: loop_key });
            }
        }
    }
    for (he_key, he) in body.half_edges.iter() {
        let Some(parent) = body.loops.get(he.parent_loop) else {
            continue; // dangling parent: pass 1 reported it
        };
        let unreachable = match parent.boundary {
            // An empty loop reaches no half-edge at all.
            LoopBoundary::Empty { .. } => true,
            // Only judge against cycles that actually closed; a broken or
            // overrun parent already carries its own report.
            LoopBoundary::Cycle { .. } => {
                loop_closed.contains_key(he.parent_loop) && !reached_by_parent.contains_key(he_key)
            }
        };
        if unreachable {
            errors.push(ValidationError::UnreachableHalfEdge { half_edge: he_key });
        }
    }

    // ------------------------------------------------------------------
    // Pass 3: edge ↔ half-edge bijection.
    // ------------------------------------------------------------------
    let mut he_claims: SecondaryMap<HalfEdgeKey, usize> = SecondaryMap::new();
    for (edge_key, edge) in body.edges.iter() {
        if edge.he_plus == edge.he_minus {
            errors.push(ValidationError::EdgeHalvesIdentical { edge: edge_key });
        }
        for slot in [edge.he_plus, edge.he_minus] {
            let Some(he) = body.half_edges.get(slot) else {
                continue; // dangling slot: pass 1 reported it
            };
            count_ref(&mut he_claims, slot);
            if he.edge != edge_key {
                errors.push(ValidationError::EdgeSlotBackpointerMismatch {
                    edge: edge_key,
                    half_edge: slot,
                });
            }
        }
    }
    for (he_key, _) in body.half_edges.iter() {
        match he_claims.get(he_key).copied().unwrap_or(0) {
            0 => errors.push(ValidationError::HalfEdgeUnclaimed { half_edge: he_key }),
            1 => {}
            claims => errors.push(ValidationError::HalfEdgeMultiplyClaimed {
                half_edge: he_key,
                claims,
            }),
        }
    }

    // ------------------------------------------------------------------
    // Pass 4: antiparallelism. Gated on distinct, resolving halves whose
    // ends are derivable (everything else was reported above).
    // ------------------------------------------------------------------
    for (edge_key, edge) in body.edges.iter() {
        if edge.he_plus == edge.he_minus {
            continue;
        }
        let (Some(plus), Some(minus)) = (
            body.half_edges.get(edge.he_plus),
            body.half_edges.get(edge.he_minus),
        ) else {
            continue;
        };
        let (Some(plus_next), Some(minus_next)) = (
            body.half_edges.get(plus.next),
            body.half_edges.get(minus.next),
        ) else {
            continue;
        };
        if plus_next.start != minus.start || minus_next.start != plus.start {
            errors.push(ValidationError::EdgeNotAntiparallel { edge: edge_key });
        }
    }

    // ------------------------------------------------------------------
    // Pass 5: vertex anchoring (see the module docs, check 5).
    // ------------------------------------------------------------------
    for (vertex_key, vertex) in body.vertices.iter() {
        let incident = vertex_incidence.get(vertex_key).copied().unwrap_or(0);
        let empty_loops = vertex_empty_loops.get(vertex_key).copied().unwrap_or(0);
        match vertex.emanating {
            Some(emanating) => {
                if let Some(he) = body.half_edges.get(emanating)
                    && he.start != vertex_key
                {
                    errors.push(ValidationError::EmanatingStartMismatch {
                        vertex: vertex_key,
                        emanating,
                    });
                }
                if empty_loops > 0 {
                    errors.push(ValidationError::EmptyLoopVertexWithEmanating {
                        vertex: vertex_key,
                        empty_loops,
                    });
                }
            }
            None => {
                if incident > 0 {
                    errors.push(ValidationError::LoneVertexWithIncidence {
                        vertex: vertex_key,
                        incident,
                    });
                }
                if incident == 0 && empty_loops == 0 {
                    errors.push(ValidationError::OrphanEntity {
                        entity: EntityId::Vertex(vertex_key),
                    });
                }
                if empty_loops >= 2 {
                    errors.push(ValidationError::MultiplyOwned {
                        child: EntityId::Vertex(vertex_key),
                        owners: empty_loops,
                    });
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Pass 6: vertex-orbit closure (manifoldness). Gated on a resolving
    // emanating half-edge that starts at the vertex.
    // ------------------------------------------------------------------
    for (vertex_key, vertex) in body.vertices.iter() {
        let Some(emanating) = vertex.emanating else {
            continue;
        };
        let Some(he) = body.half_edges.get(emanating) else {
            continue; // dangling: pass 1 reported it
        };
        if he.start != vertex_key {
            continue; // pass 5 reported the mismatch
        }
        // The walk that reads no start, so a foreign member is named
        // rather than collapsed into `Broken`.
        match body.orbit_walk_reading_no_start(emanating, ValidatorSeal(())) {
            // Broken: a stale link or broken mate — passes 1/3 reported
            // the cause.
            Walk::Broken { .. } => {}
            Walk::Overrun => {
                errors.push(ValidationError::VertexOrbitOverrun { vertex: vertex_key });
            }
            Walk::Closed(members) => {
                let orbit = members.len();
                let mut foreign = false;
                for member in members {
                    let Some(member_he) = body.half_edges.get(member) else {
                        continue; // walk members always resolve
                    };
                    if member_he.start != vertex_key {
                        foreign = true;
                        errors.push(ValidationError::OrbitForeignMember {
                            vertex: vertex_key,
                            half_edge: member,
                        });
                    }
                }
                let incident = vertex_incidence.get(vertex_key).copied().unwrap_or(0);
                // With foreign members the two counts measure different
                // sets; the foreign reports carry the failure.
                if !foreign && orbit != incident {
                    errors.push(ValidationError::SplitVertexOrbit {
                        vertex: vertex_key,
                        orbit,
                        incident,
                    });
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Pass 7: ownership and back-pointers. Back-pointer comparison is
    // gated on an unambiguous owner (count exactly 1) and a resolving
    // stored key (a dangling one was reported in pass 1).
    // ------------------------------------------------------------------
    for (face_key, face) in body.faces.iter() {
        if face.rings.contains(&face.outer) {
            errors.push(ValidationError::OuterListedAsRing { face: face_key });
        }
    }
    for (shell_key, shell) in body.shells.iter() {
        match shell_owners.get(shell_key).copied() {
            None => errors.push(ValidationError::OrphanEntity {
                entity: EntityId::Shell(shell_key),
            }),
            Some((1, owner)) => {
                if body.solids.contains_key(shell.solid) && shell.solid != owner {
                    errors.push(ValidationError::BackPointerMismatch {
                        child: EntityId::Shell(shell_key),
                        stored: EntityId::Solid(shell.solid),
                        owner: EntityId::Solid(owner),
                    });
                }
            }
            Some((owners, _)) => errors.push(ValidationError::MultiplyOwned {
                child: EntityId::Shell(shell_key),
                owners,
            }),
        }
    }
    for (face_key, face) in body.faces.iter() {
        match face_owners.get(face_key).copied() {
            None => errors.push(ValidationError::OrphanEntity {
                entity: EntityId::Face(face_key),
            }),
            Some((1, owner)) => {
                if body.shells.contains_key(face.shell) && face.shell != owner {
                    errors.push(ValidationError::BackPointerMismatch {
                        child: EntityId::Face(face_key),
                        stored: EntityId::Shell(face.shell),
                        owner: EntityId::Shell(owner),
                    });
                }
            }
            Some((owners, _)) => errors.push(ValidationError::MultiplyOwned {
                child: EntityId::Face(face_key),
                owners,
            }),
        }
    }
    for (loop_key, loop_) in body.loops.iter() {
        match loop_owners.get(loop_key).copied() {
            None => errors.push(ValidationError::OrphanEntity {
                entity: EntityId::Loop(loop_key),
            }),
            Some((1, owner)) => {
                if body.faces.contains_key(loop_.face) && loop_.face != owner {
                    errors.push(ValidationError::BackPointerMismatch {
                        child: EntityId::Loop(loop_key),
                        stored: EntityId::Face(loop_.face),
                        owner: EntityId::Face(owner),
                    });
                }
            }
            Some((owners, _)) => errors.push(ValidationError::MultiplyOwned {
                child: EntityId::Loop(loop_key),
                owners,
            }),
        }
    }

    // Pass 11's gate, captured HERE — after the structural passes 1–7,
    // before the passes that cannot move the count (module docs,
    // cascade discipline).
    let structurally_sound = errors.is_empty();

    // ------------------------------------------------------------------
    // Pass 8: orphan geometry, points → curves → surfaces.
    // ------------------------------------------------------------------
    for (key, _) in body.points.iter() {
        if point_refs.get(key).copied().unwrap_or(0) == 0 {
            errors.push(ValidationError::OrphanGeometry {
                geometry: GeomRef::Point(key),
            });
        }
    }
    for (key, _) in body.curves.iter() {
        if curve_refs.get(key).copied().unwrap_or(0) == 0 {
            errors.push(ValidationError::OrphanGeometry {
                geometry: GeomRef::Curve(key),
            });
        }
    }
    for (key, _) in body.surfaces.iter() {
        if surface_refs.get(key).copied().unwrap_or(0) == 0 {
            errors.push(ValidationError::OrphanGeometry {
                geometry: GeomRef::Surface(key),
            });
        }
    }

    // ------------------------------------------------------------------
    // Pass 9: arity floors, solids then shells (module docs, check 9).
    // ------------------------------------------------------------------
    for (solid_key, solid) in body.solids.iter() {
        if solid.shells.is_empty() {
            errors.push(ValidationError::SolidWithoutShells { solid: solid_key });
        }
    }
    for (shell_key, shell) in body.shells.iter() {
        if shell.faces.is_empty() {
            errors.push(ValidationError::ShellWithoutFaces { shell: shell_key });
        }
    }

    // ------------------------------------------------------------------
    // Pass 10: edge-adjacency shell coherence, sweeping edges. The
    // half's shell is derived through the OWNERSHIP partition (loop's
    // owning face, face's owning shell), not the stored back-pointers:
    // a wrong back-pointer is pass 7's report and must not echo here.
    // Gated per-edge on the halves resolving and both ownership steps
    // being unambiguous (exactly one owner — anything else was reported
    // in pass 1 or 7).
    // ------------------------------------------------------------------
    let shell_of = |he_key: HalfEdgeKey| -> Option<ShellKey> {
        let he = body.half_edges.get(he_key)?;
        let (1, face) = loop_owners.get(he.parent_loop).copied()? else {
            return None;
        };
        let (1, shell) = face_owners.get(face).copied()? else {
            return None;
        };
        Some(shell)
    };
    for (edge_key, edge) in body.edges.iter() {
        let (Some(shell_plus), Some(shell_minus)) =
            (shell_of(edge.he_plus), shell_of(edge.he_minus))
        else {
            continue;
        };
        if shell_plus != shell_minus {
            errors.push(ValidationError::EdgeAcrossShells {
                edge: edge_key,
                shell_plus,
                shell_minus,
            });
        }
    }

    // ------------------------------------------------------------------
    // Pass 11: the per-shell component count (module docs, check 11),
    // gated on passes 1–7 having reported nothing. Reports
    // nothing; tier 2 reads it.
    // ------------------------------------------------------------------
    let mut shell_components = None;
    if structurally_sound {
        // Per-shell face lists in face-arena order. Membership comes
        // from the `face.shell` back-pointer, which the gate guarantees
        // matches the ownership lists.
        let mut shell_faces: SecondaryMap<ShellKey, Vec<FaceKey>> = SecondaryMap::new();
        for (face_key, face) in body.faces.iter() {
            if let Some(list) = shell_faces.get_mut(face.shell) {
                list.push(face_key);
            } else {
                shell_faces.insert(face.shell, vec![face_key]);
            }
        }
        let mut visited: SecondaryMap<FaceKey, ()> = SecondaryMap::new();
        let mut per_shell = Vec::new();
        for (shell_key, _) in body.shells.iter() {
            let mut components = 0_usize;
            let seeds = shell_faces.get(shell_key).map_or(&[][..], Vec::as_slice);
            for &seed in seeds {
                if visited.contains_key(seed) {
                    continue;
                }
                components += 1;
                shell_component(body, shell_key, seed, &mut visited);
            }
            per_shell.push((shell_key, components));
        }
        shell_components = Some(per_shell);
    }

    // ------------------------------------------------------------------
    // Pass 12: bidirectional D5 provenance (module docs, check 12).
    // Missing records first (entities in arena order, kinds in the
    // pass-1 order), then leaked records (SecondaryMap slot order, same
    // kind order).
    // ------------------------------------------------------------------
    for (k, _) in body.solids.iter() {
        if !body.solid_provenance.contains_key(k) {
            errors.push(ValidationError::MissingProvenance {
                entity: EntityId::Solid(k),
            });
        }
    }
    for (k, _) in body.shells.iter() {
        if !body.shell_provenance.contains_key(k) {
            errors.push(ValidationError::MissingProvenance {
                entity: EntityId::Shell(k),
            });
        }
    }
    for (k, _) in body.faces.iter() {
        if !body.face_provenance.contains_key(k) {
            errors.push(ValidationError::MissingProvenance {
                entity: EntityId::Face(k),
            });
        }
    }
    for (k, _) in body.loops.iter() {
        if !body.loop_provenance.contains_key(k) {
            errors.push(ValidationError::MissingProvenance {
                entity: EntityId::Loop(k),
            });
        }
    }
    for (k, _) in body.half_edges.iter() {
        if !body.half_edge_provenance.contains_key(k) {
            errors.push(ValidationError::MissingProvenance {
                entity: EntityId::HalfEdge(k),
            });
        }
    }
    for (k, _) in body.edges.iter() {
        if !body.edge_provenance.contains_key(k) {
            errors.push(ValidationError::MissingProvenance {
                entity: EntityId::Edge(k),
            });
        }
    }
    for (k, _) in body.vertices.iter() {
        if !body.vertex_provenance.contains_key(k) {
            errors.push(ValidationError::MissingProvenance {
                entity: EntityId::Vertex(k),
            });
        }
    }
    for (k, _) in body.solid_provenance.iter() {
        if !body.solids.contains_key(k) {
            errors.push(ValidationError::LeakedProvenance {
                entity: EntityId::Solid(k),
            });
        }
    }
    for (k, _) in body.shell_provenance.iter() {
        if !body.shells.contains_key(k) {
            errors.push(ValidationError::LeakedProvenance {
                entity: EntityId::Shell(k),
            });
        }
    }
    for (k, _) in body.face_provenance.iter() {
        if !body.faces.contains_key(k) {
            errors.push(ValidationError::LeakedProvenance {
                entity: EntityId::Face(k),
            });
        }
    }
    for (k, _) in body.loop_provenance.iter() {
        if !body.loops.contains_key(k) {
            errors.push(ValidationError::LeakedProvenance {
                entity: EntityId::Loop(k),
            });
        }
    }
    for (k, _) in body.half_edge_provenance.iter() {
        if !body.half_edges.contains_key(k) {
            errors.push(ValidationError::LeakedProvenance {
                entity: EntityId::HalfEdge(k),
            });
        }
    }
    for (k, _) in body.edge_provenance.iter() {
        if !body.edges.contains_key(k) {
            errors.push(ValidationError::LeakedProvenance {
                entity: EntityId::Edge(k),
            });
        }
    }
    for (k, _) in body.vertex_provenance.iter() {
        if !body.vertices.contains_key(k) {
            errors.push(ValidationError::LeakedProvenance {
                entity: EntityId::Vertex(k),
            });
        }
    }

    // Pass 13 (M3 PR 1): null-entity referential coherence — the
    // deliberately *minimal* tier-1 hooks (see `crate::null`): a
    // null-scaffold curve entry is per-edge data, so it is referenced
    // by at most one edge (curve-arena order; zero references is pass
    // 8's orphan report); a null-face record never outlives its face
    // and never names a dead loop (record slot order — the
    // provenance-leak rule applied to F9 records and their named
    // loops). Attribute *semantics* (which vertices/loops the
    // records name) are intentionally not tier-1 checks: Euler
    // surgery legitimately rewires neighborhoods mid-sequence, and
    // tier 2 refuses null entities at rest regardless.
    let mut referers: SecondaryMap<CurveKey, usize> = body
        .curves
        .iter()
        .filter(|(_, entry)| matches!(entry, CurveGeom::NullScaffold(_)))
        .map(|(curve_key, _)| (curve_key, 0))
        .collect();
    for edge in body.edges.values() {
        if let Some(n) = referers.get_mut(edge.curve) {
            *n += 1;
        }
    }
    // A secondary map iterates in slot order: curve-arena order.
    for (curve_key, &edges) in &referers {
        if edges >= 2 {
            errors.push(ValidationError::NullScaffoldShared {
                curve: curve_key,
                edges,
            });
        }
    }
    for (face_key, record) in body.null_faces.iter() {
        let face = body.faces.get(face_key);
        if face.is_none() {
            errors.push(ValidationError::LeakedNullFaceRecord { face: face_key });
        }
        // The record's named loops must resolve (a record naming a
        // killed loop is the same leak as a record outliving its face),
        // and be its face's own: a null face is one face's two
        // coincident loops. Which role each plays stays unexamined.
        for named_loop in record.loops() {
            if !body.loops.contains_key(named_loop) {
                errors.push(ValidationError::StaleNullFaceLoop {
                    face: face_key,
                    named_loop,
                });
            } else if face.is_some_and(|f| !f.holds_loop(named_loop)) {
                errors.push(ValidationError::StaleNullFaceOwnership {
                    face: face_key,
                    named_loop,
                });
            }
        }
    }

    Tier1Report {
        errors,
        shell_components,
    }
}

/// Whether `shell`'s faces of `body` are one component across their
/// edges: the connectedness tier 2's check 3 reads
/// ([`ValidationError::ShellDisconnected`]), for a door that takes a body
/// it has not validated. A shell with no face is not connected.
pub(crate) fn shell_connected<T: Real>(body: &Body<T>, shell: ShellKey) -> bool {
    let faces: Vec<FaceKey> = body
        .faces
        .iter()
        .filter(|(_, f)| f.shell == shell)
        .map(|(k, _)| k)
        .collect();
    let Some(&seed) = faces.first() else {
        return false;
    };
    let mut visited: SecondaryMap<FaceKey, ()> = SecondaryMap::new();
    shell_component(body, shell, seed, &mut visited);
    faces.iter().all(|f| visited.contains_key(*f))
}

/// Marks in `visited` every face of `shell`'s connected component that
/// holds `seed`, by a bounded traversal: a face glues all its loops,
/// outer and rings, and a cycle loop glues across each edge via **mate**
/// to the mate's face. Component *identity* is fixed by seed order (D9).
///
/// Total, never panicking (D9): every lookup is checked and the cycle
/// walks are bounded. A lookup that does not resolve ends that branch
/// of the walk — unreachable under the pass-11 gate, and silent by the
/// cascade rule (passes 1–7 reported its cause).
fn shell_component<T: Real>(
    body: &Body<T>,
    shell: ShellKey,
    seed: FaceKey,
    visited: &mut SecondaryMap<FaceKey, ()>,
) {
    let mut pending = vec![seed];
    visited.insert(seed, ());
    while let Some(face_key) = pending.pop() {
        let Some(face) = body.faces.get(face_key) else {
            continue;
        };
        for loop_key in face.loop_keys() {
            let Some(&LoopBoundary::Cycle { first }) =
                body.loops.get(loop_key).map(|l| &l.boundary)
            else {
                continue;
            };
            let Walk::Closed(members) = body.loop_walk(first) else {
                continue;
            };
            for member in members {
                let Some(mate_face) = body
                    .mate(member)
                    .and_then(|mate| body.face_of_half_edge(mate))
                else {
                    continue;
                };
                if body.get_face(mate_face).is_some_and(|f| f.shell == shell)
                    && visited.insert(mate_face, ()).is_none()
                {
                    pending.push(mate_face);
                }
            }
        }
    }
}

#[cfg(test)]
mod gap_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Point3;
    use geom_core::Tol;
    use proptest::prelude::*;

    use super::*;
    use crate::body::Body;
    use crate::entity::{Face, Loop, Shell, Solid, Vertex};
    use crate::euler::{MefSite, MevSite};
    use crate::fixtures::{
        mvfs_state, ngon_pillow, ops_genus2, ops_holed_box, pillow, prov, raw_prism,
    };
    use crate::props::Certified;
    use crate::seqgen;
    use crate::test_support_fixtures::{declined_cube, plane_every_face, plant_ring_face};

    /// **Collinear spans a rounding apart do not meet.** Two collinear
    /// spans 3 km long at ε = 10⁻¹², the second starting past the first's
    /// end by half their overlap's charge (`10⁻¹¹`, past the band's
    /// escalation): their gap is within its rounding of zero, so the
    /// overlap's lower end is definitely negative and its upper end is
    /// not, a straddle. Read at the upper end for both,
    /// the overlap reaches zero and the pair is read as meeting.
    #[test]
    fn collinear_spans_a_rounding_apart_do_not_meet() {
        let band = Band::new(1e-12, 1e-11).unwrap();
        let x = geom_core::Vec3::new(1.0, 0.0, 0.0);
        let len = 3000.0;
        let at = |t: f64| Point3::new(t, 0.0, 0.0);
        let noise =
            geom_core::one_line::on_one_line(x, (at(0.0), at(len)), (at(len), at(2.0 * len)), 0.0)
                .noise;
        let gap = noise / 2.0;
        let got = lines_meet(
            at(0.0),
            at(len),
            at(len + gap),
            at(2.0 * len),
            geom_core::Vec3::new(0.0, 0.0, 1.0),
            band,
        );
        assert!(
            matches!(got, EdgePair::Unsure(_)),
            "a gap of {gap:e} within its charge reads {:?}",
            match got {
                EdgePair::Apart => "apart",
                EdgePair::Meet => "meeting",
                EdgePair::Unsure(_) => "unsure",
            }
        );
    }

    /// **Two ends each on the other's line but off its span do not
    /// meet.** At ε = 10⁻¹², `a = (0,0)→(1,0)` and `b` starting
    /// `g = 2⁻³⁸ ≈ 3.6ε` past `a1` on `a`'s line, running off at
    /// `(8, 1)`. `b0` reads Zero on `a`'s line (exactly on it) and `a1`
    /// Zero on `b`'s (`g/√65 ≈ 0.45ε` off it); the far ends read
    /// definite, on one side each, so neither pair is separated or
    /// collinear. The gap screen reads the `3.6ε` gap in band, not apart.
    /// The segments are `g` apart, in band: `Unsure`, in either order,
    /// never a meeting.
    #[test]
    fn ends_on_each_others_line_but_off_both_spans_do_not_meet() {
        let band = Band::new(1e-12, 1e-11).unwrap();
        let g = 2f64.powi(-38);
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let (a0, a1) = (Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
        let (b0, b1) = (
            Point3::new(1.0 + g, 0.0, 0.0),
            Point3::new(9.0 + g, 1.0, 0.0),
        );
        for (order, got) in [
            ("a first", lines_meet(a0, a1, b0, b1, n, band)),
            ("b first", lines_meet(b0, b1, a0, a1, n, band)),
        ] {
            assert!(
                matches!(got, EdgePair::Unsure(_)),
                "[{order}] segments {g:e} apart read {}",
                match got {
                    EdgePair::Apart => "apart",
                    EdgePair::Meet => "meeting",
                    EdgePair::Unsure(_) => "unsure",
                }
            );
        }
    }

    /// **An open round and an unresolved one stay apart once the
    /// schedule runs out**: a sign undecided about the body itself keeps
    /// its escalation for check 7's refusal, and one left unresolved by a
    /// limit of the measurement — a face's world-origin width, a
    /// quadrature still open at its last round, a dual's stated
    /// rounding — is [`ValidationError::VolumeSignUnresolved`] with that
    /// limit, ending as a capability limit and never as a defect. Pinned
    /// here because no shipped surface kind reaches the world-origin arm
    /// now that every face is taken about a vertex of the body
    /// ([`crate::props::rederive`]).
    /// **A decided sign reads no bracket**: the bracket is an interval
    /// re-derivation of the solid's faces, which only an unresolved sign
    /// reports, so check 7 reads it for no other verdict (a body that
    /// passes was paying for one on every validation).
    #[test]
    fn a_decided_sign_reads_no_bracket() {
        use crate::props::ShellRole;
        for role in [ShellRole::Outer, ShellRole::Void] {
            let _ = plus_v_verdict(Ok(role), || panic!("{role:?} read a bracket"));
        }
    }

    #[test]
    fn an_open_round_and_an_unresolved_one_stay_apart() {
        use crate::props::SignLimit;
        let unread = |v: f64| match crate::props::read_sign(
            crate::props::SignReading::exact(v, 1.0),
            PLUS_V,
        ) {
            crate::props::RoleRead::Unread(unread) => unread,
            crate::props::RoleRead::Decided(role) => panic!("{v:e} read {role:?}"),
        };
        // The walk's last round, as the role walk leaves it once the
        // schedule runs out ([`crate::props::role_walk`]).
        let at_target = |certified| {
            let (last, limit) = match certified {
                Certified::Open(unread) => (unread, None),
                Certified::Unresolved(unread, limit) => (unread, Some(limit)),
                _ => unreachable!("only an open round runs the schedule out"),
            };
            plus_v_verdict(
                Err(crate::props::RoleWalkRefusal::Unread {
                    last: Box::new(last),
                    limit,
                    in_band: false,
                }),
                || Some((-1.0, 1.0)),
            )
        };
        assert!(
            matches!(
                at_target(Certified::Open(unread(f64::NAN))),
                PlusVVerdict::Undecided(Some(diag)) if diag.margin.is_invalid()
            ),
            "unreadable, its escalation kept"
        );
        assert!(
            matches!(
                at_target(Certified::Open(unread(0.0))),
                PlusVVerdict::Undecided(None)
            ),
            "zero"
        );
        for limit in [
            SignLimit::WorldOrigin,
            SignLimit::Quadrature,
            SignLimit::Scalar,
        ] {
            assert!(
                matches!(
                    at_target(Certified::Unresolved(unread(0.0), limit)),
                    PlusVVerdict::Unresolved { limit: l, volume: Some(volume) } if l == limit && volume == (-1.0, 1.0)
                ),
                "unresolved by {limit:?}"
            );
            let text = ValidationError::VolumeSignUnresolved {
                solid: SolidKey::default(),
                limit,
                volume: Some((-1.0, 1.0)),
            }
            .render(geom_brep::recourse::Reading::AtRest);
            assert!(
                !text.contains(geom_core::KERNEL_OR_FILE_DEFECT_ENDING)
                    && !text.contains(geom_core::KERNEL_DEFECT_ENDING)
                    && text.ends_with(limit.ending()),
                "{limit:?} is a capability limit: {text}"
            );
        }
    }

    /// **Check 1's analytic verdicts at BOTH scalars**, one surface
    /// lifted from `f64` to `Interval` through `Surface::map_scalar`
    /// and handed to the same door. The rows a scalar-shaped
    /// degradation would red: the zero normal (`[0,0]/[0,0]` is the
    /// empty interval, poison), a NaN datum (NaI at the interval
    /// scalar), and a finite normal whose norm overflows at `f64` — a
    /// direction, refused at neither scalar. A cone one ulp inside
    /// either end of its range, or over an enclosure that straddles an
    /// end, draws no finding: its half-angle is held by its type
    /// ([`geom::HalfAngle`]), and check 1 reads no margin and no poison
    /// on it.
    ///
    /// Mutant: the poison read taking a direction for a number
    /// (`is_direction` reading its components alone) passes the zero
    /// normal at both scalars.
    #[test]
    fn check_1_analytic_verdicts_agree_at_f64_and_interval() {
        use geom::SurfaceDatum as D;
        use geom::SurfaceKind as K;
        use geom_core::{Interval, Vec3};
        let face = FaceKey::default();
        let plane = |normal: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), normal, Vec3::unit_y()),
        };
        let cone = |half_angle: f64| Surface::Cone {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(half_angle),
        };
        let half_pi = core::f64::consts::FRAC_PI_2;
        // A normal that is not a number poisons the seam squared against
        // it too.
        let normal_verdict = vec![
            ValidationError::PoisonedSurfaceDatum {
                face,
                kind: K::Plane,
                datum: D::Normal,
            },
            ValidationError::PoisonedSurfaceDatum {
                face,
                kind: K::Plane,
                datum: D::URef,
            },
        ];
        let rows: Vec<(&str, Surface<f64>, Vec<ValidationError>)> = vec![
            (
                "zero normal",
                plane(Vec3::new(0.0, 0.0, 0.0)),
                normal_verdict.clone(),
            ),
            (
                "NaN normal",
                plane(Vec3::new(f64::NAN, 0.0, 1.0)),
                normal_verdict,
            ),
            (
                "normal (1e200, 0, 0)",
                plane(Vec3::new(1e200, 0.0, 0.0)),
                vec![],
            ),
            (
                "normal (0, 0, 1e160)",
                plane(Vec3::new(0.0, 0.0, 1e160)),
                vec![],
            ),
            (
                "cone one ulp below pi/2",
                cone(f64::from_bits(half_pi.to_bits() - 1)),
                vec![],
            ),
            ("cone one ulp above 0", cone(f64::from_bits(1)), vec![]),
        ];
        for (name, surface, expected) in rows {
            let at_f64 = surface_datum_errors(face, &surface);
            let lifted: Surface<Interval> = surface.map_scalar(geom_core::lift::Embed);
            let at_interval = surface_datum_errors(face, &lifted);
            assert_eq!(at_f64, expected, "{name}, at f64");
            assert_eq!(at_interval, expected, "{name}, at Interval");
        }
        // An enclosure that straddles an end is a half-angle
        // ([`geom::HalfAngle`]), and check 1 reads no margin on it.
        for (lo, hi) in [(-0.25, 0.5), (1.0, 2.0)] {
            let wide = Surface::Cone {
                frame: geom::Frame::new(
                    Point3::new(
                        Interval::from_f64(0.0),
                        Interval::from_f64(0.0),
                        Interval::from_f64(0.0),
                    ),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                half_angle: geom::HalfAngle::fixture(Interval::from_bounds(lo, hi)),
            };
            assert_eq!(
                surface_datum_errors(face, &wide),
                vec![],
                "a cone over [{lo}, {hi}]"
            );
        }
    }

    fn anchor() -> Point3<f64> {
        Point3::origin()
    }

    /// Adds a face bounded by one empty loop holding `vertex` to `shell`
    /// (the mvfs shape grafted onto an existing body), returning the new
    /// loop key. Used to manufacture empty-loop/vertex interactions.
    fn add_empty_loop_face(
        body: &mut Body<f64>,
        shell: crate::entity::ShellKey,
        vertex: VertexKey,
    ) -> LoopKey {
        let surface = body.add_pending_surface();
        let lp = body.add_loop(
            Loop {
                boundary: LoopBoundary::Empty { vertex },
                face: FaceKey::default(),
            },
            prov(),
        );
        let f = body.add_face(
            Face {
                sense: geom_brep::FaceSense::ALONG,
                surface,
                outer: lp,
                rings: vec![],
                shell,
            },
            prov(),
        );
        body.get_loop_mut(lp).unwrap().face = f;
        body.get_shell_mut(shell).unwrap().faces.push(f);
        lp
    }

    // ------------------------------------------------------------------
    // Well-formed fixtures validate cleanly.
    // ------------------------------------------------------------------

    #[test]
    fn empty_body_validates_vacuously() {
        assert_eq!(validate(&Body::<f64>::new()), Ok(()));
    }

    #[test]
    fn digon_pillow_validates_cleanly() {
        // The minimal closed body: 2 vertices, 2 edges, 2 faces —
        // Euler–Poincaré v − e + f = 2 − 2 + 2 = 2 = 2(s − h) + r with
        // s = 1, h = r = 0 (a sphere). Replaces M0's single-face tiny().
        let t = pillow(Tol::witness());
        assert_eq!(validate(&t.body), Ok(()));
        assert_eq!(t.body.vertices().count(), 2);
        assert_eq!(t.body.edges().count(), 2);
        assert_eq!(t.body.faces().count(), 2);
        assert_eq!(t.body.half_edges().count(), 4);
    }

    #[test]
    fn self_loop_digon_validates_cleanly() {
        // n = 1: one vertex, one self-loop edge whose two halves live in
        // different faces' one-half-edge loops. A legal (tier-1 and
        // tier-2) closed manifold body: v − e + f = 1 − 1 + 2 = 2.
        let t = ngon_pillow(1, Tol::witness());
        assert_eq!(validate(&t.body), Ok(()));
        assert_eq!(t.body.vertices().count(), 1);
        assert_eq!(t.body.edges().count(), 1);
        assert_eq!(t.body.faces().count(), 2);
    }

    #[test]
    fn mvfs_state_validates_cleanly() {
        // The skeletal mvfs state (empty outer loop + lone vertex) is
        // tier-1-legal BY DESIGN: it is the state every Euler
        // construction starts from. Tier 2 (validate_closed) bans it on
        // finished solids; tier 1 must accept it.
        let t = mvfs_state();
        assert_eq!(validate(&t.body), Ok(()));
    }

    #[test]
    fn prism_validates_cleanly() {
        let t = raw_prism(4, Tol::witness());
        assert_eq!(validate(&t.body), Ok(()));
        // v = 2n, e = 3n, f = n + 2: v − e + f = 8 − 12 + 6 = 2.
        assert_eq!(t.body.vertices().count(), 8);
        assert_eq!(t.body.edges().count(), 12);
        assert_eq!(t.body.faces().count(), 6);
    }

    // ------------------------------------------------------------------
    // Orbit-step direction: the ratified derivation, tested against a
    // hand-computed prism vertex (see the entity module docs).
    // ------------------------------------------------------------------

    #[test]
    fn orbit_step_next_mate_walks_clockwise_from_outside() {
        // At top-rim vertex t[i] of the prism (indices counterclockwise
        // viewed from above = from outside above the cap), the emanating
        // half-edges are: ht[i] (toward t[i+1]), s3[i] (down toward
        // u[i]), s2[i-1] (toward t[i-1]). Viewed from outside,
        // "toward t[i+1]" → "down" → "toward t[i-1]" is CLOCKWISE — and
        // that is exactly the next(mate(·)) order. (GWB states its orbit
        // idiom for the mirrored clockwise-loop convention; this test is
        // the transcription guard.)
        let t = raw_prism(4, Tol::witness());
        let i = 1;
        assert_eq!(
            t.body.vertex_orbit(t.ht[i]),
            Some(vec![t.ht[i], t.s3[i], t.s2[i - 1]])
        );
        // Bottom-rim vertex u[i]: s0[i] (toward u[i+1]), hb[i-1]
        // (toward u[i-1]... as start of the bottom cap's walk), s1[i-1]
        // (up toward t[i]).
        assert_eq!(
            t.body.vertex_orbit(t.s0[i]),
            Some(vec![t.s0[i], t.hb[i - 1], t.s1[i - 1]])
        );
        // The inverse step mate(prev(·)) walks the SAME orbit
        // counterclockwise: its first step from ht[i] is the CW orbit's
        // last member.
        let prev = t.body.get_half_edge(t.ht[i]).unwrap().prev;
        assert_eq!(prev, t.ht[i - 1]);
        assert_eq!(t.body.mate(prev), Some(t.s2[i - 1]));
    }

    #[test]
    fn orbit_steps_are_mutual_inverses_and_preserve_start() {
        let t = raw_prism(3, Tol::witness());
        for (he_key, he) in t.body.half_edges() {
            // cw(he) = next(mate(he)) starts at the same vertex...
            let mate = t.body.mate(he_key).unwrap();
            let cw = t.body.get_half_edge(mate).unwrap().next;
            assert_eq!(t.body.get_half_edge(cw).unwrap().start, he.start);
            // ...and ccw(cw(he)) = mate(prev(cw(he))) returns to he.
            let cw_prev = t.body.get_half_edge(cw).unwrap().prev;
            assert_eq!(t.body.mate(cw_prev), Some(he_key));
        }
    }

    // ------------------------------------------------------------------
    // One test per error variant, each asserting the EXACT error vector —
    // the corruption is surgical, so every reported error is reasoned
    // about in the test. Where a corruption necessarily breaks several
    // invariants at once (e.g. an overrun requires a torn next/prev
    // pair), the full expected vector is spelled out in documented pass
    // order — these double as report-order tests.
    //
    // Malformed bodies are built through the public raw API (including
    // the _mut patching accessors) plus direct pub(crate) arena access
    // for removals, which is exactly what unit tests are for.
    // ------------------------------------------------------------------

    #[test]
    fn dangling_topology_is_reported() {
        let mut t = pillow(Tol::witness());
        // Mint a key that can never resolve again: insert, then remove
        // (the slot's version is bumped; even reuse cannot revive it).
        let dead = t.body.add_half_edge(
            crate::entity::HalfEdge {
                edge: t.edges[0],
                start: t.vertices[0],
                parent_loop: t.loop_a,
                next: t.hes_a[0],
                prev: t.hes_a[0],
            },
            prov(),
        );
        t.body.half_edges.remove(dead);
        // Raw arena removal leaves the provenance record behind; remove
        // it too so the dangling reference is this test's ONLY defect
        // (the leak variant has its own test).
        t.body.half_edge_provenance.remove(dead);
        t.body.get_half_edge_mut(t.hes_a[1]).unwrap().next = dead;
        // Loop A's walk breaks (silent: this very dangling is the cause),
        // e1's antiparallelism is underivable (skipped), v0's orbit
        // breaks (silent). Exactly one error.
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::DanglingTopology {
                from: EntityId::HalfEdge(t.hes_a[1]),
                to: EntityId::HalfEdge(dead),
            }])
        );
    }

    #[test]
    fn dangling_empty_loop_vertex_is_reported() {
        let mut t = mvfs_state();
        t.body.vertices.remove(t.vertex);
        // Provenance removed with the entity (leaks have their own test).
        t.body.vertex_provenance.remove(t.vertex);
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::DanglingTopology {
                    from: EntityId::Loop(t.lone_loop),
                    to: EntityId::Vertex(t.vertex),
                },
                ValidationError::OrphanGeometry {
                    geometry: GeomRef::Point(t.point),
                },
            ])
        );
    }

    #[test]
    fn dangling_geometry_is_reported() {
        let mut t = pillow(Tol::witness());
        // Repoint an existing vertex at a removed point: the vertex's
        // reference dangles, and the abandoned point becomes an orphan.
        let dead = t.body.add_point(anchor());
        t.body.points.remove(dead);
        t.body.get_vertex_mut(t.vertices[0]).unwrap().point = dead;
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::DanglingGeometry {
                    from: EntityId::Vertex(t.vertices[0]),
                    to: GeomRef::Point(dead),
                },
                ValidationError::OrphanGeometry {
                    geometry: GeomRef::Point(t.points[0]),
                },
            ])
        );
    }

    #[test]
    fn dangling_back_pointer_reports_once() {
        // A dangling back-pointer is a pass-1 error only: pass 7's
        // mismatch comparison is gated on a RESOLVING stored key, so the
        // defect is reported exactly once.
        let mut t = mvfs_state();
        let dead = t.body.add_shell(
            Shell {
                faces: vec![],
                solid: t.solid,
            },
            prov(),
        );
        t.body.shells.remove(dead);
        // Provenance removed with the entity (leaks have their own test).
        t.body.shell_provenance.remove(dead);
        t.body.get_face_mut(t.face).unwrap().shell = dead;
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::DanglingTopology {
                from: EntityId::Face(t.face),
                to: EntityId::Shell(dead),
            }])
        );
    }

    #[test]
    fn next_prev_mismatch_is_reported() {
        let mut t = pillow(Tol::witness());
        // Tear prev only: a1's true predecessor (via next) is a0, so the
        // check fires for a0 ("my successor does not point back") and
        // for nothing else — next itself is intact, so cycles and orbits
        // still close.
        let a1 = t.hes_a[1];
        t.body.get_half_edge_mut(a1).unwrap().prev = a1;
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::NextPrevMismatch {
                half_edge: t.hes_a[0],
            }])
        );
    }

    #[test]
    fn loop_cycle_overrun_is_reported() {
        let mut t = pillow(Tol::witness());
        // Point a0's next into loop B's cycle. A pure overrun is
        // impossible: while next/prev stay mutual inverses next is a
        // permutation and every walk closes — so the expected vector
        // necessarily pairs the overrun with the NextPrevMismatch that
        // tore the permutation, plus the orbit overrun at v1 whose orbit
        // permutation is equally torn. Documented pass order: 2a, 2b, 6.
        t.body.get_half_edge_mut(t.hes_a[0]).unwrap().next = t.hes_b[0];
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::NextPrevMismatch {
                    half_edge: t.hes_a[0],
                },
                ValidationError::LoopCycleOverrun { loop_: t.loop_a },
                ValidationError::VertexOrbitOverrun {
                    vertex: t.vertices[1],
                },
            ])
        );
    }

    #[test]
    fn parent_loop_mismatch_is_reported() {
        let mut t = pillow(Tol::witness());
        // b0 claims loop A as parent while sitting in loop B's cycle:
        // loop B's walk reports the mismatch, and b0 is simultaneously
        // unreachable from its claimed parent (whose cycle closed
        // without it) — two true statements, two errors.
        t.body.get_half_edge_mut(t.hes_b[0]).unwrap().parent_loop = t.loop_a;
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::ParentLoopMismatch {
                    half_edge: t.hes_b[0],
                    owner: t.loop_b,
                },
                ValidationError::UnreachableHalfEdge {
                    half_edge: t.hes_b[0],
                },
            ])
        );
    }

    #[test]
    fn half_edge_claiming_an_empty_parent_is_unreachable() {
        let mut t = pillow(Tol::witness());
        // A fresh lone vertex in an empty loop (legal), then a1 claims
        // that empty loop as its parent: an empty loop reaches nothing.
        let p2 = t.body.add_point(anchor());
        let v2 = t.body.add_vertex(
            Vertex {
                point: p2,
                emanating: None,
            },
            prov(),
        );
        let empty = add_empty_loop_face(&mut t.body, t.shell, v2);
        t.body.get_half_edge_mut(t.hes_a[1]).unwrap().parent_loop = empty;
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::ParentLoopMismatch {
                    half_edge: t.hes_a[1],
                    owner: t.loop_a,
                },
                ValidationError::UnreachableHalfEdge {
                    half_edge: t.hes_a[1],
                },
            ])
        );
    }

    #[test]
    fn edge_halves_identical_is_reported() {
        let mut t = pillow(Tol::witness());
        // e0 claims a0 in both slots: a0 is now claimed twice overall
        // and b0 (e0's real minus half) by nobody. Antiparallelism is
        // gated on distinct halves (skipped); both orbits break at the
        // mate of an unclaimed half-edge (silent — the claim errors are
        // the cause). Pass order: 3 per-edge, then 3 claim counts in
        // half-edge slot order.
        t.body.get_edge_mut(t.edges[0]).unwrap().he_minus = t.hes_a[0];
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::EdgeHalvesIdentical { edge: t.edges[0] },
                ValidationError::HalfEdgeMultiplyClaimed {
                    half_edge: t.hes_a[0],
                    claims: 2,
                },
                ValidationError::HalfEdgeUnclaimed {
                    half_edge: t.hes_b[0],
                },
            ])
        );
    }

    #[test]
    fn edge_slot_backpointer_mismatch_is_reported() {
        let mut t = pillow(Tol::witness());
        // e0's minus slot claims b1 (whose .edge is e1): back-pointer
        // mismatch; b0 goes unclaimed, b1 doubly claimed; and e0's
        // halves (a0, b1) both run v0 → v1, so antiparallelism genuinely
        // fails too. Orbits break at b0's missing mate (silent).
        t.body.get_edge_mut(t.edges[0]).unwrap().he_minus = t.hes_b[1];
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::EdgeSlotBackpointerMismatch {
                    edge: t.edges[0],
                    half_edge: t.hes_b[1],
                },
                ValidationError::HalfEdgeUnclaimed {
                    half_edge: t.hes_b[0],
                },
                ValidationError::HalfEdgeMultiplyClaimed {
                    half_edge: t.hes_b[1],
                    claims: 2,
                },
                ValidationError::EdgeNotAntiparallel { edge: t.edges[0] },
            ])
        );
    }

    #[test]
    fn edge_not_antiparallel_is_reported() {
        let mut t = pillow(Tol::witness());
        // Swap loop B's start vertices: both edges' halves now run the
        // same way (parallel, not antiparallel), and both orbits close
        // over a foreign member — the b half-edge that now starts at the
        // OTHER vertex. Incidence counts are unchanged (2 per vertex),
        // so no anchoring errors. Pass order: 4 (edges), then 6
        // (vertices, walk order).
        let v0 = t.vertices[0];
        let v1 = t.vertices[1];
        t.body.get_half_edge_mut(t.hes_b[0]).unwrap().start = v0;
        t.body.get_half_edge_mut(t.hes_b[1]).unwrap().start = v1;
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::EdgeNotAntiparallel { edge: t.edges[0] },
                ValidationError::EdgeNotAntiparallel { edge: t.edges[1] },
                ValidationError::OrbitForeignMember {
                    vertex: v0,
                    half_edge: t.hes_b[1],
                },
                ValidationError::OrbitForeignMember {
                    vertex: v1,
                    half_edge: t.hes_b[0],
                },
            ])
        );
    }

    #[test]
    fn emanating_start_mismatch_is_reported() {
        let mut t = pillow(Tol::witness());
        // v0's emanating points at a half-edge starting at v1. The orbit
        // check is gated on a matching start (skipped for v0), so the
        // mismatch is the single report.
        t.body.get_vertex_mut(t.vertices[0]).unwrap().emanating = Some(t.hes_a[1]);
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::EmanatingStartMismatch {
                vertex: t.vertices[0],
                emanating: t.hes_a[1],
            }])
        );
    }

    #[test]
    fn empty_loop_vertex_with_emanating_is_reported() {
        let mut t = pillow(Tol::witness());
        // An empty loop claiming v0, which has half-edges: a lone vertex
        // must have none.
        add_empty_loop_face(&mut t.body, t.shell, t.vertices[0]);
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::EmptyLoopVertexWithEmanating {
                vertex: t.vertices[0],
                empty_loops: 1,
            }])
        );
    }

    #[test]
    fn lone_vertex_with_incidence_is_reported() {
        let mut t = pillow(Tol::witness());
        // v0 claims to be lone (emanating: None) while two half-edges
        // start at it. The orbit check needs an emanating (skipped).
        t.body.get_vertex_mut(t.vertices[0]).unwrap().emanating = None;
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::LoneVertexWithIncidence {
                vertex: t.vertices[0],
                incident: 2,
            }])
        );
    }

    #[test]
    fn orphan_vertex_is_reported() {
        let mut t = pillow(Tol::witness());
        // A vertex no half-edge starts at and no empty loop holds — the
        // M0 orphan-vertex rule restated in half-edge terms. Its point
        // is NOT an orphan: geometry referenced by an orphan entity is
        // still referenced.
        let p = t.body.add_point(anchor());
        let v = t.body.add_vertex(
            Vertex {
                point: p,
                emanating: None,
            },
            prov(),
        );
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::OrphanEntity {
                entity: EntityId::Vertex(v),
            }])
        );
    }

    #[test]
    fn orphaned_empty_loop_vertex_is_reported() {
        let mut t = mvfs_state();
        // Repoint the empty loop at a fresh lone vertex: the original
        // lone vertex loses its only anchor (no half-edges start at it
        // and no empty loop holds it any more) — the mvfs-state
        // counterpart of orphaning a vertex.
        let p2 = t.body.add_point(anchor());
        let v2 = t.body.add_vertex(
            Vertex {
                point: p2,
                emanating: None,
            },
            prov(),
        );
        t.body.get_loop_mut(t.lone_loop).unwrap().boundary = LoopBoundary::Empty { vertex: v2 };
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::OrphanEntity {
                entity: EntityId::Vertex(t.vertex),
            }])
        );
    }

    #[test]
    fn vertex_in_two_empty_loops_is_multiply_owned() {
        let mut t = mvfs_state();
        // A second empty loop claiming the same lone vertex: empty-loop
        // ownership of a vertex is exclusive.
        add_empty_loop_face(&mut t.body, t.shell, t.vertex);
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::MultiplyOwned {
                child: EntityId::Vertex(t.vertex),
                owners: 2,
            }])
        );
    }

    #[test]
    fn split_vertex_orbit_is_reported() {
        // The classic non-manifold "bowtie": glue a second, self-loop
        // digon pillow onto v0. Every local invariant holds — cycles
        // close, mates pair, antiparallelism holds, emanating matches —
        // but v0's incident half-edges fall into TWO orbits, and the
        // orbit-closure check is exactly what catches it.
        let mut t = pillow(Tol::witness());
        let v0 = t.vertices[0];
        let curve = t
            .body
            .add_curve(crate::fixtures::test_curve(anchor(), Tol::witness()));
        let e2 = t.body.add_edge(
            crate::entity::Edge {
                he_plus: HalfEdgeKey::default(),
                he_minus: HalfEdgeKey::default(),
                curve,
            },
            prov(),
        );
        let self_loop_face = |body: &mut Body<f64>| {
            let he = body.add_half_edge(
                crate::entity::HalfEdge {
                    edge: e2,
                    start: v0,
                    parent_loop: LoopKey::default(),
                    next: HalfEdgeKey::default(),
                    prev: HalfEdgeKey::default(),
                },
                prov(),
            );
            let surface = body.add_pending_surface();
            let lp = body.add_loop(
                Loop {
                    boundary: LoopBoundary::Cycle { first: he },
                    face: FaceKey::default(),
                },
                prov(),
            );
            let f = body.add_face(
                Face {
                    sense: geom_brep::FaceSense::ALONG,
                    surface,
                    outer: lp,
                    rings: vec![],
                    shell: t.shell,
                },
                prov(),
            );
            body.get_loop_mut(lp).unwrap().face = f;
            body.get_shell_mut(t.shell).unwrap().faces.push(f);
            let h = body.get_half_edge_mut(he).unwrap();
            h.parent_loop = lp;
            h.next = he;
            h.prev = he;
            he
        };
        let ap = self_loop_face(&mut t.body);
        let bp = self_loop_face(&mut t.body);
        let e = t.body.get_edge_mut(e2).unwrap();
        e.he_plus = ap;
        e.he_minus = bp;
        // v0 now has 4 incident half-edges but its orbit (from the
        // pillow's a0) closes over 2.
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::SplitVertexOrbit {
                vertex: v0,
                orbit: 2,
                incident: 4,
            }])
        );
    }

    #[test]
    fn outer_listed_as_ring_is_reported() {
        let mut t = pillow(Tol::witness());
        // outer ∈ rings is both the designation error and a double
        // ownership (the loop is counted once as outer, once as ring) —
        // two true statements, two errors, in pass-7 order.
        t.body.get_face_mut(t.face_a).unwrap().rings = vec![t.loop_a];
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::OuterListedAsRing { face: t.face_a },
                ValidationError::MultiplyOwned {
                    child: EntityId::Loop(t.loop_a),
                    owners: 2,
                },
            ])
        );
    }

    #[test]
    fn loop_back_pointer_mismatch_is_reported() {
        let mut t = pillow(Tol::witness());
        t.body.get_loop_mut(t.loop_b).unwrap().face = t.face_a;
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::BackPointerMismatch {
                child: EntityId::Loop(t.loop_b),
                stored: EntityId::Face(t.face_a),
                owner: EntityId::Face(t.face_b),
            }])
        );
    }

    #[test]
    fn face_and_shell_back_pointer_mismatches_are_reported() {
        let mut t = pillow(Tol::witness());
        // A second (empty but owned) shell+solid to point at.
        let solid2 = t.body.add_solid(Solid { shells: vec![] }, prov());
        let shell2 = t.body.add_shell(
            Shell {
                faces: vec![],
                solid: solid2,
            },
            prov(),
        );
        t.body.get_solid_mut(solid2).unwrap().shells.push(shell2);
        t.body.get_shell_mut(t.shell).unwrap().solid = solid2;
        t.body.get_face_mut(t.face_b).unwrap().shell = shell2;
        // Pass 7 order: shells before faces. shell2's face list stayed
        // empty (only face_b's back-pointer moved), so the pass-9 arity
        // floor genuinely fires too.
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::BackPointerMismatch {
                    child: EntityId::Shell(t.shell),
                    stored: EntityId::Solid(solid2),
                    owner: EntityId::Solid(t.solid),
                },
                ValidationError::BackPointerMismatch {
                    child: EntityId::Face(t.face_b),
                    stored: EntityId::Shell(shell2),
                    owner: EntityId::Shell(t.shell),
                },
                ValidationError::ShellWithoutFaces { shell: shell2 },
            ])
        );
    }

    #[test]
    fn orphan_shell_is_reported() {
        let mut t = pillow(Tol::witness());
        let sh2 = t.body.add_shell(
            Shell {
                faces: vec![],
                solid: t.solid,
            },
            prov(),
        );
        // sh2 is not in any solid's shell list (ownership counts, not
        // back-pointers, define anchoring — and with zero owners the
        // back-pointer comparison is skipped). Being face-less, it also
        // trips the pass-9 arity floor — two true statements, two
        // errors, in pass order.
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::OrphanEntity {
                    entity: EntityId::Shell(sh2),
                },
                ValidationError::ShellWithoutFaces { shell: sh2 },
            ])
        );
    }

    #[test]
    fn multiply_owned_shell_is_reported() {
        let mut t = pillow(Tol::witness());
        let sh = t.shell;
        t.body.get_solid_mut(t.solid).unwrap().shells.push(sh);
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::MultiplyOwned {
                child: EntityId::Shell(sh),
                owners: 2,
            }])
        );
    }

    /// **A shell's volume whose certified enclosure holds zero is the
    /// kernel's, and at rest names the file** (D10: the volume's sign is
    /// read off its enclosure alone; D4 ¶1): check 10 ends the reading
    /// itself, at rest, where the shell door's own text reads it at a
    /// build, a poisoned enclosure included.
    #[test]
    fn a_shell_volume_holding_zero_is_the_kernels_and_at_rest_names_the_file() {
        for margin in [
            geom_core::MarginDiag::INVALID,
            geom_core::MarginDiag::enclosure(-1e-20, 3e-20),
        ] {
            let error = crate::props::ShellClassifyError::Escalated {
                shell: crate::entity::ShellKey::default(),
                source: Indeterminate {
                    margin,
                    band: Band::enclosure_sign(),
                    // UNDECIDED-NAME: the shell-volume cause the at-rest file names
                    predicate: Some("chk_shell_volume_sign"),
                    terminal_sliver: false,
                },
            };
            assert!(
                error
                    .render(geom_brep::recourse::Reading::Build)
                    .ends_with(geom_core::KERNEL_DEFECT_ENDING),
                "the shell door reads at a build: {error_at}",
                error_at = error.render(geom_brep::recourse::Reading::Build)
            );
            let at_rest = ValidationError::ShellRoleUndecided {
                solid: SolidKey::default(),
                error,
            }
            .render(geom_brep::recourse::Reading::AtRest);
            // An unreadable volume is the kernel's or the file's; one read
            // over a box and not decided is reported as undecided (ONEHOME
            // fork 259), in the box scalars' recourse.
            let want = if matches!(margin.kind(), geom_core::MarginKind::Enclosure) {
                geom_brep::recourse::BOX_SCALAR_RECOURSE
            } else {
                DEFECT
            };
            assert!(at_rest.ends_with(want), "{at_rest}");
            assert!(
                !at_rest.contains("tolerance"),
                "no tolerance is offered: {at_rest}"
            );
        }
    }

    #[test]
    fn orphan_geometry_is_reported_for_all_three_arenas() {
        let mut t = pillow(Tol::witness());
        let p = t.body.add_point(anchor());
        let c = t
            .body
            .add_curve(crate::fixtures::test_curve(anchor(), Tol::witness()));
        let s = t.body.add_pending_surface();
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::OrphanGeometry {
                    geometry: GeomRef::Point(p),
                },
                ValidationError::OrphanGeometry {
                    geometry: GeomRef::Curve(c),
                },
                ValidationError::OrphanGeometry {
                    geometry: GeomRef::Surface(s),
                },
            ])
        );
    }

    /// A curved face's refusal, carried whole, reads as its own kind:
    /// an arena claim is a defect, a point at a boundary or one every
    /// ray grazed is the geometry's to move, and only a read the door
    /// has no arm for is not yet.
    #[test]
    fn carried_curved_refusals_read_by_their_own_kind() {
        use crate::solid_contain::PointInSolidError as S;
        use crate::{PointInLoopError as L, Uncrossable, UncrossableCarrier};
        use geom_core::MarginDiag;
        let diag = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).expect("a well-formed band"),
            predicate: Some("bool_curved_contain_carrier"),
            terminal_sliver: false,
        };
        let face = FaceKey::default();
        let r#loop = LoopKey::default();
        let u = Uncrossable {
            r#loop,
            edge: crate::entity::EdgeKey::default(),
            carrier: UncrossableCarrier::Spline,
        };
        let two =
            |(why, recourse, _): (Cow<'static, str>, Cow<'static, str>, Standing)| (why, recourse);
        let read = |e: S| two(super::classify_contain(&ContainError::Curved(e)));
        let top = |e: ContainError| two(super::classify_contain(&e));
        // The arms the face door also raises at its top level read as
        // that top-level arm does.
        for (carried, own) in [
            (
                S::Escalated { face, diag },
                ContainError::Escalated {
                    decision: None,
                    escalation: crate::Escalation::Margin,
                    diag,
                },
            ),
            (
                S::Loop(L::Escalated {
                    r#loop,
                    decision: crate::LoopDecision::Boundary,
                    escalation: crate::Escalation::Margin,
                    diag,
                }),
                ContainError::Escalated {
                    decision: Some(crate::LoopDecision::Boundary.into()),
                    escalation: crate::Escalation::Margin,
                    diag,
                },
            ),
            (S::RayExhausted, ContainError::RayExhausted(r#loop)),
            (
                S::Loop(L::RayExhausted { r#loop }),
                ContainError::RayExhausted(r#loop),
            ),
            (
                S::Loop(L::CorruptLoop { r#loop }),
                ContainError::LoopUnreadable(r#loop),
            ),
            (S::Loop(L::Uncrossable(u)), ContainError::Uncrossable(u)),
            (
                S::EdgeCarrierUnsupported { face, cause: u },
                ContainError::Uncrossable(u),
            ),
        ] {
            assert_eq!(read(carried.clone()), top(own), "{carried:?}");
        }
        // The door's own escalation names no decision: the unnamed lever.
        assert_eq!(
            read(S::Escalated { face, diag }).1,
            "Recourse: move the point clearly inside or outside the face"
        );
        // A poisoned margin adds the unreadable-margin note at rest, which
        // names the file, on the carried path as on the top-level one.
        let poisoned = Indeterminate {
            margin: MarginDiag::INVALID,
            ..diag
        };
        for carried in [
            S::Escalated {
                face,
                diag: poisoned,
            },
            S::Loop(L::Escalated {
                r#loop,
                decision: crate::LoopDecision::Ray,
                escalation: crate::Escalation::Margin,
                diag: poisoned,
            }),
        ] {
            assert!(
                read(carried.clone())
                    .1
                    .ends_with(geom_core::UNREADABLE_STORED_MARGIN_NOTE),
                "{carried:?}"
            );
        }
        // Every ray grazed a point the pre-pass placed off the boundary:
        // nothing about it is close, at either level.
        assert_eq!(
            top(ContainError::RayExhausted(r#loop)),
            (super::GRAZED.into(), geom_core::MOVE_RECOURSE.into())
        );
        assert_eq!(read(S::Loop(L::CorruptLoop { r#loop })).1, super::DEFECT);
        // The solid door's own arena claims: defects at rest.
        for e in [
            S::CorruptFace { face },
            S::NoSuchSolid {
                solid: crate::entity::SolidKey::default(),
            },
        ] {
            assert_eq!(read(e.clone()).1, super::DEFECT, "{e:?}");
        }
        assert!(read(S::CorruptFace { face }).0.contains("broken"));
        // Each off-plane cause names what lies off the plane, and all
        // three are the kernel's or the file's.
        let off_plane = |cause| read(S::Loop(L::OffPlane(crate::OffPlane { r#loop, cause })));
        let [lp, query, normal] = [
            crate::OffPlaneCause::Loop {
                edge: crate::entity::EdgeKey::default(),
            },
            crate::OffPlaneCause::Query,
            crate::OffPlaneCause::NormalNotUnit,
        ]
        .map(off_plane);
        for (cause, (why, recourse), names) in [
            ("Loop", &lp, "boundary"),
            ("Query", &query, "a point"),
            ("NormalNotUnit", &normal, "normal"),
        ] {
            assert_eq!(*recourse, super::DEFECT, "{cause}");
            assert!(why.contains(names), "{cause}: {why}");
        }
        // A solid in band of zero volume passes check 7, so it is the
        // model's to fix, not a defect.
        let zero = read(S::ZeroVolumeBody);
        assert_ne!(zero.1, super::DEFECT);
        assert!(zero.1.contains("encloses a volume"), "{}", zero.1);
        // What the door has no arm for yet.
        let spline = read(S::KindUnsupported {
            face,
            kind: geom::SurfaceKind::Nurbs,
        });
        assert_eq!(spline.1, super::NOT_YET_ENDING);
        assert!(spline.0.contains("spline (NURBS) surface"), "{}", spline.0);
        assert_eq!(read(S::VolumeUncertified).1, super::NOT_YET_ENDING);
        for e in [
            S::PartialSphereFace { face },
            S::PartialConeFace { face },
            S::PartialTorusFace { face },
            S::PartialSplineFace { face },
            S::WallOutlineUnsupported { face },
        ] {
            assert_eq!(
                read(e.clone()),
                (
                    "a curved face's trim is one the check cannot yet read".into(),
                    super::NOT_YET_ENDING.into()
                ),
                "{e:?}"
            );
        }
    }

    /// **A straddle's enclosure is a margin that was read**: the census's
    /// escalation of two decided bounds straddling the band (a crossing
    /// cut's `pm_census_ef_cross_arc_straddle`) ends in the coincidence
    /// menu, where the poisoned margin it carried before the enclosure
    /// ended in the defect ending.
    #[test]
    fn too_close_reads_a_straddle_as_a_margin_that_was_read() {
        use geom_core::{Decided, Sign};
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let straddle = geom_core::k_stats::straddle(
            "pm_census_ef_cross_arc_straddle",
            Decided {
                sign: Sign::Zero,
                margin: geom_core::MarginDiag::value(0.5 * band.zero()),
            },
            Decided {
                sign: Sign::Positive,
                margin: geom_core::MarginDiag::value(3.0 * band.escalate()),
            },
            band,
        );
        assert_eq!(
            super::too_close(&straddle.margin).render(Reading::AtRest),
            format!("Recourse: {}", geom_core::COINCIDENCE_RECOURSE)
        );
        assert_eq!(
            super::too_close(&geom_core::MarginDiag::INVALID).render(Reading::AtRest),
            super::DEFECT
        );
    }

    /// `too_close` spells the shared coincidence menu, once in
    /// `geom_core`, on a margin that was read.
    #[test]
    fn too_close_spells_the_shared_menu() {
        let menu = geom_core::COINCIDENCE_RECOURSE;
        assert_eq!(
            super::too_close(&geom_core::MarginDiag::value(5e-9)).render(Reading::AtRest),
            format!("Recourse: {menu}")
        );
    }

    /// **A poisoned margin at a coincidence-menu ending ends in the
    /// defect ending at rest** (D4 ¶1 (i)): no declaration and no move
    /// makes an unreadable margin readable, so neither arm of the menu is
    /// offered. Both of `too_close`'s readers: the census's own escalation,
    /// and the chart-region overlap it carries.
    #[test]
    fn a_poisoned_coincidence_menu_ends_in_the_defect_ending() {
        use crate::chart_region::ChartRegionError as R;
        let cause = Indeterminate {
            margin: geom_core::MarginDiag::INVALID,
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: Some("material_wedge_side"),
            terminal_sliver: false,
        };
        let rows = [
            ("census", ValidationError::CensusEscalated { cause }),
            (
                "chart region",
                ValidationError::CensusUnsupported {
                    subject: CensusSubject::FacePair(FaceKey::default(), FaceKey::default()),
                    cause: CensusUnsupportedCause::ChartRegion(R::Escalated(cause)),
                },
            ),
        ];
        for (label, e) in rows {
            let text = e.render(geom_brep::recourse::Reading::AtRest);
            assert!(
                text.ends_with(&format!(". {DEFECT}")),
                "{label}: the defect ending, alone: {text}"
            );
            assert!(!text.contains("declare"), "{label}: {text}");
        }
    }

    /// No ending this module renders tells the user to lower the
    /// tolerance (D4 ¶1 (i)): a tolerance is tightened only on a
    /// band-decided arm of a sized decision, conditionally and with its
    /// value.
    #[test]
    fn no_validate_ending_says_lower_the_tolerance() {
        let problems: Vec<_> = crate::test_support_samples::validation_error_samples()
            .iter()
            .map(|(label, e)| (label, e.render(geom_brep::recourse::Reading::AtRest)))
            .filter(|(_, text)| text.contains("lower the tolerance"))
            .map(|(label, text)| format!("{label}: {text}"))
            .collect();
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// **A boundary row not shown on its face ends by the door, and a read
    /// in band by its lever** (D3, D4 ¶1 (iv)): `incidence_ending` at rest,
    /// and the finding's own build-door text. A boundary decided off its
    /// face is a stored contradiction at rest (the kernel-or-file ending)
    /// and the kernel's defect at a build; one read in band, at a
    /// degenerate pose ([`geom_brep::OffMargin::InBand`]) or undecided,
    /// ends in the geometry's lever at both doors, never a defect, and is
    /// not said to mismatch its face.
    #[test]
    fn a_boundary_curve_off_its_face_ends_by_the_door_and_in_band_by_its_lever() {
        use crate::pcurves::PcurveMintError as M;
        use geom_brep::PcurveCertifyError as C;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let off = C::Incidence(geom_brep::IncidenceRefusal::off_chart(
            geom::SurfaceKind::Sphere,
            geom::CurveKind::Line,
            "the line's points are not on the chart (its distance from the chart is past the band somewhere in its span)",
            None,
        ));
        let undecided = C::Incidence(geom_brep::IncidenceRefusal::undecided(
            0,
            Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band,
                predicate: Some("pcurve_sphere_chart_incident"),
                terminal_sliver: false,
            },
        ));
        let at_pose = C::Incidence(geom_brep::IncidenceRefusal::off_chart(
            geom::SurfaceKind::Cone,
            geom::CurveKind::Line,
            "the line is not shown off the plane through the apex",
            Some(geom_brep::OffMargin::InBand(geom_core::MarginDiag::value(
                4e-10,
            ))),
        ));
        // (refusal, its reason at rest, the lever of a read in band)
        for (error, reason, lever) in [
            (off, incidence_reasons::OFF, None),
            (
                undecided,
                incidence_reasons::UNSHOWN,
                Some(geom_brep::recourse::INCIDENCE_UNSHOWN.lever),
            ),
            (
                at_pose,
                incidence_reasons::AT_POSE,
                Some(geom_brep::recourse::INCIDENCE_AT_POSE.lever),
            ),
        ] {
            let finding = M::Certify {
                half_edge: crate::entity::HalfEdgeKey::default(),
                error: error.clone(),
            };
            let (why, ending, _) = classify_pcurve(&finding);
            assert_eq!(why, reason, "{error:?}");
            let built = finding.render(geom_brep::recourse::Reading::Build);
            match lever {
                None => {
                    assert_eq!(ending, DEFECT, "{error:?}: a definite miss at rest");
                    assert!(
                        built.ends_with(geom_core::KERNEL_DEFECT_ENDING),
                        "{error:?}: a definite miss at a build is the kernel's: {built}"
                    );
                }
                Some(lever) => {
                    for (door, text) in [("rest", ending.as_ref()), ("build", built.as_str())] {
                        assert!(text.contains(lever), "{error:?} at {door}: {text}");
                        for word in ["defect", "loosen", "tighten", "declared"] {
                            assert!(!text.contains(word), "{error:?} at {door}: {word}: {text}");
                        }
                    }
                }
            }
        }
    }

    /// **A fitted certificate's reason at rest follows the decision it
    /// ends by**: a class no enclosure is written for is the kernel's
    /// "cannot yet", never a boundary that does not match its face; the
    /// image producer's own defect is.
    #[test]
    fn a_fitted_certificates_reason_at_rest_follows_its_ending() {
        use geom_brep::pcurve_cache::FittedEnding;
        let reason = |ending| {
            classify_pcurve(&crate::pcurves::PcurveMintError::Certify {
                half_edge: crate::entity::HalfEdgeKey::default(),
                error: geom_brep::PcurveCertifyError::FittedCertificate {
                    limb: None,
                    what: "probe",
                    magnitude: None,
                    ending,
                },
            })
        };
        let (why, recourse, _) = reason(FittedEnding::NotYet);
        assert_eq!(why, "the kernel cannot yet map a boundary of this kind");
        assert!(
            recourse.starts_with(geom_core::NOT_YET_ENDING),
            "{recourse}"
        );
        let (why, recourse, _) = reason(FittedEnding::Defect);
        assert_eq!(why, WRONG);
        assert_eq!(recourse, DEFECT);
        let (why, _, _) = reason(FittedEnding::FootUnsettled);
        assert!(why.contains("foot") && why != WRONG, "{why}");
    }

    /// **An edge certificate's incidence refusal at rest takes the reason
    /// of what was read and ends by the door**, through the one reason
    /// table both windows read ([`incidence_reasons`]): decided off (with
    /// no margin or past the pose), [`incidence_reasons::OFF`] and the
    /// stored culprit; read in band at a pose, [`incidence_reasons::AT_POSE`]
    /// and the pose lever; undecided, [`incidence_reasons::UNSHOWN`] and
    /// its lever. A read in band never ends in a defect.
    #[test]
    fn an_edge_certificate_at_rest_reads_its_incidence() {
        use geom_brep::OffMargin;
        use geom_core::MarginDiag;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let off = |margin| {
            CertifyError::Incidence(geom_brep::IncidenceRefusal::off_chart(
                geom::SurfaceKind::Cone,
                geom::CurveKind::Circle,
                "WHY",
                margin,
            ))
        };
        let rows = [
            (off(None), incidence_reasons::OFF, None),
            (
                off(Some(OffMargin::Past(MarginDiag::value(4e-7)))),
                incidence_reasons::OFF,
                None,
            ),
            (
                off(Some(OffMargin::InBand(MarginDiag::value(4e-10)))),
                incidence_reasons::AT_POSE,
                Some(geom_brep::recourse::INCIDENCE_AT_POSE.lever),
            ),
            (
                CertifyError::Incidence(geom_brep::IncidenceRefusal::undecided(
                    0,
                    Indeterminate {
                        margin: MarginDiag::value(5e-9),
                        band,
                        predicate: Some("pcurve_sphere_chart_incident"),
                        terminal_sliver: false,
                    },
                )),
                incidence_reasons::UNSHOWN,
                Some(geom_brep::recourse::INCIDENCE_UNSHOWN.lever),
            ),
        ];
        for (error, reason, lever) in rows {
            let (why, ending, _) = classify_certify(&error);
            assert_eq!(why, reason, "{error:?}");
            match lever {
                None => assert_eq!(ending, geom_core::KERNEL_OR_FILE_DEFECT_ENDING, "{error:?}"),
                Some(lever) => {
                    assert!(ending.contains(lever), "{error:?}: {ending}");
                    assert!(!ending.contains("defect"), "{error:?}: {ending}");
                }
            }
        }
    }

    /// Each own-close refusal ends as its decision gives the arm it
    /// reports, read at rest: a sized decision's lever with the tolerance
    /// its in-band margin gives, a residual's last resort or defect, and
    /// the lever alone where the margin gives no size on the accepted
    /// side or the refusal does not carry its decision.
    #[test]
    fn own_close_endings_follow_their_decisions() {
        use geom_brep::recourse::Classified;
        use geom_brep::{PcurveCertifyError, PcurveCheck};
        use geom_core::{KERNEL_LIMIT_RECOURSE, MarginDiag};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let diag = |margin| Indeterminate {
            margin,
            band,
            // UNDECIDED-NAME: the cause each own-close ending is read for
            predicate: Some("a_margin"),
            terminal_sliver: false,
        };
        let in_band = diag(MarginDiag::value(5e-9));
        let straddles = diag(MarginDiag::enclosure(-2e-9, 4e-9));
        let edge = EdgeKey::default();
        let face = FaceKey::default();
        let vertex = crate::entity::VertexKey::default();
        let sliver = |check, cause| ValidationError::SliverDihedral { edge, check, cause };
        let pcurve = |error| ValidationError::Pcurve {
            finding: crate::pcurves::PcurveMintError::Certify {
                half_edge: crate::entity::HalfEdgeKey::default(),
                error,
            },
        };
        let rows = [
            (
                "wedge, in band",
                sliver(WedgeCheck::Dihedral, in_band),
                "the angle between two faces at an edge is undecided \
                 (a sliver). Recourse: move the geometry so the faces meet either clearly \
                 creased or clearly smooth, or, if this angle is intended, tighten the \
                 tolerance below 5e-10 m"
                    .to_owned(),
            ),
            (
                "wedge arm, in band",
                sliver(WedgeCheck::Arm, in_band),
                "whether an edge is between faces wide enough, for how they curve, to measure \
                 their angle is undecided. Recourse: move the geometry so \
                 that edge's faces clearly run farther and none curves tightly there, or, \
                 if this width or the gap its faces open is intended, tighten the tolerance \
                 below 5e-10 m"
                    .to_owned(),
            ),
            (
                "wedge arm, zero band",
                sliver(WedgeCheck::Arm, diag(MarginDiag::value(5e-10))),
                "Recourse: move the geometry so that edge's faces clearly run farther and none \
                 curves tightly there, or, if this width or the gap its faces open is \
                 intended, tighten the tolerance below 5e-11 m"
                    .to_owned(),
            ),
            (
                "no wedge arm, in the zero band",
                ValidationError::NoDihedralArm {
                    edge,
                    verdict: Refused::Zero(Classified {
                        margin: MarginDiag::value(5e-10),
                        band,
                    }),
                },
                "an edge is not between faces wide enough, for how they curve, to measure their \
                 angle. Recourse: move the geometry so that edge's faces clearly run farther \
                 and none curves tightly there, or, if this width or the gap its faces \
                 open is intended, tighten the tolerance below 5e-11 m"
                    .to_owned(),
            ),
            (
                "no wedge arm, at a cone apex",
                ValidationError::NoDihedralArm {
                    edge,
                    verdict: Refused::Zero(Classified {
                        margin: MarginDiag::value(0.0),
                        band,
                    }),
                },
                "Recourse: move the geometry so that edge's faces clearly run farther and none \
                 curves tightly there; faces of no extent or a cone's point leave no angle to \
                 measure"
                    .to_owned(),
            ),
            (
                "wedge, straddling",
                sliver(WedgeCheck::Dihedral, straddles),
                "Recourse: move the geometry so the faces meet either clearly creased or clearly \
                 smooth"
                    .to_owned(),
            ),
            (
                "second order, in band",
                sliver(WedgeCheck::SecondOrder, in_band),
                "whether two faces meeting smoothly at an edge curve apart there is undecided. \
                 Recourse: move the geometry so the faces either \
                 clearly curve apart where they touch or clearly share their curvature there, \
                 or, if this curvature difference is intended, tighten the tolerance below \
                 5e-10 m"
                    .to_owned(),
            ),
            (
                "material pairing, in band",
                sliver(WedgeCheck::MaterialPairing, in_band),
                "which side of an edge the material of its two smoothly meeting faces lies on \
                 is undecided. Recourse: move the geometry so that edge's faces clearly run \
                 farther and none curves tightly there, or, if this length is intended, \
                 tighten the tolerance below 5e-10 m"
                    .to_owned(),
            ),
            (
                "material pairing, poisoned",
                sliver(WedgeCheck::MaterialPairing, diag(MarginDiag::INVALID)),
                format!(
                    "Recourse: move the geometry so that edge's faces clearly run farther and none \
                     curves tightly there; {}",
                    geom_core::UNREADABLE_STORED_MARGIN_NOTE
                ),
            ),
            (
                "material side",
                sliver(WedgeCheck::MaterialSide, in_band),
                format!(
                    "which side of an edge the material of its two smoothly meeting faces lies \
                     on could not be read consistently along it. {DEFECT}"
                ),
            ),
            (
                "corner off its plane, in band",
                ValidationError::PlanarFaceEscalated {
                    face,
                    vertex,
                    cause: in_band,
                },
                "Recourse: move the geometry so the boundary lies clearly on the face it \
                 bounds at this tolerance"
                    .to_owned(),
            ),
            (
                "corner off its plane",
                ValidationError::PlanarFaceResidual { face, vertex },
                DEFECT.to_owned(),
            ),
            (
                "edge off its plane, in band",
                ValidationError::PlanarBoundaryEscalated {
                    face,
                    edge,
                    cause: in_band,
                },
                "Recourse: move the geometry so the boundary lies clearly on the face it \
                 bounds at this tolerance"
                    .to_owned(),
            ),
            (
                "hole against its outline, in band",
                ValidationError::RingContactEscalated {
                    face,
                    ring: crate::entity::LoopKey::default(),
                    source: in_band,
                },
                HOLE_INSIDE.to_owned(),
            ),
            (
                "pcurve span, in band",
                pcurve(PcurveCertifyError::Escalated {
                    check: PcurveCheck::ParamSpan,
                    sample: 0,
                    cause: in_band,
                }),
                "Recourse: move the geometry so this edge runs forward over a clear length, or, if \
                 this length is intended, tighten the tolerance below 5e-10 m"
                    .to_owned(),
            ),
            (
                "pcurve map residual, in band",
                pcurve(PcurveCertifyError::Escalated {
                    check: PcurveCheck::MapResidual,
                    sample: 0,
                    cause: in_band,
                }),
                KERNEL_LIMIT_RECOURSE.to_owned(),
            ),
            (
                "pcurve map residual, definite",
                pcurve(PcurveCertifyError::ResidualExceeded {
                    check: PcurveCheck::MapResidual,
                    sample: 3,
                }),
                format!("the stored boundary does not match the face. {DEFECT}"),
            ),
            (
                "pcurve envelope, definite",
                pcurve(PcurveCertifyError::ResidualExceeded {
                    check: PcurveCheck::Envelope,
                    sample: 0,
                }),
                format!(
                    "the check's certified bound on how far the stored boundary strays from the \
                     face exceeds the tolerance. {KERNEL_LIMIT_RECOURSE}"
                ),
            ),
            (
                "pcurve envelope term, definite",
                pcurve(PcurveCertifyError::ResidualExceeded {
                    check: PcurveCheck::EnvelopeTerm(geom_brep::EnvelopeTerm::Radius),
                    sample: 0,
                }),
                format!(
                    "the check's certified bound on how far the stored boundary strays from the \
                     face exceeds the tolerance. {KERNEL_LIMIT_RECOURSE}"
                ),
            ),
            (
                "pcurve fitted hull sup, definite",
                pcurve(PcurveCertifyError::FittedLimb {
                    limb: geom_brep::SsiLimb::HullSupChart,
                    margin: MarginDiag::value(5e-8),
                }),
                format!(
                    "the check's certified bound on how far the stored boundary strays from the \
                     face exceeds the tolerance. {KERNEL_LIMIT_RECOURSE}"
                ),
            ),
            (
                "pcurve fitted hull value at a break, definite",
                pcurve(PcurveCertifyError::FittedLimb {
                    limb: geom_brep::SsiLimb::HullValueChart,
                    margin: MarginDiag::value(1.4e-3),
                }),
                format!("the stored boundary does not match the face. {DEFECT}"),
            ),
            (
                "pcurve azimuth past a period",
                pcurve(PcurveCertifyError::AzimuthPeriodExceeded),
                format!("the stored boundary does not match the face. {DEFECT}"),
            ),
            (
                "pcurve azimuth headroom, in band",
                pcurve(PcurveCertifyError::Escalated {
                    check: PcurveCheck::AzimuthPeriod,
                    sample: 0,
                    cause: in_band,
                }),
                "Recourse: move the geometry so this arc stays clearly short of a full turn, or, \
                 if this arc is intended, tighten the tolerance below 5e-10 m"
                    .to_owned(),
            ),
            (
                "pcurve mint, decision not carried",
                ValidationError::Pcurve {
                    finding: crate::pcurves::PcurveMintError::Escalated {
                        half_edge: crate::entity::HalfEdgeKey::default(),
                        cause: in_band,
                    },
                },
                "the boundary is undecided. There is no way through yet".to_owned(),
            ),
            (
                "pcurve mint, poisoned",
                ValidationError::Pcurve {
                    finding: crate::pcurves::PcurveMintError::Escalated {
                        half_edge: crate::entity::HalfEdgeKey::default(),
                        cause: diag(MarginDiag::INVALID),
                    },
                },
                format!(
                    "There is no way through yet; {}",
                    geom_core::UNREADABLE_STORED_MARGIN_NOTE
                ),
            ),
            (
                "pcurve fitted certificate's hull, in band",
                pcurve(PcurveCertifyError::FittedEscalated {
                    decision: geom_brep::SsiDecision::Limb(geom_brep::SsiLimb::HullSup),
                    cause: in_band,
                }),
                "Recourse: loosen the tolerance, as a last resort; this refusal may indicate a \
                 kernel bug worth reporting"
                    .to_owned(),
            ),
        ];
        for (row, error, ending) in rows {
            let text = error.render(geom_brep::recourse::Reading::AtRest);
            assert!(text.ends_with(&ending), "{row}: {text}");
        }
    }

    /// **Check 4 reads the rung the dihedral escalated on, and the arm's
    /// own verdict**: `classify_dihedral`'s real escalations, taken
    /// through [`dihedral_finding`] as the edge loop takes them. An
    /// in-band arm is a sliver of the arm's decision; the cone apex's
    /// arm is decided zero, so it is the definite `NoDihedralArm`, never
    /// "undecided"; both name the faces' reach and bend, never
    /// an angle, and neither says the margin was unreadable. A
    /// near-tangent wedge keeps the angle.
    #[test]
    fn a_dihedral_escalation_ends_as_the_rung_it_escalated_on() {
        use geom_core::Vec3;
        let band = Band::linear(Tol::witness()).unwrap();
        let plane = |normal: Vec3<f64>, u_ref| Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), normal, u_ref),
        };
        let floor = plane(Vec3::unit_z(), Vec3::unit_x());
        let wall = plane(Vec3::unit_x(), Vec3::unit_y());
        let cone = Surface::Cone {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(std::f64::consts::FRAC_PI_6),
        };
        let theta = 3.0 * Tol::witness().get().eps;
        let tilted = plane(Vec3::new(theta.sin(), 0.0, theta.cos()), Vec3::unit_y());
        let in_band_arm = (band.zero() + band.escalate()) / 2.0;
        #[derive(Debug, PartialEq)]
        enum Reads {
            ArmUndecided,
            NoArm,
            Angle,
        }
        let rows = [
            (
                "an in-band arm",
                &floor,
                &wall,
                in_band_arm,
                Reads::ArmUndecided,
            ),
            ("the cone apex", &cone, &floor, 1.0, Reads::NoArm),
            ("a near-tangent wedge", &floor, &tilted, 1.0, Reads::Angle),
        ];
        for (row, s1, s2, extent, want) in rows {
            let extent = geom_core::test_support::fixture_lever(extent);
            let escalation = geom_brep::classify_dihedral(
                s1,
                s2,
                Point3::origin(),
                geom_brep::ReachBounds::exact(extent),
                band,
            )
            .expect_err("each pose escalates");
            let finding = dihedral_finding(EdgeKey::default(), escalation);
            let text = finding.render(geom_brep::recourse::Reading::AtRest);
            let got = match finding {
                ValidationError::SliverDihedral {
                    check: WedgeCheck::Arm,
                    ..
                } => Reads::ArmUndecided,
                ValidationError::NoDihedralArm { .. } => Reads::NoArm,
                ValidationError::SliverDihedral {
                    check: WedgeCheck::Dihedral,
                    ..
                } => Reads::Angle,
                other => panic!("{row}: {other:?}"),
            };
            assert_eq!(got, want, "{row}: {text}");
            let reads_the_arm = text
                .contains("move the geometry so that edge's faces clearly run farther")
                && !text.contains("angle is intended");
            assert_eq!(reads_the_arm, want != Reads::Angle, "{row}: {text}");
            assert!(!text.contains("unreadable"), "{row}: {text}");
            if want == Reads::ArmUndecided {
                assert!(
                    text.contains("whether an edge is between faces wide enough"),
                    "{row}: {text}"
                );
            }
            if want == Reads::NoArm {
                assert!(
                    text.starts_with("an edge is not between faces wide enough")
                        && !text.contains("too close")
                        && text.ends_with("no angle to measure"),
                    "{row}: {text}"
                );
            }
        }
    }

    /// **The dihedral's arm decision is told in one shape at every door**
    /// (D4 ¶1 (iv)): every question or definite answer about the folded
    /// lever arm composes [`geom_brep::DIHEDRAL_ARM_CLAUSE`], rendered
    /// here door by door: certify's undecided and definite whys at rest
    /// and its definite `Display`, check 4's undecided lead and definite
    /// finding, the boolean seam's subject, and the merge door's
    /// kept-boundary arm. A definite arm names no tolerance before its
    /// recourse: the exact zero no tolerance decides reads it too.
    /// Certify's [`CertCheck`] word is a noun naming the width, not the
    /// question, so it is held to that noun. The pin reads rendered text,
    /// so a door that re-spells the clause identically rather than
    /// composing the const passes it; that copy goes unseen until the
    /// clause changes. The SSI march's question is
    /// worded apart, held below until
    /// `work/ssiarith/ssi-march-reports-a-collapsed-arm-as-too-close-to-call.md`
    /// lands it.
    #[test]
    fn the_dihedral_arm_is_told_in_one_shape() {
        use geom_brep::DIHEDRAL_ARM_CLAUSE as SHAPE;
        use geom_brep::recourse::Classified;
        use geom_core::MarginDiag;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let zero = Refused::Zero(Classified {
            margin: MarginDiag::value(0.0),
            band,
        });
        let in_band = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band,
            predicate: Some("dihedral_arm"),
            terminal_sliver: false,
        };
        let collapsed = CertifyError::ArmCollapsed {
            sample: 4,
            verdict: zero,
        };
        let no_arm = ValidationError::NoDihedralArm {
            edge: EdgeKey::default(),
            verdict: zero,
        };
        let merge = crate::merge_faces::MergeCoplanarError::KeptBoundaryUndecided {
            face: FaceKey::default(),
            edge: EdgeKey::default(),
            escalation: geom_brep::MustCarryEscalation::at(geom_brep::MustCarryRung::Arm, in_band),
        };
        let tellings = [
            (
                "certify, undecided at rest",
                certify_undecided(CertCheck::TransversalityArm).to_owned(),
            ),
            (
                "certify, definite at rest",
                classify_certify(&collapsed).0.to_owned(),
            ),
            ("certify, definite", collapsed.to_string()),
            ("check 4, undecided", WedgeCheck::Arm.lead().to_owned()),
            (
                "check 4, definite",
                no_arm.render(geom_brep::recourse::Reading::AtRest),
            ),
            (
                "boolean seam",
                crate::boolean::LeverArm::Seam.subject().to_owned(),
            ),
            (
                "merge, kept boundary",
                merge.render(geom_brep::recourse::Reading::Build),
            ),
        ];
        for (door, text) in &tellings {
            assert!(text.contains(SHAPE), "{door}: {text}");
        }
        for (door, text) in [&tellings[1], &tellings[2], &tellings[4]] {
            let lead = text.split("Recourse:").next().unwrap();
            assert!(!lead.contains("tolerance"), "{door}: {text}");
        }
        assert!(
            merge.render(geom_brep::recourse::Reading::Build).ends_with(
                &geom_brep::DIHEDRAL_ARM.recourse(
                    geom_brep::recourse::RefusedArm::Undecided(&in_band),
                    geom_brep::recourse::Reading::Build,
                )
            ),
            "the merge door ends the arm as the dihedral's: {merge_at}",
            merge_at = merge.render(geom_brep::recourse::Reading::Build)
        );
        assert_eq!(
            CertCheck::TransversalityArm.to_string(),
            "the width the faces' angle is measured across",
            "certify's word is a noun for the width"
        );
        let ssi = geom_brep::SsiError::Escalated {
            decision: geom_brep::TraceDecision::TransversalityArm,
            cause: in_band,
        }
        .to_string();
        assert!(
            !ssi.contains(SHAPE),
            "the SSI march now tells the arm in the shape: move it into the rendered list \
             above and close the ssimarch row's question half: {ssi}"
        );
    }

    /// **Check 6's findings from a seam region's cover census**, arm by
    /// arm: an over-cover and a census in the band refuse, by name; a
    /// region covered once, members whose bits disagree (check 4's
    /// lamina) and a refused derivation add nothing. No body reaches the
    /// band or a refused census (`geom_brep::props::sphere_region_cover`'s
    /// slack and count), so their arms are pinned here.
    #[test]
    fn the_cover_census_findings_are_check_6s() {
        use geom_brep::props::{PropsError, SeamCover};
        let face = FaceKey::default();
        assert_eq!(
            census_finding(face, Ok(SeamCover::Over { times: 3 })),
            Some(ValidationError::SeamRegionOvercovered { face, times: 3 })
        );
        assert_eq!(
            census_finding(face, Ok(SeamCover::Unresolved)),
            Some(ValidationError::SeamRegionCoverUnresolved { face })
        );
        for quiet in [
            Ok(SeamCover::Once),
            Ok(SeamCover::MixedSense),
            Err(PropsError::SphereLoop {
                what: "props_sphere_region_cover_untiled",
            }),
        ] {
            assert_eq!(census_finding(face, quiet), None);
        }
    }

    #[test]
    fn errors_display_without_panicking() {
        // At least one sample per `ValidationError` variant, from the
        // shared list a downstream refusal-budget row renders too
        // (`crate::test_support_samples`), indexed by the enum's own
        // compiler-derived companion: `ValidationErrorKind` supplies
        // both the index and the count, so a variant added without a
        // sample fails this row by name — and, once sampled, is held
        // to the budget there — and nothing here restates the enum.
        use strum::{EnumCount as _, IntoEnumIterator as _};
        let all = crate::test_support_samples::validation_error_samples();
        // The two derives agree on order: `from(err) as usize` is
        // the declaration index and `iter()` walks the same
        // sequence, so zipping them below pairs each flag with the
        // kind it stands for. Asserted rather than assumed.
        for (i, kind) in ValidationErrorKind::iter().enumerate() {
            assert_eq!(kind as usize, i, "EnumIter order is the discriminant order");
        }
        let mut covered = [false; ValidationErrorKind::COUNT];
        for (_, err) in &all {
            // Display and Error are wired up; content is human-oriented.
            assert!(!err.render(geom_brep::recourse::Reading::AtRest).is_empty());
            let _: &dyn std::error::Error = err;
            covered[ValidationErrorKind::from(err) as usize] = true;
        }
        let missing: Vec<ValidationErrorKind> = ValidationErrorKind::iter()
            .zip(covered)
            .filter_map(|(kind, seen)| (!seen).then_some(kind))
            .collect();
        assert!(
            missing.is_empty(),
            "every ValidationError variant needs a Display sample; missing {missing:?}",
        );
        let nested = crate::test_support_samples::nested_coverage_gaps();
        assert!(
            nested.is_empty(),
            "every variant of every enum an arm renders whole needs a sample; missing {nested:?}",
        );
    }

    // ------------------------------------------------------------------
    // Pass 9: arity floors.
    // ------------------------------------------------------------------

    #[test]
    fn solid_without_shells_is_reported() {
        let mut t = pillow(Tol::witness());
        // Solids are containment roots — nothing anchors them, so a bare
        // solid trips ONLY the arity floor.
        let bare = t.body.add_solid(Solid { shells: vec![] }, prov());
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::SolidWithoutShells { solid: bare }])
        );
    }

    #[test]
    fn shell_without_faces_is_reported() {
        let mut t = pillow(Tol::witness());
        // Owned and back-pointed correctly — the missing faces are the
        // only defect (contrast the orphan-shell test, where BOTH fire).
        let sh2 = t.body.add_shell(
            Shell {
                faces: vec![],
                solid: t.solid,
            },
            prov(),
        );
        t.body.get_solid_mut(t.solid).unwrap().shells.push(sh2);
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::ShellWithoutFaces { shell: sh2 }])
        );
    }

    // ------------------------------------------------------------------
    // Pass 10: edge-adjacency shell coherence.
    // ------------------------------------------------------------------

    #[test]
    fn face_moved_to_second_shell_is_caught() {
        // The PR 1 review's named gap at pillow scale: move face B to a
        // fresh solid+shell with membership and back-pointers fully
        // self-consistent. Passes 1–7 accept it (they never compare an
        // edge's two shells); pass 10 reports both shared edges, in edge
        // arena order, and nothing else does.
        let mut t = pillow(Tol::witness());
        let solid2 = t.body.add_solid(Solid { shells: vec![] }, prov());
        let shell2 = t.body.add_shell(
            Shell {
                faces: vec![t.face_b],
                solid: solid2,
            },
            prov(),
        );
        t.body.get_solid_mut(solid2).unwrap().shells.push(shell2);
        t.body.get_shell_mut(t.shell).unwrap().faces = vec![t.face_a];
        t.body.get_face_mut(t.face_b).unwrap().shell = shell2;
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::EdgeAcrossShells {
                    edge: t.edges[0],
                    shell_plus: t.shell,
                    shell_minus: shell2,
                },
                ValidationError::EdgeAcrossShells {
                    edge: t.edges[1],
                    shell_plus: t.shell,
                    shell_minus: shell2,
                },
            ])
        );
    }

    #[test]
    fn cube_face_moved_to_second_shell_is_caught() {
        // The scenario exactly as the PR 1 review posed it: an
        // operator-built cube with one side face moved to a second
        // solid+shell: four cross-shell edges (pass 10), and nothing
        // else.
        let t = declined_cube::<f64>(Tol::witness());
        let mut body = t.body;
        let front = t.mefs[1].face;
        let old_shell = body.get_face(front).unwrap().shell;
        let solid2 = body.add_solid(Solid { shells: vec![] }, prov());
        let shell2 = body.add_shell(
            Shell {
                faces: vec![front],
                solid: solid2,
            },
            prov(),
        );
        body.get_solid_mut(solid2).unwrap().shells.push(shell2);
        body.get_shell_mut(old_shell)
            .unwrap()
            .faces
            .retain(|&f| f != front);
        body.get_face_mut(front).unwrap().shell = shell2;

        let errors = validate(&body).unwrap_err();
        let crossings = errors
            .iter()
            .filter(|e| matches!(e, ValidationError::EdgeAcrossShells { .. }))
            .count();
        assert_eq!(crossings, 4, "the moved face's four edges cross shells");
        assert_eq!(errors.len(), 4, "nothing else fires");
    }

    // ------------------------------------------------------------------
    // Pass 12: bidirectional D5 provenance.
    // ------------------------------------------------------------------

    #[test]
    fn missing_provenance_is_reported() {
        let mut t = pillow(Tol::witness());
        t.body.face_provenance.remove(t.face_a);
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::MissingProvenance {
                entity: EntityId::Face(t.face_a),
            }])
        );
    }

    #[test]
    fn leaked_provenance_is_reported() {
        // The provenance-leak fixture: remove an entity through the
        // pub(crate) arena WITHOUT removing its record — the exact bug
        // a kill-side operator would have if it forgot its kill-hygiene
        // duty, and the reason the bidirectional check exists.
        let mut t = pillow(Tol::witness());
        let extra = t.body.add_solid(Solid { shells: vec![] }, prov());
        t.body.solids.remove(extra);
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::LeakedProvenance {
                entity: EntityId::Solid(extra),
            }])
        );
    }

    #[test]
    fn cross_pass_report_order_is_the_documented_one() {
        // One body with independent defects in passes 9, 10 and 12:
        // the report arrives in exactly pass order. (The per-pass tests
        // above pin intra-pass order; this pins the pass sequence.)
        let mut t = pillow(Tol::witness());
        let bare = t.body.add_solid(Solid { shells: vec![] }, prov()); // pass 9
        let solid2 = t.body.add_solid(Solid { shells: vec![] }, prov());
        let shell2 = t.body.add_shell(
            Shell {
                faces: vec![t.face_b],
                solid: solid2,
            },
            prov(),
        );
        t.body.get_solid_mut(solid2).unwrap().shells.push(shell2);
        t.body.get_shell_mut(t.shell).unwrap().faces = vec![t.face_a];
        t.body.get_face_mut(t.face_b).unwrap().shell = shell2; // pass 10
        let dead = t.body.add_solid(Solid { shells: vec![] }, prov());
        t.body.solids.remove(dead); // pass 12
        assert_eq!(
            validate(&t.body),
            Err(vec![
                ValidationError::SolidWithoutShells { solid: bare },
                ValidationError::EdgeAcrossShells {
                    edge: t.edges[0],
                    shell_plus: t.shell,
                    shell_minus: shell2,
                },
                ValidationError::EdgeAcrossShells {
                    edge: t.edges[1],
                    shell_plus: t.shell,
                    shell_minus: shell2,
                },
                ValidationError::LeakedProvenance {
                    entity: EntityId::Solid(dead),
                },
            ])
        );
    }

    // ------------------------------------------------------------------
    // The PR 3 carry: two empty loops on ONE vertex, in one face — the
    // state `kemr`'s empty-anchor proof panics on. Pass 5's
    // exclusive empty-loop ownership is the rule that catches it.
    // ------------------------------------------------------------------

    #[test]
    fn two_empty_loops_on_one_vertex_in_one_face_are_multiply_owned() {
        let mut t = mvfs_state();
        let ring = t.body.add_loop(
            Loop {
                boundary: LoopBoundary::Empty { vertex: t.vertex },
                face: t.face,
            },
            prov(),
        );
        t.body.get_face_mut(t.face).unwrap().rings.push(ring);
        assert_eq!(
            validate(&t.body),
            Err(vec![ValidationError::MultiplyOwned {
                child: EntityId::Vertex(t.vertex),
                owners: 2,
            }])
        );
    }

    // ------------------------------------------------------------------
    // Tier 2: validate_closed. Closed bodies pass; every scaffolding
    // state fails with exactly the right variants, in the documented
    // tier-2 order.
    // ------------------------------------------------------------------

    fn p(x: f64) -> Point3<f64> {
        Point3::new(x, 0.0, 0.0)
    }

    #[test]
    fn closed_fixtures_pass_tier_two() {
        // Raw-built closed families…
        assert_eq!(validate_closed(&pillow(Tol::witness()).body), Ok(()));
        assert_eq!(
            validate_closed(&ngon_pillow(1, Tol::witness()).body),
            Ok(())
        );
        assert_eq!(validate_closed(&raw_prism(4, Tol::witness()).body), Ok(()));
        // …and the operator-built acceptance bodies, genus 0 through 2.
        assert_eq!(
            validate_closed(&declined_cube::<f64>(Tol::witness()).body),
            Ok(())
        );
        assert_eq!(validate_closed(&ops_holed_box(Tol::witness()).body), Ok(()));
        assert_eq!(validate_closed(&ops_genus2(Tol::witness())), Ok(()));
    }

    /// **Check 9 decides KEY-SHARED loop pairs, and the guards that
    /// exempted them are gone.**
    ///
    /// Those two guards (`ov == rv`, `oedge == redge`) cited tier 1 as
    /// the net for a key-shared vertex or edge between a face's outer
    /// loop and its own ring. The citation was FALSE — passes 1 to 13
    /// were read end to end and none of them refuses that
    /// configuration; an umbrella pinch, whose two loops meet at a
    /// vertex they share by key rather than by position, walks a
    /// single orbit and validates. An exemption resting on a net that
    /// does not exist leaves exactly the shape this check is for
    /// unguarded, so it was removed.
    ///
    /// What is pinned here is the removal, in the maximal form of the
    /// case: a loop compared against ITSELF shares every vertex key
    /// and every edge key with itself, so both guards would have fired
    /// and both arms must now report a contact instead. It is a
    /// property of the predicate, asserted as one; the shapes it lets
    /// through when the keys are DISTINCT are pinned on real bodies by
    /// `verbs_shell::a_ring_standing_on_its_outer_loop_refuses_at_tier_3`.
    #[test]
    fn check_9_decides_a_key_shared_loop_pair() {
        let tol = Tol::witness();
        let body = ops_holed_box(tol).body;
        let band = Band::linear(tol).expect("the run's band");
        let mut seen = 0;
        for (_, face) in body.faces() {
            for lk in face.loop_keys() {
                let Some(cycle) = loop_cycle_of(&body, lk) else {
                    continue;
                };
                if cycle.is_empty() {
                    continue;
                }
                seen += 1;
                match ring_outer_contact(&body, lk, lk, band) {
                    RingOuterVerdict::Contact(_) => {}
                    RingOuterVerdict::Disjoint => panic!(
                        "loop {lk:?} does not meet ITSELF — the key-shared exemption is \
                         back, and with it the umbrella pinch tier 1 does not refuse"
                    ),
                    RingOuterVerdict::Escalated(source) => {
                        panic!("loop {lk:?} escalated against itself: {source}")
                    }
                }
            }
        }
        assert!(seen > 0, "the fixture must carry loops to compare");
        // And check 9 says nothing about the fixture as it stands:
        // DISTINCT loops of one face do not meet, so the arms are not
        // simply reporting everything. Scoped to this check rather
        // than asserting full tier-3 cleanliness — the holed box has
        // its own epsilon-sensitive rows at 1e-12, which are not this
        // test's subject.
        let ours = check_9_words(&body, tol);
        assert!(
            ours.is_empty(),
            "check 9 must be silent on the fixture as it stands; got {ours:?}"
        );
    }

    /// **Check 9 states ring-INSIDE-outer, not merely
    /// ring-disjoint-from-outer.**
    ///
    /// The mutant is the shape a `kfmrh` glue mints when its two roles
    /// are inverted: one face keeps a ring that ENCLOSES its own outer
    /// loop. It is built here by re-labelling one face's two loops and
    /// flipping that face's `sense`, because that pair of edits is
    /// exactly what the inverted glue produces and nothing else —
    /// every point, every edge, every cycle and every winding is the
    /// honest body's.
    ///
    /// The flip is not decoration: the two coplanar faces an inverted
    /// glue chooses between face OPPOSITE ways, so the loop that
    /// becomes a ring is wound correctly for its new role either way.
    /// The row asserts that directly — check 6 stays silent on the
    /// mutant — because that silence is the reason this check has to
    /// exist, and this is the one site that states it: the variant's
    /// doc and check 9's banner cite the row rather than re-argue it.
    /// Check 7 is silent for its own reason, which check 6's own
    /// banner states: the volume is integrated from the same windings,
    /// and re-labelling which loop is the ring moves none of them.
    #[test]
    fn check_9_refuses_a_ring_that_lies_outside_its_outer_loop() {
        let tol = Tol::witness();
        let mut honest = ops_holed_box(tol).body;
        plane_every_face(&mut honest, tol);

        // The fixture's through-hole leaves TWO ring-bearing faces.
        // The mutant is built on `holed[0]` — whichever the arena
        // hands over first, the defect being a property of the role
        // inversion and not of which of the two carries it.
        let holed: Vec<FaceKey> = honest
            .faces
            .iter()
            .filter(|(_, f)| !f.rings.is_empty())
            .map(|(k, _)| k)
            .collect();
        assert_eq!(
            holed.len(),
            2,
            "the fixture's through-hole leaves a ring on the top face \
             (the rim) and one on the bottom (the plug)"
        );
        let face = holed[0];
        let (outer, ring) = {
            let f = honest.get_face(face).unwrap();
            (f.outer, f.rings[0])
        };

        let check_9 = |body: &Body<f64>| check_9_words(body, tol);
        let inverted_roles = |body: &Body<f64>| -> Vec<LoopKey> {
            let (errors, _) =
                tier3_local_checks(body, tol, Some(crate::props::QuadLane::certified()));
            errors
                .into_iter()
                .filter_map(|e| match e {
                    ValidationError::LoopRoleInverted { face: f, r#loop } if f == face => {
                        Some(r#loop)
                    }
                    _ => None,
                })
                .collect()
        };

        assert!(
            check_9(&honest).is_empty(),
            "the honest fixture's ring IS inside its outer loop; got {:?}",
            check_9(&honest)
        );
        assert!(
            inverted_roles(&honest).is_empty(),
            "check 6 is silent on the honest fixture"
        );

        let mut mutant = honest.clone();
        {
            let f = mutant.faces.get_mut(face).unwrap();
            f.outer = ring;
            f.rings[0] = outer;
            f.sense = !f.sense;
        }
        assert!(
            inverted_roles(&mutant).is_empty(),
            "check 6 must be BLIND to the inversion — both loops keep a \
             role-correct winding about the flipped outward normal; got {:?}",
            inverted_roles(&mutant)
        );
        assert_eq!(
            check_9(&mutant),
            vec![ValidationError::RingOutsideOuter {
                face,
                ring: outer,
                ring_vertex: mutant
                    .get_half_edge(match mutant.get_loop(outer).unwrap().boundary {
                        LoopBoundary::Cycle { first } => first,
                        LoopBoundary::Empty { .. } => panic!("the outer loop is a cycle"),
                    })
                    .unwrap()
                    .start,
            }],
            "the ring now ENCLOSES the face's outer loop and nothing else \
             in the battery says so"
        );
    }

    /// **The nesting arm refuses no honest body — and this row can see
    /// the arm switched off.** The direction that costs a user a valid
    /// model is a false refusal, so every closed fixture the battery
    /// already blesses is walked for one, planes grafted on so the
    /// arm's gate is open rather than vacuous.
    ///
    /// The honest half alone is green whether the arm runs or is dead,
    /// which is no evidence about the arm at all. So every ringed face
    /// the gate admits is ALSO inverted in place — the raw
    /// re-labelling
    /// `check_9_refuses_a_ring_that_lies_outside_its_outer_loop`
    /// justifies — and the refusal is asserted by name, on that face
    /// and that loop. A gate forced shut reds this row there.
    #[test]
    fn the_nesting_arm_is_silent_on_every_closed_fixture() {
        let tol = Tol::witness();
        let mut ringed = 0;
        // The operator-built family: `plane_every_face` fits a Newell
        // plane per face, which needs three vertices on a loop, and
        // the raw pillow/prism fixtures carry two-vertex loops. They
        // carry no rings either, so the arm would be vacuous on them.
        for mut body in [
            declined_cube::<f64>(tol).body,
            ops_holed_box(tol).body,
            ops_genus2(tol),
        ] {
            plane_every_face(&mut body, tol);
            let gated: Vec<(FaceKey, LoopKey, LoopKey)> = body
                .faces
                .iter()
                .filter(|(_, f)| !f.rings.is_empty() && plane_gate(&body, f.surface).is_some())
                .map(|(k, f)| (k, f.outer, f.rings[0]))
                .collect();
            ringed += gated.len();
            let ours = nesting_words(&body, tol);
            assert!(
                ours.is_empty(),
                "the nesting arm refused a fixture: {ours:?}"
            );
            for (face, outer, ring) in gated {
                let mut mutant = body.clone();
                {
                    let f = mutant.faces.get_mut(face).expect("the face");
                    f.outer = ring;
                    f.rings[0] = outer;
                    f.sense = !f.sense;
                }
                let got = nesting_words(&mutant, tol);
                assert!(
                    got.iter().any(|e| matches!(
                        e,
                        ValidationError::RingOutsideOuter {
                            face: f,
                            ring: r,
                            ..
                        } if *f == face && *r == outer
                    )),
                    "the inverted pick on {face:?} must be refused by name; got {got:?}"
                );
            }
        }
        assert!(
            ringed > 0,
            "at least one fixture must reach the arm's gate, or the row \
             asserts nothing"
        );
    }

    /// Check 9's NESTING words, on `body`.
    fn nesting_words(body: &Body<f64>, tol: Tol) -> Vec<ValidationError> {
        let (errors, _) = tier3_local_checks(body, tol, Some(crate::props::QuadLane::certified()));
        errors
            .into_iter()
            .filter(|e| {
                matches!(
                    e,
                    ValidationError::RingOutsideOuter { .. }
                        | ValidationError::RingNestingUndecided { .. }
                )
            })
            .collect()
    }

    /// Every one of check 9's words, on `body`.
    fn check_9_words(body: &Body<f64>, tol: Tol) -> Vec<ValidationError> {
        let (errors, _) = tier3_local_checks(body, tol, Some(crate::props::QuadLane::certified()));
        errors
            .into_iter()
            .filter(|e| crate::test_support::check_9_face(e).is_some())
            .collect()
    }

    /// The mesher's pinched square (`mesh` planar
    /// `crossed_corners_at_a_pinch_refuse_typed`) extruded `z ∈ [0, 1]`:
    /// a square less a notch from its bottom edge and a triangle whose
    /// corner meets the notch's tip at the origin, so each cap's loop
    /// passes the origin twice. The two passes there are put on one
    /// point key per cap, the ruled shape. `crossed` swaps the
    /// triangle's two far corners, so each pass leaves along the
    /// other's side and its corner holds the other's edges.
    fn pinched_prism(crossed: bool, tol: Tol) -> (Body<f64>, [FaceKey; 2], [VertexKey; 4]) {
        let (b, c) = if crossed {
            ((1.0, 2.0), (-1.0, 2.0))
        } else {
            ((-1.0, 2.0), (1.0, 2.0))
        };
        let profile = [
            (-3.0, -3.0),
            (-1.0, -3.0),
            (0.0, 0.0),
            b,
            c,
            (0.0, 0.0),
            (1.0, -3.0),
            (3.0, -3.0),
            (3.0, 3.0),
            (-3.0, 3.0),
        ];
        prism_through(&profile, [2, 5], tol)
    }

    /// `profile` extruded `z ∈ [0, 1]`, its corners `at` (two entries
    /// at one position) put on one point key per cap. Returns the body,
    /// its caps `[bottom, top]` and the four pinch vertices
    /// `[bottom, bottom, top, top]`.
    fn prism_through(
        profile: &[(f64, f64)],
        at: [usize; 2],
        tol: Tol,
    ) -> (Body<f64>, [FaceKey; 2], [VertexKey; 4]) {
        let p = crate::test_support_fixtures::prism::<f64>(profile, 1.0, tol);
        let mut body = p.body;
        for vs in [&p.bottom, &p.top] {
            let keep = body.get_vertex(vs[at[0]]).unwrap().point;
            let gone = body.get_vertex(vs[at[1]]).unwrap().point;
            body.vertices.get_mut(vs[at[1]]).unwrap().point = keep;
            body.points.remove(gone);
        }
        (
            body,
            [p.bottom_face, p.top_face],
            [p.bottom[at[0]], p.bottom[at[1]], p.top[at[0]], p.top[at[1]]],
        )
    }

    /// The faces and vertices check 9 names on `body`, every word a
    /// `PinchCornerCrossed`.
    fn crossed_corners(body: &Body<f64>, tol: Tol) -> Vec<(FaceKey, VertexKey)> {
        let mut got: Vec<(FaceKey, VertexKey)> = check_9_words(body, tol)
            .into_iter()
            .map(|e| match e {
                ValidationError::PinchCornerCrossed { face, vertex, .. } => (face, vertex),
                other => panic!("only crossed corners: {other:?}"),
            })
            .collect();
        got.sort();
        got
    }

    /// Each cap of a pinched prism refuses once, at one of its two
    /// passes of the pinch.
    fn each_cap_refuses_once(
        body: &Body<f64>,
        caps: [FaceKey; 2],
        pinch: [VertexKey; 4],
        tol: Tol,
    ) {
        assert_eq!(validate_closed(body), Ok(()), "the prism is tier 2");
        let got = crossed_corners(body, tol);
        assert_eq!(got.len(), 2, "one word per cap: {got:?}");
        for (cap, pair) in caps.iter().zip([&pinch[..2], &pinch[2..]]) {
            assert!(
                got.iter().any(|(f, v)| f == cap && pair.contains(v)),
                "{cap:?} refuses at one of its passes {pair:?}: {got:?}"
            );
        }
    }

    /// **A REFLEX corner crossing its face refuses.** One pass arrives
    /// up `−y` and leaves along `+x`, so its corner sweeps the 270° from
    /// `+x` round to `−y`. The other passes in a thin wedge, leaving at
    /// 225° and arriving back from 235°, inside the first corner's
    /// reflex part, where a side more than a half turn from `+x` lies;
    /// it holds neither of the first corner's sides. So only the reflex
    /// reading refuses. (The walk crosses itself once more, away from
    /// the pinch.) Red where a reflex wedge is read as a convex one
    /// (inside BOTH bounds).
    #[test]
    fn check_9_refuses_a_reflex_corner_crossing_its_face() {
        let tol = Tol::witness();
        let polar = |deg: f64| {
            let t = deg.to_radians();
            (2.0 * t.cos(), 2.0 * t.sin())
        };
        let profile = [
            (0.0, -2.0),
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 3.0),
            (-3.0, 3.0),
            (-3.0, -3.0),
            polar(235.0),
            (0.0, 0.0),
            polar(225.0),
            (0.5, -3.0),
        ];
        let (body, caps, pinch) = prism_through(&profile, [1, 7], tol);
        each_cap_refuses_once(&body, caps, pinch, tol);
    }

    /// **A STRAIGHT corner crossing its face refuses.** One pass runs
    /// straight through the origin along `x`, its corner the half plane
    /// above; the other passes in a thin wedge (80° to 100°) inside
    /// that half plane, which holds neither of the straight corner's
    /// sides. So only the straight reading refuses. (The walk crosses
    /// itself once more, above the origin, where no corner is.) Red
    /// where a straight wedge is not read.
    #[test]
    fn check_9_refuses_a_straight_corner_crossing_its_face() {
        let tol = Tol::witness();
        let profile = [
            (-2.0, 0.0),
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 3.0),
            (-0.35, 2.0),
            (0.0, 0.0),
            (0.35, 2.0),
            (-2.0, 3.0),
        ];
        let (body, caps, pinch) = prism_through(&profile, [1, 5], tol);
        each_cap_refuses_once(&body, caps, pinch, tol);
    }

    /// **A corner crossing its face at a pinch refuses typed**, and the
    /// uncrossed twin passes check 9 whole. Each cap of the crossed
    /// prism refuses once, at one of its passes of the origin, naming
    /// an edge of the other pass; the sides pass the origin once and
    /// are silent.
    /// Red where check 9 reads no corner.
    #[test]
    fn check_9_refuses_a_corner_crossing_its_face_at_a_pinch() {
        let tol = Tol::witness();
        let (honest, _, _) = pinched_prism(false, tol);
        assert_eq!(
            validate_closed(&honest),
            Ok(()),
            "the honest prism is tier 2"
        );
        assert_eq!(check_9_words(&honest, tol), Vec::new());
        let (crossed, caps, pinch) = pinched_prism(true, tol);
        assert_eq!(
            validate_closed(&crossed),
            Ok(()),
            "the crossed prism is tier 2"
        );
        let mut got: Vec<(FaceKey, VertexKey)> = check_9_words(&crossed, tol)
            .into_iter()
            .map(|e| match e {
                ValidationError::PinchCornerCrossed { face, vertex, edge } => {
                    let at = |he: HalfEdgeKey| crossed.get_half_edge(he).unwrap();
                    let e = crossed.get_edge(edge).unwrap();
                    assert!(
                        [e.he_plus, e.he_minus]
                            .iter()
                            .any(|&h| at(h).start != vertex
                                && crossed.get_vertex(at(h).start).unwrap().point
                                    == crossed.get_vertex(vertex).unwrap().point),
                        "{edge:?} is the other pass's edge at the pinch"
                    );
                    (face, vertex)
                }
                other => panic!("only crossed corners: {other:?}"),
            })
            .collect();
        got.sort();
        assert_eq!(got.len(), 2, "one word per cap: {got:?}");
        for (cap, pair) in caps.iter().zip([&pinch[..2], &pinch[2..]]) {
            assert!(
                got.iter().any(|(f, v)| f == cap && pair.contains(v)),
                "{cap:?} refuses at one of its passes {pair:?}: {got:?}"
            );
        }
    }

    /// **Check 9 reads a pinch on a cone face about the cone's normal,
    /// and leaves its apex to the residue.** The crossed prism's bottom
    /// cap is carried by a needle cone along `x` whose outward normal at
    /// the pinch is within 0.05 rad of the cap's own: the crossing is
    /// read and refused as on the plane. The same cone with its apex at
    /// the pinch has no normal there, and the corner is silent (the
    /// residue `pinch_corner_errors` names).
    #[test]
    fn check_9_reads_a_cone_pinch_off_the_apex_and_not_at_it() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the run's band");
        let alpha = 0.05_f64;
        let rho = 1.0;
        let off_apex = Point3::new(-rho / alpha.tan(), 0.0, rho);
        for (label, apex, refuses) in [
            ("off the apex", off_apex, true),
            ("at the apex", Point3::origin(), false),
        ] {
            let (mut body, [bottom, _], _) = pinched_prism(true, tol);
            body.lifting_rechart_refusals_for_tests(|body| {
                body.set_face_surface(
                    bottom,
                    crate::construction::FaceSurface::New {
                        surface: crate::Surface::Cone {
                            frame: geom::Frame::new(
                                apex,
                                geom_core::Vec3::new(1.0, 0.0, 0.0),
                                geom_core::Vec3::new(0.0, 0.0, -1.0),
                            ),
                            half_angle: geom::HalfAngle::fixture(alpha),
                        },
                        sense: geom_brep::FaceSense::ALONG,
                    },
                )
            })
            .unwrap();
            let mut errors = Vec::new();
            pinch_corner_errors(
                &body,
                bottom,
                &crate::Tier3Facts::default(),
                band,
                &mut errors,
            );
            let crossed = errors.iter().any(|e| {
                matches!(e, ValidationError::PinchCornerCrossed { face, .. } if *face == bottom)
            });
            assert_eq!(crossed, refuses, "{label}: {errors:?}");
            assert!(
                errors
                    .iter()
                    .all(|e| matches!(e, ValidationError::PinchCornerCrossed { .. })),
                "{label}: only a crossing is read: {errors:?}"
            );
        }
    }

    /// **Two rings of one face touching at a vertex refuse typed**,
    /// naming both rings and the shape; the same two rings apart pass.
    /// Red where check 9 compares a ring with its outer loop only.
    #[test]
    fn check_9_refuses_two_rings_touching_at_a_vertex() {
        let tol = Tol::witness();
        let outer = [
            Point3::new(-5.0, -5.0, 0.0),
            Point3::new(5.0, -5.0, 0.0),
            Point3::new(5.0, 5.0, 0.0),
            Point3::new(-5.0, 5.0, 0.0),
        ];
        let left = [
            Point3::new(-3.0, -1.0, 0.0),
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(-3.0, 1.0, 0.0),
        ];
        let rings = |gap: f64| {
            let (mut body, face) = lamina_with_ring(&outer, &left, tol);
            let at = match body
                .get_loop(body.get_face(face).unwrap().outer)
                .unwrap()
                .boundary
            {
                LoopBoundary::Cycle { first } => first,
                LoopBoundary::Empty { .. } => panic!("the lamina's outer loop is a cycle"),
            };
            let right = [
                Point3::new(gap, 0.0, 0.0),
                Point3::new(3.0, -1.0, 0.0),
                Point3::new(3.0, 1.0, 0.0),
            ];
            plant_ring_face(&mut body, at, &right, tol);
            plane_every_face(&mut body, tol);
            let rings = body.get_face(face).unwrap().rings.clone();
            assert_eq!(rings.len(), 2, "the host face holds both rings");
            (body, face, rings)
        };
        let (apart, _, _) = rings(0.5);
        assert_eq!(check_9_words(&apart, tol), Vec::new());
        let (touching, face, r) = rings(0.0);
        match &check_9_words(&touching, tol)[..] {
            [
                ValidationError::RingMeetsRing {
                    face: f,
                    ring,
                    other,
                    contact: RingPairContact::Vertex { .. },
                },
            ] => assert_eq!((*f, *ring, *other), (face, r[1], r[0])),
            got => panic!("one RingMeetsRing at a vertex: {got:?}"),
        }
    }

    /// What a row plants as a ring of [`lamina_with_rings`]' face.
    #[derive(Clone, Copy)]
    enum Planted<'a> {
        /// A polygon covered by its membrane ([`plant_ring_face`]).
        Polygon(&'a [Point3<f64>]),
        /// One whole-turn circle on one vertex, about the centre, of
        /// the radius ([`plant_disc_face`]).
        Disc(Point3<f64>, f64),
        /// A lone vertex: a strut's tip, the strut killed by `kemr`.
        Lone(Point3<f64>),
    }

    /// The lamina over the square ±5 whose one face holds `rings`,
    /// planted in order, with that face and its rings in that order.
    fn lamina_with_rings(rings: &[Planted<'_>], tol: Tol) -> (Body<f64>, FaceKey, Vec<LoopKey>) {
        let outer = [
            Point3::new(-5.0, -5.0, 0.0),
            Point3::new(5.0, -5.0, 0.0),
            Point3::new(5.0, 5.0, 0.0),
            Point3::new(-5.0, 5.0, 0.0),
        ];
        let (mut body, at) = lamina(&outer, tol);
        let face = body
            .get_loop(body.get_half_edge(at).unwrap().parent_loop)
            .unwrap()
            .face;
        // A disc's face copies its host's surface, and a loop of one
        // corner has no polygon to plane: with a disc the lamina is
        // planed first, and the membranes keep its surface key.
        let disc = rings.iter().any(|r| matches!(r, Planted::Disc(..)));
        if disc {
            plane_every_face(&mut body, tol);
        }
        for ring in rings {
            match *ring {
                Planted::Polygon(rim) => {
                    plant_ring_face(&mut body, at, rim, tol);
                }
                Planted::Disc(centre, radius) => {
                    crate::test_support_fixtures::plant_disc_face(
                        &mut body, at, centre, radius, tol,
                    );
                }
                Planted::Lone(p) => {
                    let strut = body
                        .mev_line(MevSite::Fan { he1: at, he2: at }, p, tol)
                        .unwrap();
                    body.kemr(strut.he_plus, strut.he_minus).unwrap();
                }
            }
        }
        if !disc {
            plane_every_face(&mut body, tol);
        }
        let held = body.get_face(face).unwrap().rings.clone();
        assert_eq!(held.len(), rings.len(), "the host face holds every ring");
        (body, face, held)
    }

    /// The large triangle the two-ring rows plant, and a small one
    /// about `(x, y)`.
    const LARGE: [Point3<f64>; 3] = [
        Point3::new(-3.0, -2.0, 0.0),
        Point3::new(3.0, -2.0, 0.0),
        Point3::new(0.0, 3.0, 0.0),
    ];
    fn small(x: f64, y: f64) -> [Point3<f64>; 3] {
        [
            Point3::new(x - 0.5, y - 0.5, 0.0),
            Point3::new(x + 0.5, y - 0.5, 0.0),
            Point3::new(x, y + 0.5, 0.0),
        ]
    }

    /// A planted lamina, its host face and rings, and check 9's words.
    type Read = (Body<f64>, FaceKey, Vec<LoopKey>, Vec<ValidationError>);

    /// Asserts that `rings`, planted in that order and in the reverse,
    /// hand the face's one pair to the arms (`ring_pairs`), and returns
    /// check 9's words on each, with the rings in planting order.
    fn both_orders(rings: [Planted<'_>; 2], tol: Tol) -> [Read; 2] {
        let band = Band::linear(tol).unwrap();
        [rings, [rings[1], rings[0]]].map(|order| {
            let (body, face, held) = lamina_with_rings(&order, tol);
            assert_eq!(
                ring_pairs(&body, &held, band),
                vec![(1, 0)],
                "the rings' boxes meet, so the arms read the pair"
            );
            let words = check_9_words(&body, tol);
            (body, face, held, words)
        })
    }

    /// **A ring of a face inside another ring of it refuses typed**,
    /// naming the inner ring, the outer one and a vertex of the inner,
    /// whichever of the two the face lists first; the same small ring
    /// beside the large one, inside its box, passes. The two rings
    /// never meet, so the contact arms clear the pair, and the small
    /// ring lies inside the face's outer loop, so the nesting arm
    /// against it passes too: red where check 9 reads each ring against
    /// its outer loop alone.
    #[test]
    fn check_9_refuses_a_ring_inside_another_ring() {
        let tol = Tol::witness();
        let (beside, nested) = (small(2.4, 2.0), small(0.0, 0.0));
        for (_, _, _, words) in
            both_orders([Planted::Polygon(&LARGE), Planted::Polygon(&beside)], tol)
        {
            assert_eq!(words, Vec::new(), "the rings apart");
        }
        let [second, first] =
            both_orders([Planted::Polygon(&LARGE), Planted::Polygon(&nested)], tol);
        for (label, (body, face, held, words), inner_at) in [
            ("inner planted second", second, 1),
            ("inner planted first", first, 0),
        ] {
            let (inner, enclosing) = (held[inner_at], held[1 - inner_at]);
            match &words[..] {
                [
                    ValidationError::RingInsideRing {
                        face: f,
                        ring,
                        other,
                        ring_vertex,
                    },
                ] => {
                    assert_eq!((*f, *ring, *other), (face, inner, enclosing), "{label}");
                    assert!(
                        body.loop_vertices(inner).unwrap().contains(ring_vertex),
                        "{label}: the witness is a vertex of the inner ring"
                    );
                }
                got => panic!("{label}: one RingInsideRing: {got:?}"),
            }
        }
    }

    /// **A ring that is one whole-turn circle is read from its vertex
    /// alone.** The walk refuses such a loop, so a disc nested in a
    /// triangle refuses `RingInsideRing` at the disc's vertex in either
    /// planting order, its own reading definite over the triangle's
    /// refused one; the same disc beside the triangle, inside its box,
    /// is a valid pair the arm cannot place, one
    /// `RingPairNestingUndecided` in either order (check 9's banner).
    #[test]
    fn check_9_reads_a_whole_turn_disc_ring_against_another_ring() {
        let tol = Tol::witness();
        let nested = Planted::Disc(Point3::new(0.0, 0.0, 0.0), 0.8);
        for (label, (body, face, held, words), disc_at) in
            ["disc planted second", "disc planted first"]
                .into_iter()
                .zip(both_orders([Planted::Polygon(&LARGE), nested], tol))
                .zip([1, 0])
                .map(|((l, r), d)| (l, r, d))
        {
            let (disc, triangle) = (held[disc_at], held[1 - disc_at]);
            match &words[..] {
                [
                    ValidationError::RingInsideRing {
                        face: f,
                        ring,
                        other,
                        ring_vertex,
                    },
                ] => {
                    assert_eq!((*f, *ring, *other), (face, disc, triangle), "{label}");
                    assert_eq!(
                        body.loop_vertices(disc).unwrap(),
                        vec![*ring_vertex],
                        "{label}: the witness is the disc's one vertex"
                    );
                }
                got => panic!("{label}: one RingInsideRing: {got:?}"),
            }
        }
        let beside = Planted::Disc(Point3::new(2.6, 2.0, 0.0), 0.8);
        for ((_, face, held, words), disc_at) in
            both_orders([Planted::Polygon(&LARGE), beside], tol)
                .into_iter()
                .zip([1, 0])
        {
            assert!(
                matches!(
                    &words[..],
                    [ValidationError::RingPairNestingUndecided {
                        face: f,
                        ring,
                        other,
                        source: ContainError::LoopUnreadable(unread),
                    }] if (*f, *ring, *other, *unread)
                        == (face, held[1 - disc_at], held[disc_at], held[disc_at])
                ),
                "one RingPairNestingUndecided, the triangle read against the disc: {words:?}"
            );
        }
    }

    /// **A lone-vertex ring is read against the face's other rings as
    /// its one vertex**, whichever the face lists first: inside a ring
    /// it is `RingInsideRing`, on a ring's edge or on another lone
    /// vertex's point `RingMeetsRing`, each naming it as `ring`; beside
    /// a ring, inside its box, it passes. Red where `ring_pairs` drops
    /// a ring with no edge.
    #[test]
    fn check_9_reads_a_lone_vertex_ring_against_the_other_rings() {
        let tol = Tol::witness();
        let lone = |x, y| Planted::Lone(Point3::new(x, y, 0.0));
        let band = Band::linear(tol).unwrap();
        // The lone vertex's index in planting order, per case.
        for (label, pair, want, lone_at) in [
            (
                "inside",
                [Planted::Polygon(&LARGE), lone(0.0, 0.0)],
                "RingInsideRing",
                1,
            ),
            (
                "on an edge",
                [Planted::Polygon(&LARGE), lone(0.0, -2.0)],
                "RingMeetsRing",
                1,
            ),
            ("beside", [Planted::Polygon(&LARGE), lone(2.4, 2.0)], "", 1),
            (
                "on a lone vertex",
                [lone(4.0, 4.0), lone(4.0, 4.0)],
                "RingMeetsRing",
                1,
            ),
        ] {
            for (order, rings, lone_at) in [
                ("lone second", pair, lone_at),
                ("lone first", [pair[1], pair[0]], 1 - lone_at),
            ] {
                let (body, face, held) = lamina_with_rings(&rings, tol);
                assert_eq!(
                    ring_pairs(&body, &held, band),
                    vec![(1, 0)],
                    "{label}, {order}: one pair"
                );
                let words = check_9_words(&body, tol);
                let named = |ring: LoopKey, other: LoopKey, f: FaceKey| {
                    assert_eq!(f, face, "{label}, {order}: the face");
                    // Two lone vertices: either is the ring.
                    if !matches!(rings[1 - lone_at], Planted::Lone(_)) {
                        assert_eq!(
                            (ring, other),
                            (held[lone_at], held[1 - lone_at]),
                            "{label}, {order}: the lone vertex is the ring"
                        );
                    }
                };
                match (want, &words[..]) {
                    ("", []) => {}
                    (
                        "RingInsideRing",
                        [
                            ValidationError::RingInsideRing {
                                face: f,
                                ring,
                                other,
                                ..
                            },
                        ],
                    )
                    | (
                        "RingMeetsRing",
                        [
                            ValidationError::RingMeetsRing {
                                face: f,
                                ring,
                                other,
                                ..
                            },
                        ],
                    ) => named(*ring, *other, *f),
                    (_, got) => panic!("{label}, {order}: want {want:?}, got {got:?}"),
                }
            }
        }
    }

    /// **A ring sharing a vertex with its outer loop, through a joint
    /// straight within the band, refuses at that vertex.** The ring's
    /// first edge leaves the outer loop's corner `(−5, −5)` and runs
    /// within the band of its bottom edge, so the two edges' far ends
    /// stand in band of each other's line, the pair profile's simplicity
    /// pass reads through a joint (`profile::seg::line_line`). Check 9
    /// never reads that
    /// pair as two edges: two loops sharing a point is arm 1's contact,
    /// read before any edge pair, so `lines_meet` has no adjacent pair to
    /// read.
    #[test]
    fn check_9_refuses_a_ring_sharing_a_vertex_through_a_straight_joint_at_that_vertex() {
        let tol = Tol::witness();
        let t = tol.get();
        let h = t.eps * (1.0 + t.k) / 2.0;
        let outer = [
            Point3::new(-5.0, -5.0, 0.0),
            Point3::new(5.0, -5.0, 0.0),
            Point3::new(5.0, 5.0, 0.0),
            Point3::new(-5.0, 5.0, 0.0),
        ];
        let ring = [
            Point3::new(-5.0, -5.0, 0.0),
            Point3::new(-1.0, -5.0 + h, 0.0),
            Point3::new(-1.0, -4.0, 0.0),
        ];
        let (mut body, face) = lamina_with_ring(&outer, &ring, tol);
        plane_every_face(&mut body, tol);
        match &check_9_words(&body, tol)[..] {
            [
                ValidationError::RingMeetsOuter {
                    face: f,
                    contact: RingContact::Vertex { .. },
                    ..
                },
            ] => assert_eq!(*f, face),
            got => panic!("one RingMeetsOuter at a vertex: {got:?}"),
        }
    }

    /// **A lone-vertex ring standing on its face's outer loop meets
    /// it**: the unit cube's top cap with a strut planted from its first
    /// corner and killed by `kemr`, so its tip is the ring's one vertex,
    /// set once on the interior of the top's far `y = 1` edge and once
    /// on the top's corner diagonally opposite the strut's root. Each is
    /// a `RingMeetsOuter` naming the lone vertex, in the contact shape
    /// it stands in.
    #[test]
    fn check_9_refuses_a_lone_vertex_ring_on_its_outer_loop() {
        let tol = Tol::witness();
        let t = crate::test_support_fixtures::geometric_cube::<f64>(tol);
        let root = t.body.get_half_edge(t.mefs[1].he_plus).unwrap().start;
        let r = vertex_point(&t.body, root).unwrap();
        assert_eq!(r.z, 1.0, "the strut is rooted on the top cap");
        let far = (1.0 - r.x, 1.0 - r.y);
        for (name, at, on_edge) in [
            ("on an edge", Point3::new(0.5, far.1, 1.0), true),
            ("on a corner", Point3::new(far.0, far.1, 1.0), false),
        ] {
            let mut body = t.body.clone();
            let strut = body
                .mev_line(
                    MevSite::Fan {
                        he1: t.mefs[1].he_plus,
                        he2: t.mefs[1].he_plus,
                    },
                    at,
                    tol,
                )
                .unwrap();
            let face = body
                .get_loop(body.get_half_edge(strut.he_plus).unwrap().parent_loop)
                .unwrap()
                .face;
            let kill = body.kemr(strut.he_plus, strut.he_minus).unwrap();
            let LoopBoundary::Empty { vertex: lone } = body.get_loop(kill.ring).unwrap().boundary
            else {
                panic!("{name}: the strut's kemr leaves a lone-vertex ring")
            };
            plane_every_face(&mut body, tol);
            match &check_9_words(&body, tol)[..] {
                [
                    ValidationError::RingMeetsOuter {
                        face: f,
                        ring,
                        contact,
                    },
                ] => {
                    assert_eq!((*f, *ring), (face, kill.ring), "{name}: the face and ring");
                    if on_edge {
                        assert!(
                            matches!(contact, RingContact::VertexOnEdge { ring_vertex, .. } if *ring_vertex == lone),
                            "{name}: the lone vertex on an edge's interior: {contact:?}"
                        );
                    } else {
                        assert!(
                            matches!(contact, RingContact::Vertex { ring_vertex, .. } if *ring_vertex == lone),
                            "{name}: the lone vertex on a corner: {contact:?}"
                        );
                    }
                }
                got => panic!("{name}: one RingMeetsOuter: {got:?}"),
            }
        }
    }

    /// Two squares meeting at a corner, walked as a figure eight, on
    /// the unit cylinder's wall, `u` the azimuth and `v` the height: a
    /// lamina whose wall face's one loop passes `(u, v) = (1, 0)` twice,
    /// at two vertices on one point key. Each pass runs straight
    /// through the point (in along one square's side, out along the
    /// other's), so each corner is a half plane holding the other's
    /// sides. Rims are circle arcs cut by the plane at their
    /// height, meridians chord lines. `sense` is the wall face's.
    fn cylinder_bowtie(
        sense: geom_brep::FaceSense,
        tol: Tol,
    ) -> (Body<f64>, FaceKey, [VertexKey; 2]) {
        use crate::test_support_fixtures::CylFrame;
        use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};
        let frame = CylFrame::canonical(1.0);
        // Started at a corner whose closing edge is a meridian: `mef`
        // takes the closing edge's description from the two faces it
        // joins, and only a chord line needs none.
        let walk = [
            (1.4, 0.4),
            (1.0, 0.4),
            (1.0, 0.0),
            (1.0, -0.2),
            (0.8, -0.2),
            (0.8, 0.0),
            (1.0, 0.0),
            (1.4, 0.0),
        ];
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(frame.at(walk[0].0, walk[0].1), geom_brep::FaceSense::ALONG)
            .unwrap();
        let cyl = body.add_surface(frame.surface(geom_core::Tol::witness()));
        let spec = |body: &mut Body<f64>, (u0, v0): (f64, f64), (u1, v1): (f64, f64)| {
            if v0 != v1 {
                return EdgeCurveSpec::line_between(frame.at(u0, v0), frame.at(u1, v1));
            }
            let centre = frame.origin + frame.axis * v0;
            let plane = body.add_surface(geom::Surface::Plane {
                frame: geom::Frame::new(centre, frame.axis, frame.u_ref),
            });
            let (axis, seam, t0, t1) = if u1 > u0 {
                (frame.axis, frame.u_ref, u0, u1)
            } else {
                (-frame.axis, frame.radial(u0), 0.0, u0 - u1)
            };
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(cyl, plane),
                    selector: geom_brep::CurveSelector::Witness(frame.at((u0 + u1) * 0.5, v0)),
                },
                carrier: geom::Curve3::circle(
                    centre,
                    axis,
                    geom_core::Size::fixture(frame.radius),
                    seam,
                ),
                param_start: t0,
                param_end: t1,
            }
        };
        let first_spec = spec(&mut body, walk[0], walk[1]);
        let first = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                frame.at(walk[1].0, walk[1].1),
                first_spec,
                tol,
            )
            .unwrap();
        let mut vs = vec![seed.vertex, first.vertex];
        let mut prev = first;
        for k in 2..walk.len() {
            let e = spec(&mut body, walk[k - 1], walk[k]);
            prev = body
                .mev(
                    MevSite::Fan {
                        he1: prev.he_minus,
                        he2: prev.he_minus,
                    },
                    frame.at(walk[k].0, walk[k].1),
                    e,
                    tol,
                )
                .unwrap();
            vs.push(prev.vertex);
        }
        let last = walk.len() - 1;
        let he = body
            .find_half_edge(seed.face, vs[last], vs[last - 1])
            .unwrap();
        let close = spec(&mut body, walk[last], walk[0]);
        let face = body
            .mef(
                MefSite::Chords {
                    he1: he,
                    he2: first.he_plus,
                },
                close,
                crate::construction::FaceSurface::Shared { key: cyl, sense },
                tol,
            )
            .unwrap()
            .face;
        let keep = body.get_vertex(vs[2]).unwrap().point;
        let gone = body.get_vertex(vs[6]).unwrap().point;
        body.vertices.get_mut(vs[6]).unwrap().point = keep;
        body.points.remove(gone);
        (body, face, [vs[2], vs[6]])
    }

    /// **A crossed corner on a CURVED face refuses**, and an inside-out
    /// one is check 6's alone. A figure eight drawn on a cylinder wall
    /// ([`cylinder_bowtie`]): the corner arm reads the two passes in the tangent
    /// plane at the point, about the wall's outward normal there. With
    /// the wall's sense reversed, check 6 refuses the face
    /// (`CurvedSenseInverted`) and the corner arm does not read it, as
    /// its corners would be the complements of its true ones. Red where
    /// the arm reads only planes, or where it reads a face check 6 has
    /// refused.
    #[test]
    fn check_9_refuses_a_crossed_corner_on_a_cylinder_wall() {
        let tol = Tol::witness();
        let inverted = |body: &Body<f64>, wall: FaceKey| {
            let (all, _) = tier3_local_checks(body, tol, Some(crate::props::QuadLane::certified()));
            all.iter().any(
                |e| matches!(e, ValidationError::CurvedSenseInverted { face } if *face == wall),
            )
        };
        let (body, wall, pinch) = cylinder_bowtie(geom_brep::FaceSense::AGAINST, tol);
        assert_eq!(validate_closed(&body), Ok(()), "the lamina is tier 2");
        assert!(!inverted(&body, wall), "the wall's sense is its loop's");
        match &crossed_corners(&body, tol)[..] {
            [(face, vertex)] => {
                assert_eq!(*face, wall);
                assert!(pinch.contains(vertex), "{vertex:?} is a pass of the pinch");
            }
            got => panic!("one crossed corner on the wall: {got:?}"),
        }
        let (body, wall, _) = cylinder_bowtie(geom_brep::FaceSense::ALONG, tol);
        assert!(inverted(&body, wall), "check 6 refuses the reversed wall");
        assert_eq!(crossed_corners(&body, tol), Vec::new());
    }

    /// Check 9's ring-pair loop on one face with `k` rings, timed.
    /// Measurement only (prints); not an assertion.
    #[test]
    #[ignore = "measurement: cargo test --release -- --ignored --nocapture ring_pair_cost"]
    fn ring_pair_cost() {
        let tol = Tol::witness();
        for side in [5usize, 10, 20, 40] {
            let span = side as f64 * 3.0 + 3.0;
            let outer = [
                Point3::new(-1.0, -1.0, 0.0),
                Point3::new(span, -1.0, 0.0),
                Point3::new(span, span, 0.0),
                Point3::new(-1.0, span, 0.0),
            ];
            let tri = |i: usize, j: usize| {
                let (x, y) = (i as f64 * 3.0 + 1.0, j as f64 * 3.0 + 1.0);
                [
                    Point3::new(x, y, 0.0),
                    Point3::new(x + 1.0, y, 0.0),
                    Point3::new(x, y + 1.0, 0.0),
                ]
            };
            let (mut body, face) = lamina_with_ring(&outer, &tri(0, 0), tol);
            let at = match body
                .get_loop(body.get_face(face).unwrap().outer)
                .unwrap()
                .boundary
            {
                LoopBoundary::Cycle { first } => first,
                LoopBoundary::Empty { .. } => unreachable!(),
            };
            for i in 0..side {
                for j in 0..side {
                    if i + j > 0 {
                        plant_ring_face(&mut body, at, &tri(i, j), tol);
                    }
                }
            }
            plane_every_face(&mut body, tol);
            let k = body.get_face(face).unwrap().rings.len();
            let t = std::time::Instant::now();
            let words = check_9_words(&body, tol);
            eprintln!(
                "REVIEWPROBE rings={k} check9+tier3 {:?} words={}",
                t.elapsed(),
                words.len()
            );
        }
    }

    /// The unit direction at `deg` degrees in the `xy` plane.
    fn dir(deg: f64) -> geom_core::Vec3<f64> {
        let t = deg.to_radians();
        geom_core::Vec3::new(t.cos(), t.sin(), 0.0)
    }

    /// A straight side along `v`, levered at `|v|`.
    fn lv(v: geom_core::Vec3<f64>) -> WedgeSide<f64> {
        WedgeSide::along(
            UnitVec3::squared(v),
            geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(v.norm())),
        )
    }

    /// `wedge_holds` over convex, reflex, straight and cusp wedges,
    /// at bounds and off them, and mirrored through `-n`.
    #[test]
    fn wedge_holds_reads_every_class() {
        let band = Band::linear(Tol::witness()).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        #[rustfmt::skip]
        let rows = [
            (0., 90., 45., true), (0., 90., 135., false), (0., 90., 270., false),
            (0., 90., 0., false), (0., 90., 90., false), (0., 90., 180., false),
            (0., 90., -45., false),
            (0., 270., 90., true), (0., 270., 180., true), (0., 270., 300., false),
            (0., 270., 0., false), (0., 270., 270., false), (0., 270., 269., true),
            (0., 270., 1., true),
            (0., 180., 90., true), (0., 180., 270., false), (0., 180., 0., false),
            (0., 180., 180., false),
            (10., 350., 0., false), (10., 350., 180., true),
            // a cusp is not read: silent either way
            (0., 0., 90., false), (0., 0., 270., false),
        ];
        for (a, b, d, want) in rows {
            let got = wedge_holds(
                n,
                lv(dir(a) * 2.0),
                lv(dir(b) * 3.0),
                lv(dir(d) * 0.5),
                band,
            )
            .unwrap();
            assert_eq!(got, want, "a={a} b={b} d={d}");
            let got = wedge_holds(
                -n,
                lv(dir(b) * 2.0),
                lv(dir(a) * 3.0),
                lv(dir(d) * 0.5),
                band,
            )
            .unwrap();
            assert_eq!(got, want, "mirrored a={a} b={b} d={d}");
        }
    }

    /// **A tied corner, read by the corner arm**: the whole turn but a
    /// horn about `+x` holds a side leaving along `−x`, and the horn
    /// itself does not, each with both sides apart from the side read
    /// ([`RayPair::TwoRays`]) and the corner's own order handed in. Read
    /// at first order, the opposed side's sines are zero and neither
    /// wedge would hold it, so the whole turn's crossing would be
    /// missed. Red if the shortcut for a side apart from a tied corner
    /// is dropped.
    #[test]
    fn a_tied_corner_holds_a_side_apart_from_its_ray_as_its_order_says() {
        let band = Band::linear(Tol::witness()).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let (a, b, d) = (
            geom_core::Vec3::new(1.0, 0.0, 0.0),
            geom_core::Vec3::new(2.0, 0.0, 0.0),
            geom_core::Vec3::new(-1.0, 0.0, 0.0),
        );
        let read = |turn| {
            wedge_holds_tied(
                &PINCH_CORNER,
                n,
                lv(a),
                lv(b),
                lv(d),
                TiedPairs {
                    turn: RayPair::Ordered(turn),
                    after: RayPair::TwoRays,
                    before: RayPair::TwoRays,
                },
                band,
            )
        };
        assert_eq!(read(Sign::Negative), Ok(true), "the whole turn but a horn");
        assert_eq!(read(Sign::Positive), Ok(false), "the horn");
    }

    /// **The corner arm reads the cusp prism's kiss from the tie tier 3
    /// kept**: about the cap's outward normal, the cap's two arcs leaving
    /// the kiss vertex are ordered as the kept tie turns, the edge back
    /// in counterclockwise of the edge out (the cap is the horn between
    /// them), read either way round; each arc is apart from the kiss
    /// edge; and a pair tier 3 refused is handed as refused, not read
    /// again. Red if the arm's pair reading is not handed to the corner,
    /// or a refused tie is read a second time.
    #[test]
    fn the_corner_arm_orders_the_kiss_arcs_from_the_kept_tie() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let p = crate::tier3_tests::cusp_prism(tol);
        let geometric = crate::geometric(&p.body, tol).unwrap();
        let v = p.t[0];
        let nrm = corner_normal(&p.body, p.face_top, v, band)
            .unwrap()
            .unwrap();
        let leaving = |e: EdgeKey| {
            let r = p.body.get_edge(e).unwrap();
            [r.he_plus, r.he_minus]
                .into_iter()
                .find(|&he| p.body.get_half_edge(he).unwrap().start == v)
                .unwrap()
        };
        let (outer, inner, kiss) = (leaving(p.et[0]), leaving(p.et[2]), leaving(p.ev[0]));
        let reads = TieReads {
            body: &p.body,
            facts: geometric.facts(),
            refused: &[],
        };
        let along = reads.ray_pair(nrm, inner, outer, band).unwrap();
        let back = reads.ray_pair(nrm, outer, inner, band).unwrap();
        assert_eq!(
            along,
            RayPair::Ordered(Sign::Negative),
            "the cap's turn, out from in"
        );
        assert_eq!(back, RayPair::Ordered(Sign::Positive), "and in from out");
        assert_eq!(reads.ray_pair(nrm, outer, kiss, band), Ok(RayPair::TwoRays));
        let refused = [(v, [p.et[2], p.et[0]])];
        let reads = TieReads {
            refused: &refused,
            ..reads
        };
        assert_eq!(
            reads.ray_pair(nrm, outer, inner, band),
            Ok(RayPair::Refused)
        );
    }

    /// Escalation fires in band and not otherwise: a side whose lever
    /// off a bound lands between `zero` and `escalate` escalates; one
    /// decided outside the wedge by its other bound does not; a turn
    /// in band escalates whatever the side.
    #[test]
    fn wedge_holds_escalates_in_band_only() {
        let band = Band::new(1e-6, 1e-3).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let at = |lever: f64| {
            lv(geom_core::Vec3::new(
                (1.0 - lever * lever).sqrt(),
                lever,
                0.0,
            ))
        };
        let (a, b) = (lv(dir(0.0)), lv(dir(90.0)));
        // after_a in band, before_b positive: undecidable.
        assert!(wedge_holds(n, a, b, at(1e-4), band).is_err());
        // decided inside / on the bound.
        assert_eq!(wedge_holds(n, a, b, at(1e-2), band), Ok(true));
        assert_eq!(wedge_holds(n, a, b, at(1e-8), band), Ok(false));
        // after_a in band but before_b certifies outside: decided.
        let back = lv(geom_core::Vec3::new(-1.0, 1e-4, 0.0));
        assert_eq!(wedge_holds(n, a, b, back, band), Ok(false));
        // the turn itself in band: escalates even for a side at 270.
        assert!(wedge_holds(n, a, at(1e-4), lv(dir(270.0)), band).is_err());
        // a certified straight wedge reads the leaving bound alone.
        assert_eq!(
            wedge_holds(n, a, lv(dir(180.0)), lv(dir(90.0)), band),
            Ok(true)
        );
        assert_eq!(
            wedge_holds(n, a, lv(dir(180.0)), lv(dir(270.0)), band),
            Ok(false)
        );
    }

    /// **A side is levered at its own reach.** A direction leaving
    /// `t = 5e-9` off a bound that reaches 0.1 stands `5e-8` off that
    /// bound's line at its own reach, 10: inside the corner, as the merge
    /// base read it (the cut's corner reading, levered at the lesser of
    /// the two reaches, would read it along the bound).
    #[test]
    fn a_side_is_levered_at_its_own_reach() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let t = 5e-9_f64;
        let (a, b) = (lv(dir(0.0) * 0.1), lv(dir(90.0)));
        let d = lv(geom_core::Vec3::new(t.cos(), t.sin(), 0.0) * 10.0);
        assert_eq!(wedge_holds(n, a, b, d, band), Ok(true));
    }

    /// A side along `v`, its reach `|v|`, its ray out of `mint` and read
    /// at the origin.
    fn placed_side(v: geom_core::Vec3<f64>, mint: Point3<f64>) -> WedgeSide<f64> {
        WedgeSide::placed(
            UnitVec3::squared(v),
            geom_brep::EdgeReach::fixture_at(
                geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(v.norm())),
                mint,
            )
            .placed_at(Point3::origin()),
        )
    }

    /// **A side placed from another point carries the gap between its ray
    /// and the other side's into the sign**, the sum where the two leave
    /// either side of the point, none where they leave one point. A corner
    /// of `+x` and `+y` reaching 1 at the origin; a side `1.25e-8` above
    /// `+x` at reach 1, past a band escalating at `1e-8`:
    ///
    /// - out of the origin itself: inside;
    /// - its ray out of `(0, 5e-9)`: the gap `5e-9` leaves it in band;
    /// - both it and `+x` placed, out of `(0, ±2e-9)`: the gap between the
    ///   two rays, `4e-9`, leaves it in band (the greater of the two alone,
    ///   `2e-9`, would not);
    /// - both out of `(0, 2e-9)`: one shift moves both, no gap: inside.
    #[test]
    fn a_placed_side_carries_the_gap_between_its_ray_and_the_others() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let s = 1.25e-8_f64;
        let tilted = geom_core::Vec3::new((1.0 - s * s).sqrt(), s, 0.0);
        let (x, y) = (dir(0.0), dir(90.0));
        let at = |h: f64| Point3::new(0.0, h, 0.0);
        assert_eq!(wedge_holds(n, lv(x), lv(y), lv(tilted), band), Ok(true));
        assert!(wedge_holds(n, lv(x), lv(y), placed_side(tilted, at(5e-9)), band).is_err());
        assert!(
            wedge_holds(
                n,
                placed_side(x, at(2e-9)),
                lv(y),
                placed_side(tilted, at(-2e-9)),
                band
            )
            .is_err()
        );
        assert_eq!(
            wedge_holds(
                n,
                placed_side(x, at(2e-9)),
                lv(y),
                placed_side(tilted, at(2e-9)),
                band
            ),
            Ok(true)
        );
    }

    /// **A straight corner beside an edge answers alike however far within
    /// the band its point stands off the edge** (the review's probe of the
    /// departure unit): two halves of one edge, minted at the foot and
    /// placed at the point `g` off it, share their rays' origin, so their
    /// mutual turn, exactly zero, carries no gap, and a probe well inside
    /// the half-plane is held at `g = 0.4ε` and `0.6ε` alike.
    #[test]
    fn a_straight_corner_beside_an_edge_answers_alike_within_the_band() {
        let foot = Point3::origin();
        let read = |g: f64| {
            let q = Point3::new(0.0, g, 0.0);
            let half = |v: geom_core::Vec3<f64>| {
                WedgeSide::placed(
                    UnitVec3::squared(v),
                    geom_brep::EdgeReach::fixture_at(
                        geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0)),
                        foot,
                    )
                    .placed_at(q),
                )
            };
            wedge_holds_named(
                &crate::rows::OVERLAP_CORNER,
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                half(dir(0.0)),
                half(dir(180.0)),
                lv(dir(90.0)),
                Band::new(1e-9, 1e-8).unwrap(),
            )
        };
        assert_eq!(read(0.4e-9), Ok(true), "g = 0.4ε");
        assert_eq!(read(0.6e-9), Ok(true), "g = 0.6ε");
    }

    /// **The middle of a corner is levered at its chord scaled to the
    /// harmonic mean of its sides' reaches**, `chord·ab/(a + b)`, as the
    /// merge base levered the census's middle probe: a corner of two
    /// sides reaching 1, at `±45°` about `+x`, has its middle along `+x`
    /// at `√2·½ ≈ 0.707`. Read against a corner whose first bound leaves
    /// `t` below `+x`, `sin t` levered there is `0.8e-8`, in a band
    /// escalating at `1e-8`: refused. Doubled, or at the chord times one
    /// side's reach (`√2`), it would read `1.6e-8`, inside.
    #[test]
    fn a_corners_middle_is_levered_at_the_harmonic_mean_of_its_reaches() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let middle = WedgeSide::middle(lv(dir(-45.0)), lv(dir(45.0)), n).expect("a middle");
        let t = 0.8e-8 / (2.0_f64.sqrt() / 2.0);
        let below = geom_core::Vec3::new((1.0 - t * t).sqrt(), -t, 0.0);
        assert!(wedge_holds(n, lv(below), lv(dir(90.0)), middle, band).is_err());
    }

    /// **A cusp is not read**: two bounds leaving along one ray (the
    /// turn between them Zero, the two along each other) hold no
    /// direction, whichever side it leaves on; first order cannot order
    /// them, and tier 3 leaves such a corner silent.
    #[test]
    fn a_cusp_holds_no_direction() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let (a, b) = (lv(dir(0.0)), lv(dir(0.0)));
        for deg in [10.0, 90.0, 180.0, 270.0] {
            assert_eq!(
                wedge_holds(n, a, b, lv(dir(deg)), band),
                Ok(false),
                "{deg}°"
            );
        }
    }

    /// **Tier 3's wedge reads first order only, each side at its own
    /// reach** (the review's probes of the departure unit, at the merge
    /// base's outcomes). A corner of two line sides reaching 1e-3 at
    /// `(+x, +y)`; a line reaching 1 leaving `5e-9` above `+x`, past the
    /// band at its own reach: inside (the cut's reading, at the lesser
    /// reach, would read it along the bound). A circle arc leaving `0.9e-9`
    /// over 1e-3 below `+x` and bending toward `+y`: along the bound to
    /// first order, not inside (the cut's reading one order down would
    /// read the parting `1.6e-9` alone and call it inside).
    #[test]
    fn the_wedge_reads_first_order_at_each_sides_own_reach() {
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let (a, b) = (lv(dir(0.0) * 1e-3), lv(dir(90.0) * 1e-3));
        let t = 5e-9_f64;
        let line = lv(geom_core::Vec3::new(t.cos(), t.sin(), 0.0));
        assert_eq!(wedge_holds(n, a, b, line, band), Ok(true), "inside");
        let l = 1e-3;
        let tilt = 0.9e-9 / l;
        let arc = lv(geom_core::Vec3::new(tilt.cos(), -tilt.sin(), 0.0) * l);
        assert_eq!(
            wedge_holds(n, a, b, arc, band),
            Ok(false),
            "along, not inside"
        );
    }

    /// **A departure whose lever is known only from both sides refuses
    /// where its two readings disagree.** A spline with clustered knots
    /// and weights 1e±3, on a window where its parameter crawls: its
    /// reach from the start is read from below by the samples and from
    /// above through the whole carrier's net, a reading with no window,
    /// many times over (the edge's own cover reads the window and meets
    /// the reach). A side `θ = 1e-6` off the corner's first bound stands
    /// `θ·reach` off it, Zero at the bound from below and definitely
    /// inside at the bound from above, so neither verdict answers for
    /// the reach between them: the wedge refuses with their straddle,
    /// and reads no definite side.
    #[test]
    fn a_departure_known_from_both_sides_refuses_where_its_readings_disagree() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let p = Point3::new;
        let wild = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(
                    vec![
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        0.5,
                        0.500_000_1,
                        0.500_000_2,
                        1.0,
                        1.0,
                        1.0,
                        1.0,
                    ],
                    3,
                )
                .unwrap(),
                vec![
                    p(0.0, 0.0, 0.0),
                    p(1.0, 2.0, 0.0),
                    p(2.0, -1.0, 1.0),
                    p(3.0, 0.5, 0.0),
                    p(4.0, 1.0, 0.0),
                    p(5.0, 0.0, 2.0),
                    p(6.0, 0.0, 0.0),
                ],
                vec![1.0, 1e3, 1e-3, 1e3, 1e-3, 1e3, 1.0],
            )
            .unwrap(),
        ));
        let (t0, t1) = (0.2, 0.2001);
        // A bound from above that passes the reach many times over: the
        // whole carrier's net, which a reader with no window would read.
        let start = wild.eval(t0);
        let loose = geom_brep::ExtentBall::of_cover_from(Some(&wild.cover().unwrap()), start)
            .lever_from(start);
        let lever = geom_brep::edge_reach_bounds(&wild, (t0, t1), start, loose);
        let geom_brep::LeverBounds::Between { below, above } = lever else {
            panic!("a spline's reach is known from both sides, got {lever:?}");
        };
        let (below, above) = (below.length(), above.length());
        assert!(
            above > 50.0 * below,
            "the window's bound from above passes the samples' reach many times: {below}, {above}"
        );
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let theta = 1e-6_f64;
        let side = geom_core::Vec3::new(theta.cos(), theta.sin(), 0.0);
        let d = WedgeSide::along(UnitVec3::squared(side), lever);
        let (a, b) = (lv(dir(0.0)), lv(dir(90.0)));
        // Each bound alone reads a definite verdict, and they differ.
        let at = |l| WedgeSide::along(UnitVec3::squared(side), geom_brep::LeverBounds::Exact(l));
        assert_eq!(
            wedge_holds(n, a, b, at(geom_brep::LeverBounds::above(lever)), band),
            Ok(true)
        );
        assert_eq!(
            wedge_holds(n, a, b, at(geom_brep::LeverBounds::below(lever)), band),
            Ok(false)
        );
        // Read at both, the wedge refuses with the straddle.
        let refused = wedge_holds(n, a, b, d, band).expect_err("the readings disagree");
        assert_eq!(refused.predicate, Some("pinch_corner_straddle"));
    }

    fn recarry_line(body: &mut Body<f64>, edge: EdgeKey, tol: Tol) {
        let e = body.get_edge(edge).unwrap().clone();
        let (s, t) = edge_endpoints(body, e.he_plus).unwrap();
        let spec = geom_brep::EdgeCurveSpec::line_between(s, t);
        let curve = geom_brep::EdgeCurve::certify(
            spec,
            s,
            t,
            |_| Err(crate::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            Band::linear(tol).unwrap(),
            geom_brep::NurbsLane::certified(),
        )
        .expect("the chord certifies");
        *body.curves.get_mut(e.curve).unwrap() = CurveGeom::Certified(curve);
    }

    /// One edge, both ends at `p`: the whole circle about `center`,
    /// walked by `he_plus` counterclockwise about `axis`.
    fn recarry_full_circle(
        body: &mut Body<f64>,
        edge: EdgeKey,
        center: Point3<f64>,
        axis: geom_core::Vec3<f64>,
        tol: Tol,
    ) {
        let e = body.get_edge(edge).unwrap().clone();
        let (s, t) = edge_endpoints(body, e.he_plus).unwrap();
        assert!(s.equals_exactly(t), "a closed edge");
        let radius = (s - center).norm();
        let u_ref = (s - center) / radius;
        let carrier = geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::new(center, axis, u_ref),
            geom_core::Size::fixture(radius),
        ));
        let spec =
            geom_brep::EdgeCurveSpec::arc_of_circle(carrier, 0.0, std::f64::consts::TAU).unwrap();
        let curve = geom_brep::EdgeCurve::certify(
            spec,
            s,
            t,
            |_| Err(crate::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            Band::linear(tol).unwrap(),
            geom_brep::NurbsLane::certified(),
        )
        .expect("the whole circle certifies against its one end point");
        *body.curves.get_mut(e.curve).unwrap() = CurveGeom::Certified(curve);
    }

    /// A lamina whose face holds one ring through two vertices on
    /// one point key `P = (0, 0)`: the triangle `P, (0.5, -0.87),
    /// (0, -1)` and one closed arc about `(0, 0.2)`, tangent to the
    /// x axis at `P`, radius 0.2 (its area under the triangle's, so the
    /// loop's signed area keeps the ring's role). `crossed: false` walks the arc in the
    /// triangle's sense (a figure-eight hole, the ruling's legal
    /// shape); `crossed: true` walks it the other way, so each
    /// corner at `P` bridges the triangle and the disc.
    /// Returns the body, the ringed face and the oracle: whether
    /// some corner at `P` holds a side of the other corner,
    /// ignoring which edge the side lies on.
    fn closed_arc_pinch(crossed: bool, tol: Tol) -> (Body<f64>, FaceKey, bool) {
        let band = Band::linear(tol).unwrap();
        let p = Point3::new(0.0, 0.0, 0.0);
        let outer = [
            Point3::new(-5.0, -5.0, 0.0),
            Point3::new(5.0, -5.0, 0.0),
            Point3::new(5.0, 5.0, 0.0),
            Point3::new(-5.0, 5.0, 0.0),
        ];
        // The membrane's outward-CCW order, so the host's ring
        // walks P -> (0.3, 0) -> (0.5, -0.87) -> (0, -1): clockwise.
        let rim = [
            p,
            Point3::new(0.0, -1.0, 0.0),
            Point3::new(0.5, -0.87, 0.0),
            Point3::new(0.3, 0.0, 0.0),
        ];
        let (mut body, face) = lamina_with_ring(&outer, &rim, tol);
        let ring = body.get_face(face).unwrap().rings[0];
        let cycle = loop_cycle_of(&body, ring).unwrap();
        // The vertices at P and at (0.3, 0): merge the second onto P.
        let at = |body: &Body<f64>, q: Point3<f64>| {
            cycle
                .iter()
                .map(|&h| body.get_half_edge(h).unwrap().start)
                .find(|&v| vertex_point(body, v).unwrap().distance(q) < 1e-12)
                .unwrap()
        };
        let (vp, vq) = (at(&body, p), at(&body, rim[3]));
        let arc_he = *cycle
            .iter()
            .find(|&&h| {
                let e = body.get_half_edge(h).unwrap();
                let end = body.half_edge_end(h).unwrap();
                (e.start == vp && end == vq) || (e.start == vq && end == vp)
            })
            .unwrap();
        let arc_edge = body.get_half_edge(arc_he).unwrap().edge;
        let keep = body.get_vertex(vp).unwrap().point;
        let gone = body.get_vertex(vq).unwrap().point;
        body.vertices.get_mut(vq).unwrap().point = keep;
        body.points.remove(gone);
        let others: Vec<EdgeKey> = cycle
            .iter()
            .map(|&h| body.get_half_edge(h).unwrap().edge)
            .filter(|&e| e != arc_edge)
            .collect();
        for e in others {
            recarry_line(&mut body, e, tol);
        }
        // The triangle's sense in the ring, about the outward normal.
        let n = crate::face_normal::face_outward_normal_at(&body, face, p, band)
            .unwrap()
            .unwrap()
            .vec();
        let pts: Vec<Point3<f64>> = cycle
            .iter()
            .filter(|&&h| h != arc_he)
            .map(|&h| vertex_point(&body, body.get_half_edge(h).unwrap().start).unwrap())
            .collect();
        let mut area = geom_core::Vec3::new(0.0, 0.0, 0.0);
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            area = area + (a - Point3::origin()).cross(b - Point3::origin());
        }
        let tri_ccw = n.dot(area) > 0.0;
        let arc_ccw = tri_ccw != crossed;
        let ring_walks_plus = body.get_edge(arc_edge).unwrap().he_plus == arc_he;
        let axis = if arc_ccw == ring_walks_plus { n } else { -n };
        recarry_full_circle(&mut body, arc_edge, Point3::new(0.0, 0.2, 0.0), axis, tol);
        // The oracle: every side of every corner at P, edges ignored.
        let len = cycle.len();
        let corners: Vec<[WedgeSide<f64>; 2]> = (0..len)
            .filter(|&i| {
                let v = body.get_half_edge(cycle[i]).unwrap().start;
                vertex_point(&body, v).unwrap().distance(p) < 1e-12
            })
            .map(|i| {
                let prev = cycle[(i + len - 1) % len];
                [
                    WedgeSide::of(&side(&body, cycle[i]).unwrap().2.unwrap()),
                    WedgeSide::of(&side(&body, mate(&body, prev).unwrap()).unwrap().2.unwrap()),
                ]
            })
            .collect();
        assert_eq!(corners.len(), 2, "the ring passes P twice");
        let holds = (0..2).any(|k| {
            corners[1 - k]
                .iter()
                .any(|&d| wedge_holds(n, corners[k][0], corners[k][1], d, band).unwrap())
        });
        (body, face, holds)
    }

    /// Check 9's words on the ringed face alone. The membrane
    /// covering the hole is a bow-tie (two loops' worth of region
    /// through one point as one outer loop), crossed under the
    /// ruling either way, and it refuses in both rows below.
    fn host_words(body: &Body<f64>, face: FaceKey, tol: Tol) -> Vec<ValidationError> {
        check_9_words(body, tol)
            .into_iter()
            .filter(|e| crate::test_support::check_9_face(e) == Some(face))
            .collect()
    }

    /// The legal figure-eight hole with a closed arc: its ring's
    /// two corners at P are disjoint, and the host face passes.
    #[test]
    fn a_figure_eight_hole_with_a_closed_arc_passes() {
        let tol = Tol::witness();
        let (body, face, holds) = closed_arc_pinch(false, tol);
        assert!(!holds, "the oracle reads the legal ring uncrossed");
        assert_eq!(host_words(&body, face, tol), Vec::new());
    }

    /// **The crossed twin refuses.** The ring's corners at P are
    /// (leaving the arc at 0 deg, arriving from 270 deg) and (leaving at
    /// 300 deg, arriving off the arc at 180 deg): they overlap, each
    /// holding the OTHER end of the arc as a side. Both corners hold the
    /// arc's edge, so the arm reads sides, not edges: a closed edge
    /// brings one side at each end. Red where a side is skipped for
    /// lying on an edge the corner holds.
    #[test]
    fn a_crossed_pinch_through_a_closed_arc_refuses() {
        let tol = Tol::witness();
        let (body, face, holds) = closed_arc_pinch(true, tol);
        assert!(holds, "the oracle reads the crossed ring crossed");
        assert!(
            matches!(
                &host_words(&body, face, tol)[..],
                [ValidationError::PinchCornerCrossed { face: f, .. }] if *f == face
            ),
            "{:?}",
            host_words(&body, face, tol)
        );
    }
    /// A planar lamina whose one face carries one ring, both polygons
    /// chosen by the caller — the operator-built shape
    /// [`ops_holed_box`] has, at points a row can choose. Every step
    /// is a public Euler door; `plane_every_face` then fits the chart
    /// the nesting arm's gate reads.
    fn lamina_with_ring(
        outer: &[Point3<f64>],
        ring: &[Point3<f64>],
        tol: Tol,
    ) -> (Body<f64>, FaceKey) {
        assert!(ring.len() >= 3);
        let (mut body, at) = lamina(outer, tol);
        // Plant the ring and cover it with its membrane.
        plant_ring_face(&mut body, at, ring, tol);
        plane_every_face(&mut body, tol);
        let ringed: Vec<FaceKey> = body
            .faces
            .iter()
            .filter(|(_, f)| !f.rings.is_empty())
            .map(|(k, _)| k)
            .collect();
        assert_eq!(ringed.len(), 1, "one ring-bearing face");
        (body, ringed[0])
    }

    /// A planar lamina over `outer`, through the Euler doors, and a
    /// half-edge of one face's outer loop: where a row plants rings.
    fn lamina(outer: &[Point3<f64>], tol: Tol) -> (Body<f64>, HalfEdgeKey) {
        assert!(outer.len() >= 3);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(outer[0], geom_brep::FaceSense::ALONG).unwrap();
        let e0 = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                outer[1],
                tol,
            )
            .unwrap();
        let mut prev = e0;
        let mut vs = vec![e0.vertex];
        for p in &outer[2..] {
            prev = body
                .mev_line(
                    MevSite::Fan {
                        he1: prev.he_minus,
                        he2: prev.he_minus,
                    },
                    *p,
                    tol,
                )
                .unwrap();
            vs.push(prev.vertex);
        }
        let vlast = vs[vs.len() - 1];
        let vprev = if vs.len() >= 2 {
            vs[vs.len() - 2]
        } else {
            seed.vertex
        };
        let he_close = body.find_half_edge(seed.face, vlast, vprev).unwrap();
        let f = body
            .mef_chord(
                MefSite::Chords {
                    he1: he_close,
                    he2: e0.he_plus,
                },
                tol,
            )
            .unwrap();
        (body, f.he_plus)
    }

    /// The inverted `kfmrh` pick, as a raw re-labelling: the two loops
    /// of `face` swap roles and its `sense` flips, which is what the
    /// glue produces and nothing else.
    fn invert_roles(body: &Body<f64>, face: FaceKey) -> Body<f64> {
        let mut m = body.clone();
        let f = m.faces.get_mut(face).unwrap();
        let outer = f.outer;
        let ring = f.rings[0];
        f.outer = ring;
        f.rings[0] = outer;
        f.sense = !f.sense;
        m
    }

    /// The thin cross's outer loop — a shape whose centroid lies in a
    /// hole of its own region.
    fn cross_outer() -> Vec<Point3<f64>> {
        vec![
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(1.0, 10.0, 0.0),
            Point3::new(-1.0, 10.0, 0.0),
            Point3::new(-1.0, 1.0, 0.0),
            Point3::new(-10.0, 1.0, 0.0),
            Point3::new(-10.0, -1.0, 0.0),
            Point3::new(-1.0, -1.0, 0.0),
            Point3::new(-1.0, -10.0, 0.0),
            Point3::new(1.0, -10.0, 0.0),
            Point3::new(1.0, -1.0, 0.0),
            Point3::new(10.0, -1.0, 0.0),
            Point3::new(10.0, 1.0, 0.0),
        ]
    }

    /// The ring threading one of that cross's arms.
    fn cross_ring() -> Vec<Point3<f64>> {
        vec![
            Point3::new(-9.0, -0.4, 0.0),
            Point3::new(9.0, -0.4, 0.0),
            Point3::new(9.0, 0.4, 0.0),
            Point3::new(-9.0, 0.4, 0.0),
        ]
    }

    /// **The arm refuses none of three hand-built nested rings, and
    /// refuses all three inversions.** The false refusal is the
    /// failure to fear, so the fixtures are chosen to be awkward for a
    /// mean-radius or bounding-shape test rather than for the walk: a
    /// hole at the far end of a 50:1 plate, a ring hugging an L's
    /// concave corner, and a ring threading one arm of a thin cross
    /// (whose mean radius about the joint centroid is LARGER than the
    /// outer loop's — see
    /// [`mean_radius_nesting_is_not_a_containment_statement`]).
    #[test]
    fn the_nesting_arm_refuses_no_hand_built_nested_ring() {
        let tol = Tol::witness();
        for (name, outer, ring) in [
            (
                "10 x 0.2 plate, hole at one end",
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(10.0, 0.0, 0.0),
                    Point3::new(10.0, 0.2, 0.0),
                    Point3::new(0.0, 0.2, 0.0),
                ],
                vec![
                    Point3::new(8.5, 0.05, 0.0),
                    Point3::new(9.5, 0.05, 0.0),
                    Point3::new(9.5, 0.15, 0.0),
                    Point3::new(8.5, 0.15, 0.0),
                ],
            ),
            (
                "L-plate, ring hugging the concave corner",
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(10.0, 0.0, 0.0),
                    Point3::new(10.0, 2.0, 0.0),
                    Point3::new(2.0, 2.0, 0.0),
                    Point3::new(2.0, 10.0, 0.0),
                    Point3::new(0.0, 10.0, 0.0),
                ],
                vec![
                    Point3::new(1.2, 1.2, 0.0),
                    Point3::new(1.8, 1.2, 0.0),
                    Point3::new(1.8, 1.8, 0.0),
                    Point3::new(1.2, 1.8, 0.0),
                ],
            ),
            (
                "thin cross, ring threading one arm",
                cross_outer(),
                cross_ring(),
            ),
        ] {
            let (body, face) = lamina_with_ring(&outer, &ring, tol);
            let f = body.get_face(face).unwrap();
            assert!(
                plane_gate(&body, f.surface).is_some(),
                "{name}: the gate must be OPEN or the row asserts nothing"
            );
            assert!(
                check_9_words(&body, tol).is_empty(),
                "{name}: the arm refused a valid body: {:?}",
                check_9_words(&body, tol)
            );
            let got = check_9_words(&invert_roles(&body, face), tol);
            assert!(
                got.iter()
                    .any(|e| matches!(e, ValidationError::RingOutsideOuter { .. })),
                "{name}: the inversion must be refused; got {got:?}"
            );
        }
    }

    /// **A mean radius is not a containment statement**, which is why
    /// check 9's nesting arm does not use the shape `shell::is_inner_of_concentric_pair`
    /// uses — a TOPO row about a SHELL helper's SHAPE, kept beside the
    /// nesting rows because it is the argument for the instrument they
    /// pin.
    ///
    /// `is_inner_of_concentric_pair` compares mean radii about the pair's common
    /// centroid, which its own doc scopes to loops "concentric by
    /// construction". The thin cross is neither: measured off the
    /// body's own stored vertex positions, its nested ring's mean
    /// radius is LARGER than its outer loop's, so the mean-radius
    /// shape reads a genuinely nested ring as un-nested. The same body
    /// is an honest fixture the nesting arm blesses one row above.
    #[test]
    fn mean_radius_nesting_is_not_a_containment_statement() {
        let tol = Tol::witness();
        let (body, face) = lamina_with_ring(&cross_outer(), &cross_ring(), tol);
        let f = body.get_face(face).unwrap();
        let points = |lk: LoopKey| -> Vec<Point3<f64>> {
            loop_cycle_of(&body, lk)
                .unwrap()
                .into_iter()
                .filter_map(|he| {
                    vertex_point(&body, body.half_edges.get(he).map(|h| h.start).unwrap())
                })
                .collect()
        };
        let (outer_pts, ring_pts) = (points(f.outer), points(f.rings[0]));
        // The centroid of the two runs together, and each run's mean
        // distance from it — `shell::is_inner_of_concentric_pair`' arithmetic, restated
        // here because that helper is private to its own module.
        let origin = Point3::new(0.0, 0.0, 0.0);
        let mut sum = geom_core::Vec3::new(0.0, 0.0, 0.0);
        for p in outer_pts.iter().chain(ring_pts.iter()) {
            sum = sum + (*p - origin);
        }
        let centre = origin + sum / ((outer_pts.len() + ring_pts.len()) as f64);
        let mean = |run: &[Point3<f64>]| -> f64 {
            run.iter().map(|p| (*p - centre).norm()).sum::<f64>() / (run.len() as f64)
        };
        let (outer_mean, ring_mean) = (mean(&outer_pts), mean(&ring_pts));
        assert!(
            ring_mean > outer_mean,
            "the cross's nested ring must out-radius its outer loop for this \
             row to say anything: outer {outer_mean}, ring {ring_mean}"
        );
        // And the instrument that IS a containment statement blesses
        // the same body.
        assert!(
            check_9_words(&body, tol).is_empty(),
            "the containment walk reads the same body as nested"
        );
    }

    /// **The verdict is blind to orientation.** `Body::revert`
    /// reverses every cycle and flips every sense; the chart normal is
    /// handed to the walk without `Face::sense` folded in. Neither
    /// moves the FINDING. The witness may move, and that is stated in
    /// [`ValidationError::RingOutsideOuter`]'s doc rather than
    /// asserted away here, so the comparison is by variant and face.
    #[test]
    fn the_nesting_verdict_is_blind_to_orientation() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the run's band");
        let mut honest = ops_holed_box(tol).body;
        plane_every_face(&mut honest, tol);
        let face = honest
            .faces
            .iter()
            .find(|(_, f)| !f.rings.is_empty())
            .map(|(k, _)| k)
            .unwrap();
        let mutant = invert_roles(&honest, face);
        let shape = |b: &Body<f64>| -> Vec<String> {
            check_9_words(b, tol)
                .iter()
                .map(|e| match e {
                    ValidationError::RingOutsideOuter { face, .. } => {
                        format!("RingOutsideOuter({face:?})")
                    }
                    other => format!("{other:?}"),
                })
                .collect()
        };
        for (name, body) in [("honest", &honest), ("mutant", &mutant)] {
            let reverted = body.revert().unwrap();
            assert_eq!(
                shape(body),
                shape(&reverted),
                "{name}: revert moved check 9's verdict"
            );
        }
        // And an arc-bearing outer loop, where the walk crosses the
        // arc on its circle: the lune ring (nested) and the ring past
        // the arc (refused), each reverted.
        let bowed = [
            bowed_square_with_ring(10.5, 11.5, tol),
            bowed_square_with_ring(13.0, 14.0, tol),
        ];
        for (name, (body, _)) in ["lune", "past the arc"].into_iter().zip(&bowed) {
            let reverted = body.revert().unwrap();
            assert_eq!(
                shape(body),
                shape(&reverted),
                "{name}: revert moved check 9's verdict on an arc-bearing outer loop"
            );
        }
        let arc_bodies = bowed.iter().map(|(b, f)| (b, *f));
        // And directly, both signs of the chart normal at the arm.
        for (name, (body, face)) in ["honest", "mutant", "lune", "past the arc"]
            .into_iter()
            .zip(
                [(&honest, face), (&mutant, face)]
                    .into_iter()
                    .chain(arc_bodies),
            )
        {
            let f = body.get_face(face).unwrap();
            let Some(&Surface::Plane { frame, .. }) = body.get_surface(f.surface).ok() else {
                panic!("a plane")
            };
            let render = |v: RingNestingVerdict| match v {
                RingNestingVerdict::FaceSide => "FaceSide".to_string(),
                RingNestingVerdict::OffFaceSide { ring_vertex } => {
                    format!("OffFaceSide({ring_vertex:?})")
                }
                RingNestingVerdict::OnLoop(contact) => format!("OnLoop({contact:?})"),
                RingNestingVerdict::Undecided(e) => format!("Undecided({e})"),
            };
            assert_eq!(
                render(ring_nesting(body, f.outer, f.rings[0], frame, band)),
                render(ring_nesting(
                    body,
                    f.outer,
                    f.rings[0],
                    frame.reversed(),
                    band
                )),
                "{name}: the verdict moved with the chart's axis"
            );
        }
    }

    /// **The gate is shut on a non-planar face, in BOTH directions.**
    /// A body the arm refuses while its face carries a plane goes
    /// silent when the same face carries a pending slot — the
    /// residue, and the control beside it is what makes the silence a
    /// measurement rather than a vacuum.
    #[test]
    fn the_nesting_arm_is_silent_on_a_non_planar_face() {
        let tol = Tol::witness();
        let outer = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(10.0, 0.0, 0.0),
            Point3::new(10.0, 10.0, 0.0),
            Point3::new(0.0, 10.0, 0.0),
        ];
        let ring = vec![
            Point3::new(4.0, 4.0, 0.0),
            Point3::new(6.0, 4.0, 0.0),
            Point3::new(6.0, 6.0, 0.0),
            Point3::new(4.0, 6.0, 0.0),
        ];
        let (body, face) = lamina_with_ring(&outer, &ring, tol);
        let inverted = invert_roles(&body, face);
        assert!(
            check_9_words(&inverted, tol)
                .iter()
                .any(|e| matches!(e, ValidationError::RingOutsideOuter { .. })),
            "the control: the planar inversion IS refused"
        );
        for (name, b) in [("nested", &body), ("inverted", &inverted)] {
            let mut c = b.clone();
            let sense = c.get_face(face).unwrap().sense;
            c.set_face_surface(face, crate::construction::FaceSurface::Pending { sense })
                .unwrap();
            let got = nesting_words(&c, tol);
            assert!(got.is_empty(), "non-planar {name}: not silent: {got:?}");
        }
    }

    /// A 10 x 10 square lamina whose right edge is re-carried as the
    /// arc about (5, 5) bowing out to `x = 5 + 5√2`, holding a 2-high
    /// square ring spanning `x0..x1` at mid-height.
    fn bowed_square_with_ring(x0: f64, x1: f64, tol: Tol) -> (Body<f64>, FaceKey) {
        let outer = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(10.0, 0.0, 0.0),
            Point3::new(10.0, 10.0, 0.0),
            Point3::new(0.0, 10.0, 0.0),
        ];
        let ring = vec![
            Point3::new(x0, 4.0, 0.0),
            Point3::new(x1, 4.0, 0.0),
            Point3::new(x1, 6.0, 0.0),
            Point3::new(x0, 6.0, 0.0),
        ];
        let (mut body, face) = lamina_with_ring(&outer, &ring, tol);
        let outer_loop = body.get_face(face).unwrap().outer;
        let right = loop_cycle_of(&body, outer_loop)
            .unwrap()
            .into_iter()
            .map(|he| body.get_half_edge(he).unwrap().edge)
            .find(|&e| {
                let (a, b) = edge_endpoints(&body, body.get_edge(e).unwrap().he_plus).unwrap();
                a.x == 10.0 && b.x == 10.0
            })
            .expect("the square's right edge");
        recarry_as_arc(&mut body, right, Point3::new(5.0, 5.0, 0.0), tol);
        (body, face)
    }

    /// **`point_in_loop`'s verdict is blind to which of the plane's two
    /// frames it is handed on an arc-bearing loop**, the property ring
    /// re-homing relies on when it hands the walk a face's chart with the
    /// face's sense left out. The polygon rows' half of it is pinned in
    /// `tests/review_m3_pr3_pil.rs`; this is the arc rows' half, on the
    /// bowed square: the lune, past the arc, the polygon's interior,
    /// outside the chord side, and the arc's apex.
    #[test]
    fn point_in_loop_is_blind_to_the_normals_sign_on_an_arc_bearing_loop() {
        use crate::LoopContainment as C;
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the run's band");
        let (body, face) = bowed_square_with_ring(10.5, 11.5, tol);
        let outer = body.get_face(face).unwrap().outer;
        let up = geom::Frame::new(
            Point3::origin(),
            geom_core::Vec3::new(0.0, 0.0, 1.0),
            geom_core::Vec3::new(1.0, 0.0, 0.0),
        );
        let apex = 5.0 + 5.0 * core::f64::consts::SQRT_2;
        for (name, q, want) in [
            ("in the lune", (11.0, 5.0), C::In),
            ("past the arc", (13.0, 5.0), C::Out),
            ("inside the polygon", (5.0, 5.0), C::In),
            ("left of the square", (-1.0, 5.0), C::Out),
            ("on the arc's apex", (apex, 5.0), C::OnBoundary),
        ] {
            let q = Point3::new(q.0, q.1, 0.0);
            let read = |n| {
                crate::containment::point_in_loop(&body, outer, n, q, band)
                    .unwrap_or_else(|e| panic!("{name}: the walk refused: {e:?}"))
            };
            assert_eq!(read(up), want, "{name}: under +z");
            assert_eq!(read(up.reversed()), want, "{name}: under -z");
        }
    }

    /// **An arc-bearing outer loop is decided, on its own region.** The
    /// right edge of a 10 x 10 square re-carried as an arc bowing
    /// OUTWARD, to `x = 5 + 5√2`, leaves a lune between the chord
    /// `x = 10` and the arc that the polygon through the four vertices
    /// does not hold. A ring in the lune is inside the loop and certifies, although the
    /// polygon walk reads its every vertex `Out` (asserted, so the
    /// fixture provably reaches the lune); a ring past the arc is
    /// outside it and is refused by name.
    #[test]
    fn an_arc_bearing_outer_loop_is_decided_on_its_own_region() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the run's band");
        for (name, x0, x1, inside) in [
            ("in the lune", 10.5, 11.5, true),
            ("past the arc", 13.0, 14.0, false),
        ] {
            let (body, face) = bowed_square_with_ring(x0, x1, tol);
            let outer_loop = body.get_face(face).unwrap().outer;
            let f = body.get_face(face).unwrap();
            let normal = plane_gate(&body, f.surface).expect("a planar face").axis();
            let ring_loop = f.rings[0];
            let first = loop_cycle_of(&body, ring_loop).unwrap()[0];
            let rp = vertex_point(&body, body.get_half_edge(first).unwrap().start).unwrap();
            assert_eq!(
                crate::containment::point_in_vertex_polygon(
                    body.cycle_loop(outer_loop).expect("a cycle"),
                    normal,
                    rp,
                    band
                )
                .unwrap(),
                crate::LoopContainment::Out,
                "{name}: the polygon through the vertices places the ring outside"
            );
            let got = nesting_words(&body, tol);
            if inside {
                assert!(
                    got.is_empty(),
                    "{name}: the lune is the loop's region: {got:?}"
                );
            } else {
                assert!(
                    got.iter().any(|e| matches!(
                        e,
                        ValidationError::RingOutsideOuter { face: fk, ring, .. }
                            if *fk == face && *ring == ring_loop
                    )),
                    "{name}: must be refused by name; got {got:?}"
                );
            }
        }
    }

    /// **An empty ring is decided on its vertex's position.** `kemr`
    /// mints a ring holding one lone vertex and no cycle. It bounds no
    /// region, so "does it enclose the outer loop" has no answer — but
    /// "does it sit inside the face's region" does, and a lone-vertex
    /// ring planted outside is the same defect as any other ring
    /// outside. The row plants one well outside a 10 x 10 face and one
    /// inside it, and asserts the refusal names the lone vertex.
    #[test]
    fn an_empty_ring_outside_the_outer_loop_is_refused() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the run's band");
        let outer = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(10.0, 0.0, 0.0),
            Point3::new(10.0, 10.0, 0.0),
            Point3::new(0.0, 10.0, 0.0),
        ];
        let ring = vec![
            Point3::new(4.0, 4.0, 0.0),
            Point3::new(6.0, 4.0, 0.0),
            Point3::new(6.0, 6.0, 0.0),
            Point3::new(4.0, 6.0, 0.0),
        ];
        let (body, face) = lamina_with_ring(&outer, &ring, tol);
        for (name, at, outside) in [
            ("outside", Point3::new(100.0, 100.0, 0.0), true),
            ("inside", Point3::new(2.0, 2.0, 0.0), false),
        ] {
            let mut b = body.clone();
            let point = b.add_point(at);
            let vertex = b.vertices.insert(Vertex {
                point,
                emanating: None,
            });
            let lone = b.loops.insert(Loop {
                boundary: LoopBoundary::Empty { vertex },
                face,
            });
            b.faces.get_mut(face).unwrap().rings.push(lone);
            let f = b.get_face(face).unwrap();
            let Some(&Surface::Plane { frame, .. }) = b.get_surface(f.surface).ok() else {
                panic!("a plane")
            };
            let verdict = ring_nesting(&b, f.outer, lone, frame, band);
            if outside {
                assert!(
                    matches!(
                        verdict,
                        RingNestingVerdict::OffFaceSide { ring_vertex } if ring_vertex == vertex
                    ),
                    "{name}: the lone vertex must be the witness"
                );
            } else {
                assert!(
                    matches!(verdict, RingNestingVerdict::FaceSide),
                    "{name}: a lone vertex inside the region is no finding"
                );
            }
        }
    }

    /// Re-carries `edge` of a lamina on the plane `z = k·x` as the arc,
    /// under a half turn, of the ellipse that plane cuts from the unit
    /// cylinder about `z` (`cylinder`, a surface of `body`) — an exact
    /// `Ellipse` carrier, described as the two surfaces' intersection.
    fn recarry_as_ellipse_arc(
        body: &mut Body<f64>,
        edge: EdgeKey,
        plane: crate::geometry::SurfaceKey,
        cylinder: crate::geometry::SurfaceKey,
        k: f64,
        tol: Tol,
    ) {
        let stored = body.get_edge(edge).unwrap().clone();
        let (start, end) = edge_endpoints(body, stored.he_plus).unwrap();
        let m = (1.0 + k * k).sqrt();
        let u_ref = geom_core::Vec3::new(1.0, 0.0, k) / m;
        let (axis, t0, t1) = [1.0, -1.0]
            .into_iter()
            .find_map(|z| {
                let axis = geom_core::Vec3::new(-k, 0.0, 1.0) * (z / m);
                let v = axis.cross(u_ref);
                let angle = |q: Point3<f64>| {
                    let w = q - Point3::origin();
                    w.dot(v).atan2(w.dot(u_ref) / m)
                };
                let t0 = angle(start);
                let t1 = t0 + (angle(end) - t0).rem_euclid(std::f64::consts::TAU);
                (t1 - t0 < std::f64::consts::PI).then_some((axis, t0, t1))
            })
            .expect("one sense of the ellipse is the short arc");
        let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), axis, u_ref),
            geom_core::Size::fixture(m),
            geom_core::Size::fixture(1.0),
        ));
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(plane, cylinder),
                selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
            },
            carrier,
            param_start: t0,
            param_end: t1,
        };
        let surfaces = |key| body.resolve_surface(key);
        let curve = geom_brep::EdgeCurve::certify(
            spec,
            start,
            end,
            surfaces,
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            Band::linear(tol).unwrap(),
            geom_brep::NurbsLane::certified(),
        )
        .expect("the ellipse arc certifies");
        *body.curves.get_mut(stored.curve).unwrap() = CurveGeom::Certified(curve);
    }

    /// **An outer loop of ellipse arcs is decided, in both directions.**
    /// The plane `z = 0.4·x` cuts the unit cylinder in an ellipse; a
    /// lamina on that plane whose outer loop is three exact `Ellipse`
    /// arcs of it holds a ring. The walk reads each arc on its conic:
    /// a ring inside certifies, a ring outside is refused by name. The
    /// no-crossing premise is ASSUMED on such a loop — check 9's meeting
    /// arms have no row for an ellipse edge — and these rings are far
    /// from the ellipse, so the row does not lean on it. The role
    /// inversion of the nested body, whose ring is the ellipse, is
    /// refused too.
    #[test]
    fn an_ellipse_bearing_outer_loop_is_decided_both_ways() {
        let tol = Tol::witness();
        let k = 0.4;
        let on_plane = |x: f64, y: f64| Point3::new(x, y, k * x);
        let outer: Vec<Point3<f64>> = [0.0, 1.0, 2.0]
            .iter()
            .map(|i| {
                let t = i * std::f64::consts::TAU / 3.0;
                on_plane(t.cos(), t.sin())
            })
            .collect();
        for (name, cx, inside) in [("inside", 0.0, true), ("outside", 3.0, false)] {
            let ring = vec![
                on_plane(cx - 0.2, -0.2),
                on_plane(cx + 0.2, -0.2),
                on_plane(cx + 0.2, 0.2),
                on_plane(cx - 0.2, 0.2),
            ];
            let (mut body, face) = lamina_with_ring(&outer, &ring, tol);
            let cylinder = body.add_surface(
                crate::test_support_fixtures::CylFrame::canonical(1.0)
                    .surface(geom_core::Tol::witness()),
            );
            let f = body.get_face(face).unwrap();
            let (plane, outer_loop, ring_loop) = (f.surface, f.outer, f.rings[0]);
            let edges: Vec<EdgeKey> = loop_cycle_of(&body, outer_loop)
                .unwrap()
                .into_iter()
                .map(|he| body.get_half_edge(he).unwrap().edge)
                .collect();
            for e in edges {
                recarry_as_ellipse_arc(&mut body, e, plane, cylinder, k, tol);
            }
            let got = nesting_words(&body, tol);
            if inside {
                assert!(
                    got.is_empty(),
                    "{name}: the ellipse's region holds the ring: {got:?}"
                );
                let inverted = check_9_words(&invert_roles(&body, face), tol);
                assert!(
                    inverted
                        .iter()
                        .any(|e| matches!(e, ValidationError::RingOutsideOuter { .. })),
                    "{name}: the role inversion is refused; got {inverted:?}"
                );
            } else {
                assert!(
                    got.iter().any(|e| matches!(
                        e,
                        ValidationError::RingOutsideOuter { face: fk, ring, .. }
                            if *fk == face && *ring == ring_loop
                    )),
                    "{name}: must be refused by name; got {got:?}"
                );
            }
        }
    }

    /// **A ring crossing an ellipse-bearing outer loop is refused in every
    /// walk order.** The ellipse lamina of
    /// [`an_ellipse_bearing_outer_loop_is_decided_both_ways`], and a square
    /// ring straddling its rim at `x = 1`: two corners inside, two
    /// outside. Check 9's meeting arms have no row for an ellipse edge, so
    /// only the nesting arm sees the crossing, and it must refuse it
    /// whichever corner the ring's walk starts at.
    #[test]
    fn a_ring_crossing_an_ellipse_rim_is_refused_in_every_walk_order() {
        let tol = Tol::witness();
        let k = 0.4;
        let on_plane = |x: f64, y: f64| Point3::new(x, y, k * x);
        let outer: Vec<Point3<f64>> = [0.0, 1.0, 2.0]
            .iter()
            .map(|i| {
                let t = i * std::f64::consts::TAU / 3.0;
                on_plane(t.cos(), t.sin())
            })
            .collect();
        let corners = [(0.7, -0.2), (1.3, -0.2), (1.3, 0.2), (0.7, 0.2)];
        for start in 0..corners.len() {
            let ring: Vec<Point3<f64>> = (0..corners.len())
                .map(|i| {
                    let (x, y) = corners[(start + i) % corners.len()];
                    on_plane(x, y)
                })
                .collect();
            let (mut body, face) = lamina_with_ring(&outer, &ring, tol);
            let cylinder = body.add_surface(
                crate::test_support_fixtures::CylFrame::canonical(1.0)
                    .surface(geom_core::Tol::witness()),
            );
            let f = body.get_face(face).unwrap();
            let (plane, outer_loop, ring_loop) = (f.surface, f.outer, f.rings[0]);
            let edges: Vec<EdgeKey> = loop_cycle_of(&body, outer_loop)
                .unwrap()
                .into_iter()
                .map(|he| body.get_half_edge(he).unwrap().edge)
                .collect();
            for e in edges {
                recarry_as_ellipse_arc(&mut body, e, plane, cylinder, k, tol);
            }
            let got = nesting_words(&body, tol);
            assert!(
                got.iter().any(|e| matches!(
                    e,
                    ValidationError::RingOutsideOuter { face: fk, ring, .. }
                        if *fk == face && *ring == ring_loop
                )),
                "the walk from corner {start}: the crossing ring is refused; got {got:?}"
            );
        }
    }

    /// **A lone-vertex ring on an ellipse arc of its outer loop meets
    /// it, at that arc.** The ellipse lamina of
    /// [`an_ellipse_bearing_outer_loop_is_decided_both_ways`] with a lone
    /// vertex planted on its first arc's interior. Contact arms 2, 3 and 5
    /// have no locus for an `Ellipse` edge and arm 1 sees no vertex there,
    /// so the contact half clears the pair and only the nesting arm's
    /// boundary pass sees the touch: `RingMeetsOuter { VertexOnEdge }`
    /// naming the lone vertex and the arc.
    #[test]
    fn a_lone_vertex_on_an_ellipse_arc_of_the_outer_loop_meets_it() {
        let tol = Tol::witness();
        let k = 0.4;
        let on_plane = |x: f64, y: f64| Point3::new(x, y, k * x);
        let at = |t: f64| on_plane(t.cos(), t.sin());
        let outer: Vec<Point3<f64>> = [0.0, 1.0, 2.0]
            .iter()
            .map(|i| at(i * std::f64::consts::TAU / 3.0))
            .collect();
        let ring = vec![
            on_plane(-0.2, -0.2),
            on_plane(0.2, -0.2),
            on_plane(0.2, 0.2),
            on_plane(-0.2, 0.2),
        ];
        let (mut body, face) = lamina_with_ring(&outer, &ring, tol);
        let cylinder = body.add_surface(
            crate::test_support_fixtures::CylFrame::canonical(1.0)
                .surface(geom_core::Tol::witness()),
        );
        let f = body.get_face(face).unwrap();
        let (plane, outer_loop) = (f.surface, f.outer);
        let edges: Vec<EdgeKey> = loop_cycle_of(&body, outer_loop)
            .unwrap()
            .into_iter()
            .map(|he| body.get_half_edge(he).unwrap().edge)
            .collect();
        for &e in &edges {
            recarry_as_ellipse_arc(&mut body, e, plane, cylinder, k, tol);
        }
        let arc = *edges
            .iter()
            .find(|&&e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                let mut ends = [
                    vertex_point(&body, a).unwrap(),
                    vertex_point(&body, b).unwrap(),
                ];
                ends.sort_by(|p, q| q.x.total_cmp(&p.x));
                ends[0].equals_exactly(outer[0]) && ends[1].equals_exactly(outer[1])
            })
            .expect("the arc from the first corner to the second");
        let point = body.add_point(at(std::f64::consts::TAU / 6.0));
        let lone = body.vertices.insert(Vertex {
            point,
            emanating: None,
        });
        let ring = body.loops.insert(Loop {
            boundary: LoopBoundary::Empty { vertex: lone },
            face,
        });
        body.faces.get_mut(face).unwrap().rings.push(ring);
        let got = check_9_words(&body, tol);
        assert!(
            got.iter().any(|e| matches!(
                e,
                ValidationError::RingMeetsOuter {
                    face: fk,
                    ring: r,
                    contact: RingContact::VertexOnEdge { ring_vertex, outer_edge },
                } if *fk == face && *r == ring && *ring_vertex == lone && *outer_edge == arc
            )),
            "the lone vertex meets the arc it stands on: {got:?}"
        );
    }

    /// A circle of radius 10 about the origin split at −0.01, 0.01 and
    /// π, carried as three arcs of it (one circle to `loop_circle`, asserted), on
    /// a lamina: the body, its outer loop, the chart, the radius.
    fn split_circle(band: Band) -> (Body<f64>, LoopKey, geom::Frame<f64>, f64) {
        let tol = Tol::witness();
        let r = 10.0;
        let outer: Vec<Point3<f64>> = [-0.01_f64, 0.01, core::f64::consts::PI]
            .iter()
            .map(|t| Point3::new(r * t.cos(), r * t.sin(), 0.0))
            .collect();
        let ring = vec![
            Point3::new(-5.5, -0.5, 0.0),
            Point3::new(-4.5, -0.5, 0.0),
            Point3::new(-4.5, 0.5, 0.0),
            Point3::new(-5.5, 0.5, 0.0),
        ];
        let (mut body, face) = lamina_with_ring(&outer, &ring, tol);
        let outer_loop = body.get_face(face).unwrap().outer;
        recarry_loop(&mut body, outer_loop, Point3::new(0.0, 0.0, 0.0), tol);
        assert!(
            matches!(
                crate::contain::loop_circle(body.cycle_loop(outer_loop).expect("a cycle"), band),
                Ok(Some(_))
            ),
            "three arcs of one circle are the disc class"
        );
        let normal = plane_gate(&body, body.get_face(face).unwrap().surface).unwrap();
        (body, outer_loop, normal, r)
    }

    /// **A ray-level margin abandons the ray, not the point.** The
    /// circle of [`split_circle`], and a query 2ε to 9ε below the
    /// line `y = 10·sin 0.01` through two of its vertices: a ray along
    /// that line passes within the band of both, so its SIDE row lands
    /// in band. That is a fact about the ray — the pre-pass has already
    /// put `q` ten metres from the boundary — and the walk takes the
    /// next ray and answers `In`.
    #[test]
    fn a_ray_level_margin_retries_the_ray() {
        let band = Band::new(1e-9, 1e-8).expect("ε = 1e-9, K = 10");
        let (body, outer_loop, normal, r) = split_circle(band);
        for delta in [2e-9, 5e-9, 9e-9] {
            let q = Point3::new(0.0, r * 0.01_f64.sin() - delta, 0.0);
            let got = crate::containment::point_in_loop(&body, outer_loop, normal, q, band);
            assert!(
                matches!(got, Ok(crate::LoopContainment::In)),
                "δ = {delta:e}: a point ten metres inside the circle is In; got {got:?}"
            );
        }
    }

    /// **Near an arc's end the walk decides what the radial row does.**
    /// A circle of radius 10 split at −0.01, 0.01 and π — one circle,
    /// so `boolean::loop_circle` reads one circle — and a query
    /// just below the short arc's end at angle 0.01, at 20ε to 80ε
    /// from the ray line through it (ε = 1e-9, K = 10). The radial
    /// margin is ten metres; only the rays are ever near anything. The
    /// ray toward that end crosses the circle 20ε–80ε from a window's
    /// end, where an angular window margin compresses by `sin(w/2)`
    /// into the band: the walk must abandon THAT RAY, not the point.
    #[test]
    fn a_query_near_a_short_arcs_end_is_placed_not_escalated() {
        let band = Band::new(1e-9, 1e-8).expect("ε = 1e-9, K = 10");
        let (body, outer_loop, normal, r) = split_circle(band);
        for delta in [2e-7, 5e-7, 8e-7] {
            let q = Point3::new(0.0, r * 0.01_f64.sin() - delta, 0.0);
            let got = crate::containment::point_in_loop(&body, outer_loop, normal, q, band);
            assert!(
                matches!(got, Ok(crate::LoopContainment::In)),
                "δ = {delta:e}: a point ten metres inside the circle is In; got {got:?}"
            );
        }
    }

    /// **A lone-vertex ring on a DISC outer loop is decided on its one
    /// point, in all three outcomes the walk's radial boundary row
    /// has.** Crate-side because no public door can put it there: tier 2
    /// refuses an empty loop at rest (`ScaffoldingEmptyLoop`), so this
    /// is the arm's own contract on a ring the arm is written to read.
    /// The outer loop is four quarter arcs of one circle (centre (5, 5),
    /// radius 1), which `boolean::loop_circle` reads as one circle;
    /// inside is `Inside`, outside names the lone vertex, and a margin
    /// strictly between the band's coincidence and escalation
    /// thresholds is `Undecided` — never read as nested. On a CYCLE
    /// ring that third outcome is shadowed: the contact arms decide the
    /// same radial gap first ([`ring_side`]'s doc).
    #[test]
    fn an_empty_ring_on_a_disc_outer_loop_is_decided_three_ways() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the run's band");
        let outer: Vec<Point3<f64>> = OUTER_DEGREES
            .iter()
            .map(|d| {
                let t = d.to_radians();
                Point3::new(5.0 + t.cos(), 5.0 + t.sin(), 0.0)
            })
            .collect();
        let ring = vec![
            Point3::new(4.9, 4.9, 0.0),
            Point3::new(5.1, 4.9, 0.0),
            Point3::new(5.1, 5.1, 0.0),
            Point3::new(4.9, 5.1, 0.0),
        ];
        let (mut body, face) = lamina_with_ring(&outer, &ring, tol);
        let outer_loop = body.get_face(face).unwrap().outer;
        recarry_loop(&mut body, outer_loop, Point3::new(5.0, 5.0, 0.0), tol);
        let f = body.get_face(face).unwrap();
        assert!(
            matches!(
                crate::contain::loop_circle(body.cycle_loop(f.outer).expect("a cycle"), band),
                Ok(Some(_))
            ),
            "one circle on every outer edge is the disc class"
        );
        let normal = plane_gate(&body, f.surface).expect("the gate opens");
        // Strictly between ε and K·ε for any K > 1.
        let in_band = tol.eps() * tol.k().sqrt();
        for (name, at) in [
            ("inside", Point3::new(5.3, 5.2, 0.0)),
            ("outside", Point3::new(100.0, 100.0, 0.0)),
            ("in band", Point3::new(5.0, 6.0 - in_band, 0.0)),
        ] {
            let mut b = body.clone();
            let point = b.add_point(at);
            let vertex = b.vertices.insert(Vertex {
                point,
                emanating: None,
            });
            let lone = b.loops.insert(Loop {
                boundary: LoopBoundary::Empty { vertex },
                face,
            });
            b.faces.get_mut(face).unwrap().rings.push(lone);
            let outer = b.get_face(face).unwrap().outer;
            let verdict = ring_nesting(&b, outer, lone, normal, band);
            let ok = match name {
                "inside" => matches!(verdict, RingNestingVerdict::FaceSide),
                "outside" => matches!(
                    verdict,
                    RingNestingVerdict::OffFaceSide { ring_vertex } if ring_vertex == vertex
                ),
                // The walk's one point-level row on a circle — the gap at
                // the point's foot, `geom`'s on-carrier reading — speaks, not a ray's.
                _ => matches!(
                    verdict,
                    RingNestingVerdict::Undecided(ContainError::Escalated { diag: ref d, .. })
                        if d.predicate == Some("curve_carrier_gap")
                ),
            };
            assert!(ok, "{name}: wrong verdict, {verdict:?}");
        }
    }

    /// **A ring by a spiric edge is placed; one in its band is reported,
    /// not nested.** A planar cap bounded by a spiric arc and its chord
    /// (the plane `x = ½` through a torus, R = 2, r = 1), and a
    /// lone-vertex ring planted at three points: just inside the spiric's
    /// midpoint, inside the ball the whole arc lies in, which the walk
    /// places by crossing the arc on the oval; off the midpoint by more
    /// than the band's coincidence threshold and less than its escalation
    /// threshold, where check 9 reports the ring rather than nesting it;
    /// and far outside.
    #[test]
    fn a_ring_by_a_spiric_edge_is_placed_and_one_in_its_band_is_reported() {
        use core::f64::consts::FRAC_PI_2;
        use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the run's band");
        let spiric = geom::Curve3::Spiric {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
            offset: 0.5,
        };
        let (p0, p1) = (spiric.eval(-FRAC_PI_2), spiric.eval(FRAC_PI_2));
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).expect("a seed");
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.5, 0.0, 0.0),
                geom_core::Vec3::unit_x(),
                geom_core::Vec3::unit_y(),
            ),
        });
        let torus = body.add_surface(Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
        });
        let arc = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p1,
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(torus, plane),
                        selector: geom_brep::CurveSelector::Witness(spiric.eval(0.0)),
                    },
                    carrier: spiric.clone(),
                    param_start: -FRAC_PI_2,
                    param_end: FRAC_PI_2,
                },
                tol,
            )
            .expect("the spiric arc");
        let cap = body
            .mef(
                MefSite::Chords {
                    he1: arc.he_minus,
                    he2: arc.he_plus,
                },
                EdgeCurveSpec::line_between(p1, p0),
                crate::euler::FaceSurface::Shared {
                    key: plane,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .expect("the chord closes the cap");
        let face = cap.face;
        let f = body.get_face(face).expect("the cap");
        let normal = plane_gate(&body, f.surface).expect("the gate opens");
        let (mid, chord_mid) = (spiric.eval(0.0), p0 + (p1 - p0) * 0.5);
        let inward = (chord_mid - mid).normalize();
        for (name, at) in [
            ("near the spiric", mid + (chord_mid - mid) * 0.01),
            (
                "in the spiric's band",
                mid + inward * (0.5 * (band.zero() + band.escalate())),
            ),
            ("far outside", Point3::new(0.5, 100.0, 100.0)),
        ] {
            let mut b = body.clone();
            let point = b.add_point(at);
            let vertex = b.vertices.insert(Vertex {
                point,
                emanating: None,
            });
            let lone = b.loops.insert(Loop {
                boundary: LoopBoundary::Empty { vertex },
                face,
            });
            b.faces.get_mut(face).unwrap().rings.push(lone);
            let outer = b.get_face(face).unwrap().outer;
            let verdict = ring_nesting(&b, outer, lone, normal, band);
            let ok = match name {
                "near the spiric" => matches!(verdict, RingNestingVerdict::FaceSide),
                // At the least ε the point, its margin `1.358e-11` just
                // inside the escalate edge 1.37e-11, is read undecided by
                // the clearance's own question (`bool_contact_spiric_clear`)
                // before the contact's (main's row is red at that ε too).
                "in the spiric's band" => matches!(
                    verdict,
                    RingNestingVerdict::Undecided(ContainError::Escalated { diag: ref d, .. })
                        if d.predicate == Some("bool_contact_spiric")
                            || (tol.eps() <= test_utils::least_eps()
                                && d.predicate == Some("bool_contact_spiric_clear"))
                ),
                _ => matches!(
                    verdict,
                    RingNestingVerdict::OffFaceSide { ring_vertex } if ring_vertex == vertex
                ),
            };
            assert!(ok, "{name}: wrong verdict, {verdict:?}");
            if name == "in the spiric's band" {
                let words = check_9_words(&b, tol);
                assert!(
                    words.iter().any(|e| matches!(
                        e,
                        ValidationError::RingNestingUndecided {
                            face: at_face,
                            ring,
                            source: ContainError::Escalated { .. },
                        } if *at_face == face && *ring == lone
                    )),
                    "check 9 reports the unplaced ring: {words:?}"
                );
            }
        }
    }

    /// **A ring that CROSSES its outer loop is refused by name** — the
    /// line case: the ring walks out past `x = 10` and back, crossing
    /// the outer edge `(10, 0)–(10, 10)` at two points neither loop has
    /// a vertex at. The first cycle vertex is inside, so without the
    /// meeting arm the nesting walk settles the ring as nested and the
    /// body passes.
    #[test]
    fn a_ring_crossing_its_outer_loop_is_refused() {
        let tol = Tol::witness();
        let ring = vec![
            Point3::new(5.0, 5.0, 0.0),
            Point3::new(15.0, 5.0, 0.0),
            Point3::new(15.0, 7.0, 0.0),
            Point3::new(5.0, 7.0, 0.0),
        ];
        let (body, face) = lamina_with_ring(&square_outer(), &ring, tol);
        let got = check_9_words(&body, tol);
        assert!(
            matches!(
                got.as_slice(),
                [ValidationError::RingMeetsOuter {
                    face: f,
                    contact: RingContact::EdgesMeet { .. },
                    ..
                }] if *f == face
            ),
            "one crossing, named by its edges: got {got:?}"
        );
    }

    /// The outer loop of the crossing rows: the square `[0, 10]²`.
    fn square_outer() -> Vec<Point3<f64>> {
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(10.0, 0.0, 0.0),
            Point3::new(10.0, 10.0, 0.0),
            Point3::new(0.0, 10.0, 0.0),
        ]
    }

    /// Four points on the circle `(center, radius)` in `z = 0`, at the
    /// given angles in degrees, counter-clockwise.
    fn on_circle(center: Point3<f64>, radius: f64, degrees: [f64; 4]) -> Vec<Point3<f64>> {
        degrees
            .iter()
            .map(|d| {
                let t = d.to_radians();
                Point3::new(
                    center.x + radius * t.cos(),
                    center.y + radius * t.sin(),
                    0.0,
                )
            })
            .collect()
    }

    /// The angles the circular loops of these rows put their vertices
    /// at: every arc under a half turn, and none at 0° or 180°, where
    /// the rows put their crossings and tangencies — so no vertex arm
    /// can see the contact and only the meeting arms are measured.
    const RING_DEGREES: [f64; 4] = [60.0, 120.0, 240.0, 300.0];
    /// The same, for a circular outer loop.
    const OUTER_DEGREES: [f64; 4] = [45.0, 135.0, 225.0, 315.0];

    /// Re-carries `edge` of a `z = 0` lamina as the arc about `center`
    /// between its two stored end points that is under a half turn —
    /// the certified arc a sketch would have minted there.
    fn recarry_as_arc(body: &mut Body<f64>, edge: EdgeKey, center: Point3<f64>, tol: Tol) {
        recarry_as_sweep(body, edge, center, false, tol);
    }

    /// [`recarry_as_arc`], or with `long` the arc OVER a half turn —
    /// the other way round the same circle.
    fn recarry_as_sweep(
        body: &mut Body<f64>,
        edge: EdgeKey,
        center: Point3<f64>,
        long: bool,
        tol: Tol,
    ) {
        let stored = body.get_edge(edge).unwrap().clone();
        let (start, end) = edge_endpoints(body, stored.he_plus).unwrap();
        let radius = (start - center).norm();
        let u_ref = geom_core::Vec3::new(1.0, 0.0, 0.0);
        let (axis, t0, t1) = [1.0, -1.0]
            .into_iter()
            .find_map(|z| {
                let axis = geom_core::Vec3::new(0.0, 0.0, z);
                let v_ref = axis.cross(u_ref);
                let angle = |q: Point3<f64>| {
                    let w = q - center;
                    w.dot(v_ref).atan2(w.dot(u_ref))
                };
                let t0 = angle(start);
                let t1 = t0 + (angle(end) - t0).rem_euclid(std::f64::consts::TAU);
                ((t1 - t0 < std::f64::consts::PI) != long).then_some((axis, t0, t1))
            })
            .expect("one sense of the circle is the arc asked for");
        let carrier = geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::new(center, axis, u_ref),
            geom_core::Size::fixture(radius),
        ));
        let spec = geom_brep::EdgeCurveSpec::arc_of_circle(carrier, t0, t1).unwrap();
        let curve = geom_brep::EdgeCurve::certify(
            spec,
            start,
            end,
            |_| Err(crate::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            Band::linear(tol).unwrap(),
            geom_brep::NurbsLane::certified(),
        )
        .expect("the arc certifies against its own end points");
        *body.curves.get_mut(stored.curve).unwrap() = CurveGeom::Certified(curve);
    }

    /// Re-carries every edge of `r#loop` as an arc about `center`.
    fn recarry_loop(body: &mut Body<f64>, r#loop: LoopKey, center: Point3<f64>, tol: Tol) {
        let edges: Vec<EdgeKey> = loop_cycle_of(body, r#loop)
            .unwrap()
            .into_iter()
            .map(|he| body.get_half_edge(he).unwrap().edge)
            .collect();
        for edge in edges {
            recarry_as_arc(body, edge, center, tol);
        }
    }

    /// A lamina whose outer loop is `outer` and whose ring is the circle
    /// `(ring_center, ring_radius)`, carried by four arcs; with
    /// `outer_circle` set, the outer loop's edges are re-carried as arcs
    /// of that circle too. Hand-built: no public door mints a ring that
    /// crosses or touches its outer loop — `Profile` validation refuses
    /// both — and that is the shape these rows exist to put at rest.
    fn lamina_with_circular_ring(
        outer: &[Point3<f64>],
        outer_circle: Option<Point3<f64>>,
        ring_center: Point3<f64>,
        ring_radius: f64,
        tol: Tol,
    ) -> (Body<f64>, FaceKey) {
        let ring = on_circle(ring_center, ring_radius, RING_DEGREES);
        let (mut body, face) = lamina_with_ring(outer, &ring, tol);
        let f = body.get_face(face).unwrap().clone();
        recarry_loop(&mut body, f.rings[0], ring_center, tol);
        if let Some(center) = outer_circle {
            recarry_loop(&mut body, f.outer, center, tol);
        }
        (body, face)
    }

    /// Check 9's one word on `body`, asserted to be a `RingMeetsOuter`
    /// on `face` whose contact `shape` accepts.
    fn assert_meets(
        name: &str,
        body: &Body<f64>,
        face: FaceKey,
        shape: impl Fn(&RingContact) -> bool,
    ) {
        let tol = Tol::witness();
        let got = check_9_words(body, tol);
        assert!(
            matches!(
                got.as_slice(),
                [ValidationError::RingMeetsOuter { face: f, contact, .. }]
                    if *f == face && shape(contact)
            ),
            "[{name}] got {got:?}"
        );
    }

    /// **Two whole circles that cross or touch are refused, as circles**
    /// — arm 4, exact on the class. Outer: radius 5 about the origin.
    /// The crossing ring (radius 1 about `(4.3, 0)`) has every vertex
    /// inside the outer circle and bows past it between two of them,
    /// the shape `ring_side`'s doc says only the contact half can
    /// see. The internally tangent ring (about `(4, 0)`) and the
    /// externally tangent one (about `(6, 0)`) touch at `(5, 0)`, where
    /// neither loop has a vertex.
    #[test]
    fn two_whole_circles_that_cross_or_touch_are_refused() {
        let tol = Tol::witness();
        let o = Point3::new(0.0, 0.0, 0.0);
        let outer = on_circle(o, 5.0, OUTER_DEGREES);
        for (name, at) in [
            ("crossing", 4.3),
            ("internally tangent", 4.0),
            ("externally tangent", 6.0),
        ] {
            let (body, face) =
                lamina_with_circular_ring(&outer, Some(o), Point3::new(at, 0.0, 0.0), 1.0, tol);
            let f = body.get_face(face).unwrap();
            let (outer_loop, ring_loop) = (f.outer, f.rings[0]);
            let got = check_9_words(&body, tol);
            assert!(
                matches!(
                    got.as_slice(),
                    [ValidationError::RingMeetsOuter {
                        contact: RingContact::Circles { ring_loop: r, outer_loop: q },
                        ..
                    }] if *r == ring_loop && *q == outer_loop
                ),
                "[{name}] got {got:?}"
            );
        }
    }

    /// The five placements [`circle_pair`] tells apart, each decided
    /// exactly — the same outer circle, radius 5 about the origin, and
    /// a radius-1 circle whose centre sits at `x`.
    #[test]
    fn circle_pair_names_all_five_placements() {
        let band = Band::linear(Tol::witness()).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        for (x, want) in [
            (7.0, CirclePair::Apart),
            (6.0, CirclePair::ExternallyTangent),
            (4.3, CirclePair::Crossing),
            (4.0, CirclePair::InternallyTangent),
            (2.0, CirclePair::Nested),
        ] {
            let got = circle_pair(circles_of(o, 5.0, Point3::new(x, 0.0, 0.0), 1.0), band);
            assert_eq!(got, Ok(want), "centre at x = {x}");
        }
        // Symmetric in the pair: the larger circle as the second one.
        assert_eq!(
            circle_pair(circles_of(Point3::new(4.0, 0.0, 0.0), 1.0, o, 5.0), band),
            Ok(CirclePair::InternallyTangent)
        );
    }

    /// **An edge pair meeting at a point is refused, by its edges** —
    /// arm 5 — on each carrier pairing it has a closed form for that a
    /// row can reach without arm 4: a circular ring crossing and touching
    /// a square's straight edge `x = 10` (line × arc), and crossing an
    /// outer loop one of whose edges is an arc bulging out to `x = 12`
    /// (arc × arc — the outer loop bears one arc among lines, so it is
    /// not a whole circle and arm 4 does not open). Every ring vertex
    /// in the crossing rows is inside the outer loop.
    #[test]
    fn an_edge_pair_meeting_at_a_point_is_refused() {
        let tol = Tol::witness();
        let square = square_outer();
        for (name, at) in [("line × arc crossing", 9.3), ("line × arc tangency", 9.0)] {
            let (body, face) =
                lamina_with_circular_ring(&square, None, Point3::new(at, 5.0, 0.0), 1.0, tol);
            assert_meets(name, &body, face, |c| {
                matches!(c, RingContact::EdgesMeet { .. })
            });
        }
        // The square's right edge re-carried as the arc through
        // (10, 0) and (10, 10) about (4.75, 5): radius 7.25, bulging to
        // x = 12. The ring, radius 1 about (11.2, 5), bows past it.
        let (mut body, face) =
            lamina_with_circular_ring(&square, None, Point3::new(11.2, 5.0, 0.0), 1.0, tol);
        let outer_loop = body.get_face(face).unwrap().outer;
        let right = loop_cycle_of(&body, outer_loop)
            .unwrap()
            .into_iter()
            .map(|he| body.get_half_edge(he).unwrap().edge)
            .find(|&e| {
                let (a, b) = edge_endpoints(&body, body.get_edge(e).unwrap().he_plus).unwrap();
                a.x == 10.0 && b.x == 10.0
            })
            .expect("the square's right edge");
        recarry_as_arc(&mut body, right, Point3::new(4.75, 5.0, 0.0), tol);
        assert_meets(
            "arc × arc crossing",
            &body,
            face,
            |c| matches!(c, RingContact::EdgesMeet { outer_edge, .. } if *outer_edge == right),
        );
    }

    /// **The controls: a ring near its outer loop but clear of it
    /// certifies, and one in the band escalates rather than passing.**
    /// Each shape of the meeting rows — a whole circle inside a whole
    /// circle, and a circle beside a straight edge — placed three ways:
    /// the concentric annulus and a hole well clear of the rim
    /// (silent), a hole `4·K·ε` from the rim — the closest a clear ring
    /// can be at this run's ε, down to `4e-11` m at `ε = 1e-12` —
    /// (silent), and a hole `ε·√K` from the rim, strictly inside the
    /// band (`RingContactEscalated`, never read as clear).
    #[test]
    fn a_ring_near_its_outer_loop_is_decided_three_ways() {
        let tol = Tol::witness();
        let o = Point3::new(0.0, 0.0, 0.0);
        let disc = on_circle(o, 5.0, OUTER_DEGREES);
        let clear = 4.0 * tol.k() * tol.eps();
        let in_band = tol.eps() * tol.k().sqrt();
        let square = square_outer();
        // (name, outer loop, outer circle, ring centre, ring radius)
        let silent = [
            ("concentric annulus", &disc, Some(o), o, 2.0),
            (
                "off-centre hole near the rim",
                &disc,
                Some(o),
                Point3::new(3.9, 0.0, 0.0),
                1.0,
            ),
            (
                "disc hole 4Kε from the rim",
                &disc,
                Some(o),
                Point3::new(4.0 - clear, 0.0, 0.0),
                1.0,
            ),
            (
                "hole 4Kε from a straight edge",
                &square,
                None,
                Point3::new(9.0 - clear, 5.0, 0.0),
                1.0,
            ),
            (
                "hole well clear of a straight edge",
                &square,
                None,
                Point3::new(8.5, 5.0, 0.0),
                1.0,
            ),
        ];
        for (name, outer, outer_circle, center, radius) in silent {
            let (body, _) = lamina_with_circular_ring(outer, outer_circle, center, radius, tol);
            let got = check_9_words(&body, tol);
            assert!(got.is_empty(), "[{name}] a clear ring drew {got:?}");
        }
        for (name, outer, outer_circle, center) in [
            (
                "disc hole in band of the rim",
                disc.clone(),
                Some(o),
                Point3::new(4.0 - in_band, 0.0, 0.0),
            ),
            (
                "hole in band of a straight edge",
                square_outer(),
                None,
                Point3::new(9.0 - in_band, 5.0, 0.0),
            ),
        ] {
            let (body, face) = lamina_with_circular_ring(&outer, outer_circle, center, 1.0, tol);
            let got = check_9_words(&body, tol);
            assert!(
                matches!(
                    got.as_slice(),
                    [ValidationError::RingContactEscalated { face: f, .. }] if *f == face
                ),
                "[{name}] got {got:?}"
            );
        }
    }

    /// Check 9's words on a `z = 0` lamina whose outer loop is `outer`
    /// and whose ring is `ring`, after `arcs` re-carries the named
    /// edges — each `(from, to, centre)` an edge between two of the
    /// given points, re-carried as the short arc about `centre`.
    fn words_with_arcs(
        outer: &[Point3<f64>],
        ring: &[Point3<f64>],
        arcs: &[(Point3<f64>, Point3<f64>, Point3<f64>)],
    ) -> (Vec<ValidationError>, FaceKey) {
        let arcs: Vec<_> = arcs.iter().map(|&(a, b, c)| (a, b, c, false)).collect();
        words_with_sweeps(outer, ring, &arcs)
    }

    /// An edge to re-carry: its two ends, the centre, and whether the
    /// arc asked for is the one over a half turn.
    type Sweep = (Point3<f64>, Point3<f64>, Point3<f64>, bool);

    /// [`words_with_arcs`], each arc's fourth field asking for the arc
    /// over a half turn ([`recarry_as_sweep`]).
    fn words_with_sweeps(
        outer: &[Point3<f64>],
        ring: &[Point3<f64>],
        arcs: &[Sweep],
    ) -> (Vec<ValidationError>, FaceKey) {
        let tol = Tol::witness();
        let (mut body, face) = lamina_with_ring(outer, ring, tol);
        for &(from, to, centre, long) in arcs {
            let edge = body
                .edges
                .iter()
                .find(|(_, e)| {
                    edge_endpoints(&body, e.he_plus).is_some_and(|(a, b)| {
                        let same = |x: Point3<f64>, y: Point3<f64>| x.equals_exactly(y);
                        (same(a, from) && same(b, to)) || (same(a, to) && same(b, from))
                    })
                })
                .map(|(k, _)| k)
                .expect("the named edge");
            recarry_as_sweep(&mut body, edge, centre, long, tol);
        }
        (check_9_words(&body, tol), face)
    }

    /// **A short arc's end facing a wall, clear of it, is not a
    /// meeting** (review MAJOR-1). The ring's arc — radius 10, a
    /// 0.02-rad sweep, centre `(10 − δ, −5)` — ends at `Q = (10 − δ, 5)`
    /// facing the square's wall `x = 10`. The arc's circle meets the
    /// wall about `δ` of arc length PAST `Q`, outside the trim. An
    /// angular trim test compresses that distance by `sin(w/2) ≈ 0.01`,
    /// so it read `δ = 50ε` as the endpoint and `δ = 500ε` as the band;
    /// a trim decided as a distance reads both as clear.
    #[test]
    fn a_short_arcs_end_near_a_wall_is_clear() {
        let tol = Tol::witness();
        for k in [50.0, 500.0] {
            let d = k * tol.eps();
            let c = Point3::new(10.0 - d, -5.0, 0.0);
            let q = Point3::new(10.0 - d, 5.0, 0.0);
            let s = 0.02_f64;
            let a = Point3::new(c.x - 10.0 * s.sin(), c.y + 10.0 * s.cos(), 0.0);
            let r = Point3::new(9.9 - d, 4.0, 0.0);
            let (got, _) = words_with_arcs(&square_outer(), &[q, a, r], &[(q, a, c)]);
            assert!(got.is_empty(), "[δ = {k}ε] a clear ring drew {got:?}");
        }
    }

    /// **A near-tangency far from the arc's trim is not an
    /// escalation** (review MAJOR-2). A quarter-disc hole — centre
    /// `(5, 1 + 3ε)`, radius 1, its arc from 0° to 90° — above the
    /// square's bottom edge: the circle comes within `3ε` of the edge,
    /// in the band, but at 270°, where the arc is not. The trim must
    /// be decided before the band is.
    #[test]
    fn a_near_tangency_off_the_arcs_trim_is_clear() {
        let tol = Tol::witness();
        let y = 1.0 + 3.0 * tol.eps();
        let c = Point3::new(5.0, y, 0.0);
        let e = Point3::new(6.0, y, 0.0);
        let n = Point3::new(5.0, y + 1.0, 0.0);
        let (got, _) = words_with_arcs(&square_outer(), &[c, e, n], &[(e, n, c)]);
        assert!(got.is_empty(), "a clear quarter-disc drew {got:?}");
    }

    /// **An OUTER vertex on a ring edge's interior is a meeting**
    /// (review MINOR-1), the mirror of arm 2. The ring is the circle
    /// about `(5, 5)`, radius 2; the outer loop's vertex
    /// `V = (7 + δ, 5)` points at it, its two edges falling away. At
    /// `δ = ε/2` the loops touch at `V`; at `δ = 3ε` whether they do is
    /// in the band, and must escalate rather than certify.
    #[test]
    fn an_outer_vertex_on_a_ring_edge_is_a_meeting() {
        let tol = Tol::witness();
        let centre = Point3::new(5.0, 5.0, 0.0);
        for (k, touches) in [(0.5, true), (3.0, false)] {
            let d = k * tol.eps();
            let outer = vec![
                Point3::new(7.04 + d, 1.0, 0.0),
                Point3::new(7.0 + d, 5.0, 0.0),
                Point3::new(7.04 + d, 9.0, 0.0),
                Point3::new(0.0, 9.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ];
            let (body, face) = lamina_with_circular_ring(&outer, None, centre, 2.0, tol);
            let got = check_9_words(&body, tol);
            let ok = if touches {
                matches!(
                    got.as_slice(),
                    [ValidationError::RingMeetsOuter {
                        face: f,
                        contact: RingContact::OuterVertexOnEdge { .. },
                        ..
                    }] if *f == face
                )
            } else {
                matches!(got.as_slice(), [ValidationError::RingContactEscalated { face: f, .. }] if *f == face)
            };
            assert!(ok, "[δ = {k}ε] got {got:?}");
        }
    }

    /// **A ring vertex on an outer arc's CIRCLE but far from its trim
    /// is not a meeting** (review NOTE-2). The outer loop is a 30 × 10
    /// rectangle whose right edge bulges out as an arc of the circle
    /// about `(22, 5)` through its two corners; the D-shaped hole's arc
    /// lies on that same circle, around 180° — twenty metres from the
    /// outer arc's window. The two arcs share a carrier and no point.
    #[test]
    fn a_ring_arc_on_an_outer_arcs_circle_off_its_trim_is_clear() {
        let centre = Point3::new(22.0, 5.0, 0.0);
        let radius = (64.0_f64 + 25.0).sqrt();
        let at = |deg: f64| {
            let t = deg.to_radians();
            Point3::new(
                centre.x + radius * t.cos(),
                centre.y + radius * t.sin(),
                0.0,
            )
        };
        let outer = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(30.0, 0.0, 0.0),
            Point3::new(30.0, 10.0, 0.0),
            Point3::new(0.0, 10.0, 0.0),
        ];
        let (a, b) = (at(170.0), at(190.0));
        let ring = vec![a, b, Point3::new(14.0, 5.0, 0.0)];
        let (got, _) = words_with_arcs(
            &outer,
            &ring,
            &[
                (
                    Point3::new(30.0, 0.0, 0.0),
                    Point3::new(30.0, 10.0, 0.0),
                    centre,
                ),
                (a, b, centre),
            ],
        );
        assert!(
            got.is_empty(),
            "a hole on the outer arc's circle drew {got:?}"
        );
    }

    /// **A SHORT arc and a NEAR-FULL arc near a wall are decided three
    /// ways**, the controls the trim's conditioning owes: an angular
    /// window compresses arc length near an arc's end by `sin(w/2)`,
    /// which is small on both. Each is placed `4·K·ε` from the square's
    /// wall `x = 10` (silent), `ε·√K` from it (escalated, never read as
    /// clear), and `1e-4` through it (refused by its edges).
    ///
    /// - The short arc: radius 10, a 0.02-rad sweep centred on 0°, its
    ///   middle nearest the wall, closed by a vertex behind it.
    /// - The near-full arc: radius 1, a 350° sweep whose 10° mouth faces
    ///   away from the wall, closed by two lines into its centre.
    #[test]
    fn short_and_near_full_arcs_near_a_wall_are_decided_three_ways() {
        let tol = Tol::witness();
        let clear = 4.0 * tol.k() * tol.eps();
        let in_band = tol.eps() * tol.k().sqrt();
        let short = |gap: f64| {
            let c = Point3::new(-gap, 5.0, 0.0);
            let h = 0.01_f64;
            let a = Point3::new(c.x + 10.0 * h.cos(), 5.0 + 10.0 * h.sin(), 0.0);
            let b = Point3::new(c.x + 10.0 * h.cos(), 5.0 - 10.0 * h.sin(), 0.0);
            words_with_sweeps(
                &square_outer(),
                &[a, b, Point3::new(9.0, 5.0, 0.0)],
                &[(a, b, c, false)],
            )
        };
        let near_full = |gap: f64| {
            let c = Point3::new(9.0 - gap, 5.0, 0.0);
            let h = 5.0_f64.to_radians();
            let a = Point3::new(c.x - h.cos(), 5.0 + h.sin(), 0.0);
            let b = Point3::new(c.x - h.cos(), 5.0 - h.sin(), 0.0);
            words_with_sweeps(&square_outer(), &[a, b, c], &[(a, b, c, true)])
        };
        for (name, build) in [
            (
                "short arc",
                &short as &dyn Fn(f64) -> (Vec<ValidationError>, FaceKey),
            ),
            ("near-full arc", &near_full),
        ] {
            let (got, _) = build(clear);
            assert!(got.is_empty(), "[{name}, clear] got {got:?}");
            let (got, face) = build(in_band);
            assert!(
                matches!(got.as_slice(), [ValidationError::RingContactEscalated { face: f, .. }] if *f == face),
                "[{name}, in band] got {got:?}"
            );
            let (got, face) = build(-1e-4);
            assert!(
                matches!(
                    got.as_slice(),
                    [ValidationError::RingMeetsOuter {
                        face: f,
                        contact: RingContact::EdgesMeet { .. },
                        ..
                    }] if *f == face
                ),
                "[{name}, through] got {got:?}"
            );
        }
        // The near-full arc's MOUTH facing the wall, its carrier poking
        // through inside the mouth — 0.14 rad either side of 0°, where
        // the 0.6-rad mouth has no arc — and its ends clear inside.
        let c = Point3::new(9.01, 5.0, 0.0);
        let h = 0.3_f64;
        let a = Point3::new(c.x + h.cos(), 5.0 + h.sin(), 0.0);
        let b = Point3::new(c.x + h.cos(), 5.0 - h.sin(), 0.0);
        let (got, _) = words_with_sweeps(&square_outer(), &[a, c, b], &[(a, b, c, true)]);
        assert!(got.is_empty(), "[mouth facing the wall] got {got:?}");
    }

    /// **A ring LINE crossing an outer ARC is a meeting** — arm 5 with
    /// the line as the ring's edge: a square hole whose right side pokes
    /// out of a disc face of radius 5.
    #[test]
    fn a_ring_line_crossing_an_outer_arc_is_refused() {
        let tol = Tol::witness();
        let o = Point3::new(0.0, 0.0, 0.0);
        let outer = on_circle(o, 5.0, OUTER_DEGREES);
        let ring = vec![
            Point3::new(3.0, -1.0, 0.0),
            Point3::new(6.0, -1.0, 0.0),
            Point3::new(6.0, 1.0, 0.0),
            Point3::new(3.0, 1.0, 0.0),
        ];
        let (mut body, face) = lamina_with_ring(&outer, &ring, tol);
        let outer_loop = body.get_face(face).unwrap().outer;
        recarry_loop(&mut body, outer_loop, o, tol);
        assert_meets("ring line × outer arc", &body, face, |c| {
            matches!(c, RingContact::EdgesMeet { .. })
        });
    }

    /// An arc of the `z = 0` circle `(center, radius)` from `from` to
    /// `to` degrees, counter-clockwise, as arm 5 reads it.
    fn arc_segment(center: Point3<f64>, radius: f64, from: f64, to: f64) -> MeetSegment<f64> {
        MeetSegment::Arc {
            circle: geom::Circle::new(
                geom::Frame::new(
                    center,
                    geom_core::Vec3::new(0.0, 0.0, 1.0),
                    geom_core::Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::fixture(radius),
            ),
            t0: from.to_radians(),
            t1: to.to_radians(),
        }
    }

    /// **An arc's window reads a point off its circle at the point's
    /// foot** (`work/restfront/check-9-reads-an-internal-tangencys-trims-at-the-radical-foot.md`).
    /// A decided internal tangency's radical foot stands about `g·r/d`
    /// off both circles: 0.029·r near-concentric. The window projects it
    /// onto the circle, so an arc ending 0.01 rad short of the tangency
    /// direction reads it OUT whether it stands inside or outside the
    /// circle, and whether the arc's apex is 2.5 rad or 0.3 rad away.
    /// The old chordal-defect reading put the inside point in at the far
    /// apex (+0.0063) and the outside one in at the near one (+0.0116).
    /// An arc holding the tangency reads it in from either side.
    #[test]
    fn an_arc_window_reads_an_off_circle_point_at_its_foot() {
        let band = Band::linear(Tol::witness()).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let short = 0.01_f64.to_degrees();
        for (name, arc, off, inside) in [
            (
                "far apex, point inside",
                arc_segment(o, 1.0, short, short + 2.0 * 2.49_f64.to_degrees()),
                0.971,
                false,
            ),
            (
                "near apex, point outside",
                arc_segment(o, 1.0, short, short + 2.0 * 0.29_f64.to_degrees()),
                1.029,
                false,
            ),
            (
                "holding it, point inside",
                arc_segment(o, 1.0, -30.0, 30.0),
                0.971,
                true,
            ),
            (
                "holding it, point outside",
                arc_segment(o, 1.0, -30.0, 30.0),
                1.029,
                true,
            ),
        ] {
            let got = window(arc, Point3::new(off, 0.0, 0.0), band);
            assert_eq!(
                (matches!(got, Window::In), matches!(got, Window::Out)),
                (inside, !inside),
                "[{name}]"
            );
        }
    }

    /// **Arm 5's branches no body in the rows above reaches first**,
    /// asked of the pair function directly (the arms before it answer
    /// these shapes on a real loop pair, which is the argument for the
    /// branches, not a test of them).
    ///
    /// - Two collinear lines: overlapping, touching end to end, and
    ///   apart along their common line.
    /// - Two arcs of ONE circle with disjoint trims: apart
    ///   (`ring_outer_meet_centres`).
    /// - Two crossing circles whose arcs hold one of the two meeting
    ///   points each (a meeting), or hold neither (apart).
    #[test]
    fn arm_5_decides_the_branches_the_loop_rows_cannot_reach() {
        let band = Band::linear(Tol::witness()).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let line = |a: (f64, f64), b: (f64, f64)| MeetSegment::Line {
            a: Point3::new(a.0, a.1, 0.0),
            b: Point3::new(b.0, b.1, 0.0),
        };
        for (name, second, meets) in [
            ("collinear overlap", line((2.0, 0.0), (5.0, 0.0)), true),
            ("collinear end to end", line((3.0, 0.0), (5.0, 0.0)), true),
            ("collinear apart", line((4.0, 0.0), (5.0, 0.0)), false),
        ] {
            let got = segments_meet(line((0.0, 0.0), (3.0, 0.0)), second, n, band);
            assert_eq!(matches!(got, EdgePair::Meet), meets, "[{name}]");
            assert!(!matches!(got, EdgePair::Unsure(_)), "[{name}] decided");
        }
        let o = Point3::new(0.0, 0.0, 0.0);
        assert!(
            matches!(
                segments_meet(
                    arc_segment(o, 2.0, 0.0, 90.0),
                    arc_segment(o, 2.0, 180.0, 270.0),
                    n,
                    band
                ),
                EdgePair::Apart
            ),
            "two arcs of one circle, disjoint trims"
        );
        // Circles about the origin and (2, 0), both radius 2: they meet
        // at (1, ±√3), i.e. at 60° and 300° on the first and at 120°
        // and 240° on the second.
        let c2 = Point3::new(2.0, 0.0, 0.0);
        assert!(
            matches!(
                segments_meet(
                    arc_segment(o, 2.0, 30.0, 90.0),
                    arc_segment(c2, 2.0, 100.0, 170.0),
                    n,
                    band
                ),
                EdgePair::Meet
            ),
            "the upper meeting point is in both trims"
        );
        assert!(
            matches!(
                segments_meet(
                    arc_segment(o, 2.0, 30.0, 90.0),
                    arc_segment(c2, 2.0, 200.0, 260.0),
                    n,
                    band
                ),
                EdgePair::Apart
            ),
            "each arc holds a different meeting point"
        );
    }

    /// **Two segments on one line, far apart along it and in the band
    /// across it, are apart** (the four readers' witness,
    /// `work/cpair/two-spans-projections-on-one-line-are-read-four-ways`).
    /// `(0,0,0)–(1,0,0)` and `(3, 5·10⁻¹², 0)–(4, 5·10⁻¹², 0)` at
    /// `ε = 10⁻¹²`: `b`'s ends lie in the escalation band of `a`'s line, but
    /// its projection on `a`'s axis lies two metres past `a`'s end. On main
    /// arm 5 read the four sides first and kept the pair `Unsure` on the
    /// in-band ones; read from the gap first, it is apart, in either order.
    #[test]
    fn two_segments_on_one_line_far_apart_along_it_are_apart() {
        let band = Band::new(1e-12, 1e-11).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let a = MeetSegment::Line {
            a: Point3::new(0.0, 0.0, 0.0),
            b: Point3::new(1.0, 0.0, 0.0),
        };
        let b = MeetSegment::Line {
            a: Point3::new(3.0, 5e-12, 0.0),
            b: Point3::new(4.0, 5e-12, 0.0),
        };
        for (order, got) in [
            ("a first", segments_meet(a, b, n, band)),
            ("b first", segments_meet(b, a, n, band)),
        ] {
            assert!(matches!(got, EdgePair::Apart), "[{order}] apart");
        }
    }

    /// **A segment whose end touches the middle of another, square to it,
    /// is never read apart by the gap**, at every length and scale. In Q
    /// `a` ends at `a1`, and `b` runs from `a1 + (s, −t)` to `a1 − (s, −t)`,
    /// square to `a1 − a0 = k·(t, s)`; every coordinate is an integer
    /// times a power of two, so the stored points are the real ones. So
    /// `b`'s projection on `a`'s axis starts exactly where `a`'s ends:
    /// the gap is zero, and only the rounding of the projections, about
    /// `u` of `a`'s length, can read it open. Red where the gap's charge
    /// is dropped: a long `a` then reads apart past the band.
    #[test]
    fn an_end_touching_the_middle_of_a_square_segment_is_never_read_apart_by_the_gap() {
        let band = Band::new(1e-12, 1e-11).unwrap();
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let mut rng = test_utils::fuzz::start("check-9-gap-touch");
        let int =
            |rng: &mut test_utils::fuzz::Rng, bits: f64| rng.range(1.0, 2f64.powf(bits)).floor();
        for _ in 0..test_utils::fuzz::scaled(4000) {
            let scale = 2f64.powi(-(rng.range(0.0, 30.0) as i32));
            let (x, y) = (int(&mut rng, 40.0), int(&mut rng, 40.0));
            let (t, s, k) = (
                int(&mut rng, 10.0),
                int(&mut rng, 10.0),
                int(&mut rng, 10.0),
            );
            let at = |px: f64, py: f64| Point3::new(px * scale, py * scale, 0.0);
            let a = MeetSegment::Line {
                a: at(x - k * t, y - k * s),
                b: at(x, y),
            };
            let b = MeetSegment::Line {
                a: at(x + s, y - t),
                b: at(x - s, y + t),
            };
            for (order, got) in [
                ("a first", segments_meet(a, b, n, band)),
                ("b first", segments_meet(b, a, n, band)),
            ] {
                assert!(
                    !matches!(got, EdgePair::Apart),
                    "[{order}] a touching pair read apart: a1 ({x}, {y}), (t, s) ({t}, {s}), \
                     k {k}, scale {scale:e} — {}",
                    test_utils::fuzz::replay()
                );
            }
        }
    }

    /// **Two arcs that cross are read meeting, at radii orders of
    /// magnitude apart**, in either order and at `f64` and `Interval`:
    /// the two arc pairs of `arc-arc-secant-arm-misses-crossings-at-unequal-radii`
    /// (r = 62.76 × 1.28e-7, and r = 80.44 × 0.0317, crossing 2.0e-11
    /// inside the large arc's end), each trim counter-clockwise. A
    /// crossing placed by a difference of squares sits off the smaller
    /// circle by up to its radius, and the pair reads `Apart` (or, at
    /// `Interval`, escalates).
    ///
    /// The second half pins the backstop a secant's unclamped
    /// half-chord relies on: a candidate that is the poison (NaN at
    /// `f64`; at `Interval` the empty `√−1` and the partial
    /// `√[−10⁻³, 10⁻³]`) is read unsure by both trims, never apart.
    /// That behaviour predates the unclamped read; this half guards
    /// [`window`] against reading an escalated trim as `Out`.
    #[test]
    fn arcs_crossing_at_unequal_radii_read_meeting() {
        use geom_core::Interval;
        type Arc = (f64, f64, f64, f64, f64);
        fn seg<T: Real>((x, y, r, t0, t1): Arc) -> MeetSegment<T> {
            MeetSegment::Arc {
                circle: geom::Circle::new(
                    geom::Frame::new(
                        Point3::new(T::from_f64(x), T::from_f64(y), T::zero()),
                        geom_core::Vec3::new(T::zero(), T::zero(), T::one()),
                        geom_core::Vec3::new(T::one(), T::zero(), T::zero()),
                    ),
                    geom_core::Size::fixture(T::from_f64(r)),
                ),
                t0: T::from_f64(t0),
                t1: T::from_f64(t1),
            }
        }
        fn read<T: geom::StoresFoot>(first: Arc, second: Arc, band: Band) -> &'static str {
            let n = geom_core::Vec3::new(T::zero(), T::zero(), T::one());
            match segments_meet(seg::<T>(first), seg::<T>(second), n, band) {
                EdgePair::Apart => "Apart",
                EdgePair::Meet => "Meet",
                EdgePair::Unsure(_) => "Unsure",
            }
        }
        let band = Band::linear(Tol::witness()).unwrap();
        let (start, sweep) = (0.986_377_959_232_007_9, 4.084_286_531_899_824);
        let first_big = (
            -106.677_448_867_187_27,
            59.130_528_391_886_16,
            62.755_865_313_469_435,
            start,
            start + sweep,
        );
        let (start, sweep) = (3.022_777_867_117_959_3, -3.855_885_774_703_99);
        let first_small = (
            -86.959_987_196_933_17,
            -0.447_322_568_277_620_46,
            1.284_420_198_932_770_8e-7,
            start + sweep,
            start,
        );
        let (start, sweep) = (5.633_354_791_777_812, -0.902_846_282_788_287_3);
        let second_big = (
            6.744_101_644_309_793,
            79.705_363_072_029_3,
            80.443_149_988_593_5,
            start + sweep,
            start,
        );
        let (start, sweep) = (2.274_954_781_868_850_7, 4.970_712_391_069_452);
        let second_small = (
            8.183_130_461_020_52,
            -0.750_331_493_417_868_4,
            0.031_696_690_544_870_94,
            start,
            start + sweep,
        );
        let mut wrong = Vec::new();
        for (name, big, small) in [
            ("r = 62.76 x 1.28e-7", first_big, first_small),
            ("r = 80.44 x 0.0317", second_big, second_small),
        ] {
            for (order, (p, q)) in [("", (big, small)), (", reversed", (small, big))] {
                for (scalar, got) in [
                    ("f64", read::<f64>(p, q, band)),
                    ("Interval", read::<Interval>(p, q, band)),
                ] {
                    if got != "Meet" {
                        wrong.push(format!("{scalar}: {name}{order}: read {got}"));
                    }
                }
            }
        }
        let poison = Point3::new(f64::NAN, f64::NAN, 0.0);
        if !matches!(
            meet_at(None, &[poison], seg(second_big), seg(second_small), band),
            EdgePair::Unsure(_)
        ) {
            wrong.push("f64: a NaN candidate is not read unsure".to_owned());
        }
        for (name, root) in [
            ("an empty", Interval::from_f64(-1.0).sqrt()),
            ("a partial", Interval::from_bounds(-1e-3, 1e-3).sqrt()),
        ] {
            let poison = Point3::new(root, root, Interval::zero());
            if !matches!(
                meet_at(None, &[poison], seg(second_big), seg(second_small), band),
                EdgePair::Unsure(_)
            ) {
                wrong.push(format!(
                    "Interval: {name} root's candidate is not read unsure"
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **A tangency's half-chord is read clamped**: two unit circles
    /// that stand apart by `ε/4`, externally tangent within the band,
    /// have a negative half-chord square. The tangent branch reads its
    /// root as zero, so every candidate is the touching point, and with
    /// both trims on the far sides of their circles the pair reads
    /// `Apart`, at `f64` and at `Interval`. Read unclamped, the root is
    /// the poison and the pair escalates.
    #[test]
    fn arcs_tangent_apart_in_the_band_read_apart_off_their_trims() {
        use geom_core::Interval;
        fn read<T: geom::StoresFoot>(
            band: Band,
        ) -> (Result<CirclePair, Indeterminate>, &'static str) {
            let gap = T::from_f64(Tol::witness().eps() / 4.0);
            let (c1, c2) = (
                Point3::new(T::zero(), T::zero(), T::zero()),
                Point3::new(T::from_f64(2.0) + gap, T::zero(), T::zero()),
            );
            let n = geom_core::Vec3::new(T::zero(), T::zero(), T::one());
            let arc = |center, from: f64, to: f64| MeetSegment::Arc {
                circle: geom::Circle::new(
                    geom::Frame::new(
                        center,
                        n,
                        geom_core::Vec3::new(T::one(), T::zero(), T::zero()),
                    ),
                    geom_core::Size::one(),
                ),
                t0: T::from_f64(from.to_radians()),
                t1: T::from_f64(to.to_radians()),
            };
            let pair = circle_pair(circles_of(c1, T::one(), c2, T::one()), band);
            let got = match segments_meet(arc(c1, 90.0, 270.0), arc(c2, -90.0, 90.0), n, band) {
                EdgePair::Apart => "Apart",
                EdgePair::Meet => "Meet",
                EdgePair::Unsure(_) => "Unsure",
            };
            (pair, got)
        }
        let band = Band::linear(Tol::witness()).unwrap();
        let mut wrong = Vec::new();
        for (scalar, (pair, got)) in [
            ("f64", read::<f64>(band)),
            ("Interval", read::<Interval>(band)),
        ] {
            if !matches!(pair, Ok(CirclePair::ExternallyTangent) | Err(_)) {
                wrong.push(format!(
                    "{scalar}: the pair is not in the tangency's band: {pair:?}"
                ));
            }
            if got != "Apart" {
                wrong.push(format!(
                    "{scalar}: the touching point lies off both trims, yet the pair read {got}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **A vertex in the band of an edge's LOCUS but definitely off
    /// its TRIM is clear** (review NEW-MAJOR): arm 2 decides the trim
    /// alongside the locus, and a vertex whose trim is definitely out
    /// draws nothing whatever the locus band says. Both examples put an
    /// outer notch vertex `3ε` off a ring edge's locus, in the band,
    /// and far from the edge itself:
    ///
    /// - a quarter-disc hole (centre `(5, 5)`, radius 1, its arc from
    ///   0° to 90°) above a notch at `(5, 4 − 3ε)` — on the arc's
    ///   CIRCLE at 270°, a metre from any point of the arc;
    /// - a square hole `[4, 6]²` beside a notch at `(8, 4 − 3ε)` — on
    ///   the infinite EXTENSION of the hole's bottom edge, two metres
    ///   past its end.
    #[test]
    fn a_vertex_in_a_locus_band_off_the_trim_is_clear() {
        let tol = Tol::witness();
        let e3 = 3.0 * tol.eps();
        let notch_below = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(4.0, 0.0, 0.0),
            Point3::new(5.0, 4.0 - e3, 0.0),
            Point3::new(6.0, 0.0, 0.0),
            Point3::new(10.0, 0.0, 0.0),
            Point3::new(10.0, 10.0, 0.0),
            Point3::new(0.0, 10.0, 0.0),
        ];
        let c = Point3::new(5.0, 5.0, 0.0);
        let (e, n) = (Point3::new(6.0, 5.0, 0.0), Point3::new(5.0, 6.0, 0.0));
        let (got, _) = words_with_arcs(&notch_below, &[c, e, n], &[(e, n, c)]);
        assert!(got.is_empty(), "[on the arc's circle] got {got:?}");
    }

    /// The second example of [`a_vertex_in_a_locus_band_off_the_trim_is_clear`]:
    /// a notch vertex `3ε` off the infinite extension of a square hole's
    /// bottom edge, two metres past the edge's end.
    #[test]
    fn a_vertex_in_a_line_locus_band_off_the_trim_is_clear() {
        let tol = Tol::witness();
        let e3 = 3.0 * tol.eps();
        let notch_right = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(10.0, 0.0, 0.0),
            Point3::new(10.0, 3.5, 0.0),
            Point3::new(8.0, 4.0 - e3, 0.0),
            Point3::new(10.0, 4.5, 0.0),
            Point3::new(10.0, 10.0, 0.0),
            Point3::new(0.0, 10.0, 0.0),
        ];
        let hole = vec![
            Point3::new(4.0, 4.0, 0.0),
            Point3::new(6.0, 4.0, 0.0),
            Point3::new(6.0, 6.0, 0.0),
            Point3::new(4.0, 6.0, 0.0),
        ];
        let (got, _) = words_with_arcs(&notch_right, &hole, &[]);
        assert!(got.is_empty(), "[on the edge's extension] got {got:?}");
    }

    /// **A near-full arc whose END faces a wall, clear of it, is not a
    /// meeting** — the MAJOR-1 shape on a 350° arc, where an angular
    /// window compresses arc length near an end by `sin(175°) ≈ 0.087`.
    /// The hole is a pac-man about `(5, 5)`, radius 1, its 10° mouth
    /// facing right between `A` (5°) and `B` (355°). An outer tongue
    /// reaches in from the wall `x = 10` below `A`: its bottom edge at
    /// `A.y − 50ε`, its tip `200ε` short of `A.x`, its top edge rising
    /// gently past `A`. The arc's circle crosses both tongue edges about
    /// `50ε` of arc length past `A`, inside the mouth; no ring or outer
    /// point comes within `30ε` of the other loop.
    #[test]
    fn a_near_full_arcs_end_facing_a_wall_is_clear() {
        let tol = Tol::witness();
        let eps = tol.eps();
        let c = Point3::new(5.0, 5.0, 0.0);
        let h = 5.0_f64.to_radians();
        let a = Point3::new(5.0 + h.cos(), 5.0 + h.sin(), 0.0);
        let b = Point3::new(5.0 + h.cos(), 5.0 - h.sin(), 0.0);
        let outer = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(10.0, 0.0, 0.0),
            Point3::new(10.0, a.y - 50.0 * eps, 0.0),
            Point3::new(a.x - 200.0 * eps, a.y - 50.0 * eps, 0.0),
            Point3::new(10.0, a.y + 0.01, 0.0),
            Point3::new(10.0, 10.0, 0.0),
            Point3::new(0.0, 10.0, 0.0),
        ];
        let (got, _) = words_with_sweeps(&outer, &[a, b, c], &[(a, b, c, true)]);
        assert!(got.is_empty(), "a clear pac-man drew {got:?}");
    }

    /// **M5 S10 acceptance row 1: tier 3 is the sense gate (check 6).**
    ///
    /// A face's outward normal is its surface's chart normal with
    /// `Face::sense` folded in, and by the interior-left rule its outer
    /// loop winds CCW about that outward normal. `sense` and the
    /// stored winding are therefore two encodings of ONE fact, and
    /// check 6 — the loop's Newell functional against the OUTWARD
    /// normal — is exactly the gate that they agree.
    /// [`Body::flipped_face_sense_for_tests`] inverts one bit and
    /// nothing else, producing a body that is inside-out at that face;
    /// tier 3 must refuse it, by name.
    ///
    /// The row also pins why check 6 carries this alone: the +V
    /// invariant (check 7) is computed from the same loop windings,
    /// which a lone sense flip does not touch, so both bodies meter
    /// the identical volume — bit for bit. Nothing else in the at-rest
    /// battery can see the defect.
    ///
    /// Bit-identity: the honest body's report is unchanged by the S10
    /// threading (`plane_every_face` states `sense: true` on each plane
    /// it grafts, so the multiply is `· +1`) — pinned here as
    /// "no `LoopRoleInverted` before the flip". The fixture is [`crate::test_support_fixtures::declined_cube`] with real planes
    /// grafted on; its twelve chords stay at the scaffolding door, so
    /// the honest report is the transience fence's, once per chord, and
    /// nothing else. (The all-green variant of this row, on the fully
    /// certified cube, lives in `tests/geometric_cube.rs`.)
    #[test]
    fn tier_three_refuses_a_hand_flipped_face_sense() {
        let mut cube = declined_cube::<f64>(Tol::witness()).body;
        plane_every_face(&mut cube, Tol::witness());
        let honest = validate_geometric(&cube, Tol::witness()).unwrap_err();
        crate::test_support_fixtures::assert_every_chord_named_by_the_fence(&cube, &honest);

        let (face, f) = cube.faces.iter().next().unwrap();
        let outer = f.outer;
        let flipped = cube
            .flipped_face_sense_for_tests(face, geom_core::Tol::witness())
            .unwrap();
        let errors = validate_geometric(&flipped, Tol::witness()).unwrap_err();
        assert!(
            errors.contains(&ValidationError::LoopRoleInverted {
                face,
                r#loop: outer,
            }),
            "check 6 must name the inverted face's outer loop; got {errors:?}"
        );

        // And why check 6 has to carry this alone: the +V invariant is
        // computed from the loop windings, which a lone sense flip does
        // not touch — the two bodies meter the SAME volume, so check 7
        // could not refuse the flipped one even if it ran.
        let volume = |b: &Body<f64>| {
            // Raw door: the measured body still carries construction scaffolding, or a loop flipped against its role, which tier 3 refuses (ScaffoldAtRest, LoopRoleInverted).
            crate::test_support::measure_unvalidated(
                b,
                Tol::witness(),
                crate::test_support::pinned_resolution(Tol::witness()),
            )
            .unwrap()
            .met()
            .expect("the pinned resolution is met")
            .volume
        };
        assert_eq!(
            volume(&cube).to_bits(),
            volume(&flipped).to_bits(),
            "check 7 is winding-derived and cannot see a lone sense flip"
        );
    }

    #[test]
    fn empty_body_passes_both_tiers_vacuously() {
        assert_eq!(validate(&Body::<f64>::new()), Ok(()));
        assert_eq!(validate_closed(&Body::<f64>::new()), Ok(()));
    }

    #[test]
    fn tier_two_rejects_the_skeletal_mvfs_state() {
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        assert_eq!(validate(&body), Ok(()), "tier 1 accepts the seed state");
        // The lone vertex has valence 0, not 1, and the dartless
        // empty-outer face is one component — the empty loop is the
        // single tier-2 defect.
        assert_eq!(
            validate_closed(&body),
            Err(vec![ValidationError::ScaffoldingEmptyLoop {
                loop_: seed.r#loop,
            }])
        );
    }

    #[test]
    fn tier_two_rejects_struts() {
        // The segment body: BOTH endpoints have valence 1 (vertex-arena
        // order).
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
        assert_eq!(validate(&body), Ok(()));
        assert_eq!(
            validate_closed(&body),
            Err(vec![
                ValidationError::ScaffoldingStrutVertex {
                    vertex: seed.vertex,
                },
                ValidationError::ScaffoldingStrutVertex { vertex: seg.vertex },
            ])
        );

        // A strut hanging off a CLOSED pillow: exactly the tip (the
        // base has valence 3).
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
        body.mef_chord(
            MefSite::Chords {
                he1: seg.he_plus,
                he2: seg.he_minus,
            },
            Tol::witness(),
        )
        .unwrap();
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
        assert_eq!(
            validate_closed(&body),
            Err(vec![ValidationError::ScaffoldingStrutVertex {
                vertex: strut.vertex,
            }])
        );
    }

    #[test]
    fn tier_two_rejects_planted_empty_rings() {
        // Pillow + strut + kemr: the strut edge dies, its tip becomes
        // an empty ring's lone vertex (valence 0 — no strut report),
        // and the ring keeps the shell connected. One defect.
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
        body.mef_chord(
            MefSite::Chords {
                he1: seg.he_plus,
                he2: seg.he_minus,
            },
            Tol::witness(),
        )
        .unwrap();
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
        let kill = body.kemr(strut.he_plus, strut.he_minus).unwrap();
        assert_eq!(validate(&body), Ok(()));
        assert_eq!(
            validate_closed(&body),
            Err(vec![ValidationError::ScaffoldingEmptyLoop {
                loop_: kill.ring,
            }])
        );
    }

    /// Pillow + a *detached digon* hanging on a promoted ring: plant an
    /// empty ring, grow it to a two-edge cycle (mev + mef), then
    /// `mfkrh` the ring into a face. The shell's surface is now TWO
    /// closed components (pillow; digon pair) with **no empty loops and
    /// no struts anywhere** — the PR 4 finding that made c = 1 its own
    /// tier-2 rule. Returns (body, shell).
    fn detached_digon_body() -> (Body<f64>, crate::entity::ShellKey) {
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
        body.mef_chord(
            MefSite::Chords {
                he1: seg.he_plus,
                he2: seg.he_minus,
            },
            Tol::witness(),
        )
        .unwrap();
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
        let kill = body.kemr(strut.he_plus, strut.he_minus).unwrap();
        let grow = body
            .mev_line(MevSite::Lone { r#loop: kill.ring }, p(3.0), Tol::witness())
            .unwrap();
        body.mef_chord(
            MefSite::Chords {
                he1: grow.he_plus,
                he2: grow.he_minus,
            },
            Tol::witness(),
        )
        .unwrap();
        body.mfkrh_plug(kill.ring, geom_brep::FaceSense::ALONG)
            .unwrap();
        (body, seed.shell)
    }

    #[test]
    fn tier_two_rejects_the_promoted_detached_ring() {
        let (body, shell) = detached_digon_body();
        // Tier 1 holds — both components are closed genus-0 pieces
        // (χ = 2 each) — and neither of tier 2's other bans has
        // anything to say. Only the connectivity rule fires.
        assert_eq!(validate(&body), Ok(()));
        assert_eq!(
            validate_closed(&body),
            Err(vec![ValidationError::ShellDisconnected {
                shell,
                components: 2,
            }])
        );
    }

    #[test]
    fn tier_two_report_order_is_the_documented_one() {
        // All three tier-2 defects at once: empty loops (loop-arena
        // order), then struts (vertex-arena order), then disconnection
        // (shell-arena order).
        let (mut body, shell) = detached_digon_body();
        // A strut off the pillow rim…
        let anchor = body
            .half_edges()
            .map(|(k, _)| k)
            .next()
            .expect("pillow has half-edges");
        let tail = body
            .mev_line(
                MevSite::Fan {
                    he1: anchor,
                    he2: anchor,
                },
                p(4.0),
                Tol::witness(),
            )
            .unwrap();
        // …and a planted empty ring next to it.
        let plant = body
            .mev_line(
                MevSite::Fan {
                    he1: anchor,
                    he2: anchor,
                },
                p(5.0),
                Tol::witness(),
            )
            .unwrap();
        let ring2 = body.kemr(plant.he_plus, plant.he_minus).unwrap();
        assert_eq!(validate(&body), Ok(()));
        assert_eq!(
            validate_closed(&body),
            Err(vec![
                ValidationError::ScaffoldingEmptyLoop { loop_: ring2.ring },
                ValidationError::ScaffoldingStrutVertex {
                    vertex: tail.vertex,
                },
                ValidationError::ShellDisconnected {
                    shell,
                    components: 2,
                },
            ])
        );
    }

    // ------------------------------------------------------------------
    // Fuzz wiring: seqgen drives random valid operator sequences, and
    // the validator is asserted IN THE TEST — not via the operators'
    // debug postconditions — so the whole harness is exercised in
    // release builds too.
    // ------------------------------------------------------------------

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 32,
            ..ProptestConfig::default()
        })]

        #[test]
        fn random_op_sequences_stay_tier1_valid_at_every_step(
            decisions in proptest::collection::vec(
                (any::<u32>(), any::<u32>()),
                1..40,
            )
        ) {
            let mut body = Body::<f64>::new();
            let mut counter = 0_u32;
            for (d1, d2) in decisions {
                let choice = seqgen::choose_op(&body, d1, d2, Tol::witness())
                    .expect("an op always applies");
                seqgen::apply(&mut body, choice, &mut counter, Tol::witness());
                prop_assert_eq!(validate(&body), Ok(()), "after {:?}", choice);
            }
        }

        #[test]
        fn random_sequences_then_teardown_validate_vacuously(
            decisions in proptest::collection::vec(
                (any::<u32>(), any::<u32>()),
                1..40,
            )
        ) {
            let mut body = Body::<f64>::new();
            let mut counter = 0_u32;
            for (d1, d2) in decisions {
                let choice = seqgen::choose_op(&body, d1, d2, Tol::witness())
                    .expect("an op always applies");
                seqgen::apply(&mut body, choice, &mut counter, Tol::witness());
            }
            seqgen::teardown(&mut body, Tol::witness());
            // The torn-down body is empty; both tiers hold vacuously.
            prop_assert_eq!(validate(&body), Ok(()));
            prop_assert_eq!(validate_closed(&body), Ok(()));
        }
    }

    // ------------------------------------------------------------------
    // Property tests: both fixture families validate cleanly at every
    // size, and clones stay independent (mutating the clone leaves the
    // original clean). Strategies are deterministic (proptest's seeded
    // RNG; no ambient state).
    // ------------------------------------------------------------------

    proptest! {
        #[test]
        fn ngon_pillows_validate_cleanly(n in 1usize..=8) {
            let t = ngon_pillow(n, Tol::witness());
            prop_assert_eq!(validate(&t.body), Ok(()));
            prop_assert_eq!(validate_closed(&t.body), Ok(()));
            prop_assert_eq!(t.body.vertices().count(), n);
            prop_assert_eq!(t.body.edges().count(), n);
            prop_assert_eq!(t.body.faces().count(), 2);
            // Clone independence, propertywise.
            let mut cloned = t.body.clone();
            prop_assert_eq!(validate(&cloned), Ok(()));
            cloned.add_point(anchor()); // now malformed (orphan point)
            prop_assert!(validate(&cloned).is_err());
            prop_assert_eq!(validate(&t.body), Ok(()));
        }

        #[test]
        fn prisms_validate_cleanly(n in 2usize..=8) {
            let t = raw_prism(n, Tol::witness());
            prop_assert_eq!(validate(&t.body), Ok(()));
            prop_assert_eq!(validate_closed(&t.body), Ok(()));
            prop_assert_eq!(t.body.vertices().count(), 2 * n);
            prop_assert_eq!(t.body.edges().count(), 3 * n);
            prop_assert_eq!(t.body.faces().count(), n + 2);
            prop_assert_eq!(t.body.half_edges().count(), 6 * n);
            // Every vertex has valence 3: its orbit closes over 3
            // half-edges (nontrivial orbits are the point of this
            // family).
            for (_, vertex) in t.body.vertices() {
                let orbit = t.body.vertex_orbit(vertex.emanating.unwrap()).unwrap();
                prop_assert_eq!(orbit.len(), 3);
            }
            // Clone independence.
            let mut cloned = t.body.clone();
            prop_assert_eq!(validate(&cloned), Ok(()));
            cloned.add_point(anchor());
            prop_assert!(validate(&cloned).is_err());
            prop_assert_eq!(validate(&t.body), Ok(()));
        }
    }

    /// A census decline says WHICH lane declined and why, so two
    /// declines with opposite recourses do not read as one refusal.
    ///
    /// The pair here is the sharpest one the chart-region doors have. A
    /// `TouchingBoundary` decline is a statement about the GEOMETRY —
    /// the trims touch, the area is not decidable at this ε — and a
    /// witness-cap decline (either cap) is a statement about the
    /// WORK: the interior-witness search stopped, on a pair whose
    /// overlap may be fat and perfectly decidable. The repairs are
    /// unrelated, and while the census flattened both onto its
    /// subject the two sentences were byte-identical.
    ///
    /// The falsifier is the inequality below: drop the cause from
    /// either push site in `census.rs` and the two messages coincide
    /// again.
    ///
    /// **Every quantity here is derived, none restated.** The cap
    /// figures come from [`crate::chart_region::WITNESS_SEGMENT_CAP`]
    /// and [`crate::chart_region::WITNESS_CELL_CAP`], so raising a cap
    /// moves this row with it instead of leaving it
    /// green over a state the guard can no longer reach; and each
    /// arm's reason is asserted as its classifier's own output rather
    /// than as a fragment this row believes the classifier emits.
    #[test]
    fn a_census_decline_names_the_lane_and_the_arm_that_declined() {
        let subject = CensusSubject::FacePair(FaceKey::default(), FaceKey::default());
        let says = |cause: CensusUnsupportedCause| {
            let msg = ValidationError::CensusUnsupported {
                subject,
                cause: cause.clone(),
            }
            .render(geom_brep::recourse::Reading::AtRest);
            // The lane's reason reaches the reader as the classifier
            // words it, with the one recourse that fits it — never the
            // cause's `Debug`, which is the S6 bug one variant over,
            // and never its library-caller sentence.
            let (why, recourse, _) = super::classify_census_cause(&cause);
            assert!(msg.ends_with(&format!("{why}. {recourse}")), "{msg}");
            assert!(!msg.contains(&format!("{cause:?}")), "{msg}");
            msg
        };

        let thin = says(CensusUnsupportedCause::ChartRegion(
            ChartRegionError::TouchingBoundary,
        ));
        // Each cap's state as its guard answers it, derived so it
        // moves when the cap moves. Both caps keep the one census
        // answer.
        use crate::chart_region::{WITNESS_CELL_CAP, WITNESS_SEGMENT_CAP};
        let not_run = says(CensusUnsupportedCause::ChartRegion(
            ChartRegionError::WitnessSegmentCapExceeded {
                segments: WITNESS_SEGMENT_CAP + 1,
            },
        ));
        let stopped = says(CensusUnsupportedCause::ChartRegion(
            ChartRegionError::WitnessCellCapExceeded {
                segments: WITNESS_SEGMENT_CAP,
                cells: WITNESS_CELL_CAP,
            },
        ));
        for capped in [&not_run, &stopped] {
            assert_ne!(&thin, capped);
            assert!(
                capped.contains("their boundaries cross too many times for the check to finish"),
                "{capped}"
            );
            assert!(!capped.contains("separate the geometry"), "{capped}");
        }
        assert!(
            thin.contains("the faces' edges touch at this tolerance"),
            "{thin}"
        );

        // The other two lanes compose from their own vocabularies.
        // The `what` is one of production's own, copied from
        // `boolean/contact_verify.rs`'s Rest-ladder arm rather than
        // invented, so a reader grepping the string finds the site
        // that emits it.
        let contact = says(CensusUnsupportedCause::ContactLane(
            ContactRefusal::NotCertifiable {
                what: geom_brep::carrier_eq::OUTSIDE_REST_INVENTORY,
                reach: crate::contact::ContactReach::NoLane,
            },
        ));
        // `NotCertifiable` carries NO recourse on purpose
        // (`contact.rs`): a declaration cannot move a configuration
        // inside the certifiable set, so the menu the census used to
        // append there was a false lead, and its absence is the fix
        // rather than a loss.
        assert!(!contact.contains("separate the geometry"), "{contact}");
        assert!(
            contact.contains("holds a record of one on its citation"),
            "a kind no reading covers says its record is held: {contact}"
        );
        // A reading that ran and did not decide refuses the body, and
        // says what each source of the record does about it.
        let unread = says(CensusUnsupportedCause::ContactLane(
            ContactRefusal::NotCertifiable {
                what: "a face of the face-face record has no extent to read",
                reach: crate::contact::ContactReach::Unread,
            },
        ));
        assert!(
            unread.contains("the kernel read this contact and could not decide it")
                && unread.contains("remove that declaration")
                && unread.contains("this is a kernel defect: report it"),
            "{unread}"
        );
        let unboundable = ValidationError::CensusUnsupported {
            subject: CensusSubject::Entity(EntityId::Face(FaceKey::default())),
            cause: CensusUnsupportedCause::FaceUnboundable,
        }
        .render(geom_brep::recourse::Reading::AtRest);
        assert!(
            unboundable.contains("a face has no corner to bound it by"),
            "{unboundable}"
        );
        assert!(
            contact.ends_with("There is no way through yet"),
            "a declaration cannot move a configuration into the certifiable set, so the \
             finding says plainly that nothing does yet: {contact}"
        );
        assert_ne!(contact, unboundable);
    }

    /// **Every decline the census can raise ends in the repair that
    /// fits its cause.**
    ///
    /// This arm once appended one blanket tail to all of them, naming
    /// the wrong repair for every cause it did not describe. The
    /// repair is now chosen per cause by the classifier, and this row
    /// holds three of them to theirs.
    ///
    /// [`ContactRefusal::NotCertifiable`] gets no repair to make —
    /// `contact.rs` ratified that the declare-or-move menu is a false
    /// lead there, since a declaration cannot move a configuration into
    /// the certifiable set — so the finding says plainly that there is
    /// no way through yet, as the refusal standard asks of a dead end.
    #[test]
    fn no_census_decline_renders_without_a_repair_to_make() {
        let what = geom_brep::carrier_eq::OUTSIDE_REST_INVENTORY;
        // The chart lane's own row proves all thirteen of its arms
        // (`chart_region::tests::every_chart_region_arm_names_a_recourse`);
        // what this one adds is that the census's wrapper does not
        // swallow it, and that the other two causes are covered too.
        let chart = ValidationError::CensusUnsupported {
            subject: CensusSubject::FacePair(FaceKey::default(), FaceKey::default()),
            cause: CensusUnsupportedCause::ChartRegion(ChartRegionError::TouchingBoundary),
        }
        .render(geom_brep::recourse::Reading::AtRest);
        assert!(
            chart.ends_with("Recourse: move the edges clearly apart or clearly across each other"),
            "{chart}"
        );
        let unboundable = ValidationError::CensusUnsupported {
            subject: CensusSubject::Entity(EntityId::Face(FaceKey::default())),
            cause: CensusUnsupportedCause::FaceUnboundable,
        }
        .render(geom_brep::recourse::Reading::AtRest);
        assert!(
            unboundable.ends_with("this is a kernel defect or a damaged file; report it"),
            "{unboundable}"
        );
        let contact = ValidationError::CensusUnsupported {
            subject: CensusSubject::Entity(EntityId::Edge(EdgeKey::default())),
            cause: CensusUnsupportedCause::ContactLane(ContactRefusal::NotCertifiable {
                what,
                reach: crate::contact::ContactReach::NoLane,
            }),
        }
        .render(geom_brep::recourse::Reading::AtRest);
        assert!(
            contact.ends_with("There is no way through yet"),
            "{contact}"
        );
    }

    /// S6 (two-tolerance, D4 ¶1 addendum): the census pair —
    /// exactly-touching (`UnrecordedContact`) and in-band
    /// (`CensusEscalated`) — is one user situation, both arms carrying
    /// the shared recourse fragment. Also the regression net for the
    /// S6 `{:?}` bug: `CensusEscalated` used Debug formatting on its
    /// cause, which dropped the recourse sentence entirely.
    #[test]
    fn census_pair_carries_the_shared_recourse() {
        use crate::entity::VertexKey;

        let contact = ValidationError::UnrecordedContact {
            contact: CensusContact::VertexVertex {
                a: VertexKey::default(),
                b: VertexKey::default(),
            },
            // An INVENTED witness, not one this test sampled: no
            // census ran here, and `census::witness` renders an f64
            // triple as `(0.0, 0.0, 0.0)`. The arm treats the field as
            // opaque, so any triple-shaped string exercises it.
            witness: "(0e0, 0e0, 0e0)".to_string(),
            margin: Some(geom_core::MarginDiag::value(0.0)),
        };
        let msg = contact.render(geom_brep::recourse::Reading::AtRest);
        // The CONTACT tier carries the two-arm menu (SELECT-DESIGN
        // §3d, ratified): declare the named class / move the geometry.
        // The three-arm decidability sentence must not leak in — its
        // "lower the tolerance" arm cannot supply missing intent.
        assert_eq!(
            msg.matches(crate::contact::CONTACT_RECOURSE).count(),
            1,
            "{msg}"
        );
        assert!(!msg.contains("lower the tolerance"), "{msg}");

        let escalated = ValidationError::CensusEscalated {
            cause: Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: Some("pm_census_vv_gap"),
                terminal_sliver: false,
            },
        };
        let msg = escalated.render(geom_brep::recourse::Reading::AtRest);
        assert_eq!(
            msg.matches(geom_core::COINCIDENCE_RECOURSE).count(),
            1,
            "{msg}"
        );
        // Debug leakage (the `{:?}` bug) would print the enum shape,
        // not the carrier sentence.
        assert!(!msg.contains("MarginDiag"), "{msg}");
        assert!(!msg.contains("Value("), "{msg}");
    }

    /// **A horn at an arc past a half turn reads a reflex corner, a row
    /// at today's outcome, which is false** (the review's probe of the
    /// departure unit; carried by
    /// `work/oneround/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`).
    /// A square lamina less a circular segment: the segment's arc, radius 1
    /// and 270° of sweep, arrives at `P` on the square's bottom side tangent
    /// to it but for a turn `θ = −5.5ε`, dipping across the side's line.
    /// The face's corner at `P` is the thin horn between the side and the
    /// arc. The arc's reach from `P` is 2 (its diametral point), so the
    /// tilt levered there, `11ε`, is past the band's escalation, and the
    /// star reads the corner reflex (four bounds, a divider in each face).
    /// It is not: the arc stands below the line only for arc length under
    /// `2|θ|`, by at most `θ²/2`, and above it, by up to 2, past that; the
    /// point the lever is read at stands 2 off on the other side. The
    /// merge base, levered at the arc's extent from below (about 1.71 at
    /// 270°), leaves this `θ` in band and refuses; main serves the same
    /// false reflex from `θ = 5.9ε` on.
    mod a_horn_past_a_half_turn {
        use super::*;

        fn horn(theta: f64, phi: f64, tol: Tol) -> (Body<f64>, VertexKey) {
            let p = Point3::new(0.0, 0.0, 0.0);
            let c = Point3::new(-theta.sin(), theta.cos(), 0.0);
            let ang = (-90.0_f64 + phi).to_radians() + theta;
            let q = Point3::new(c.x + ang.cos(), c.y + ang.sin(), 0.0);
            let poly = [
                p,
                Point3::new(3.0, 0.0, 0.0),
                Point3::new(3.0, 3.0, 0.0),
                Point3::new(-3.0, 3.0, 0.0),
                Point3::new(-3.0, 0.0, 0.0),
                Point3::new(-0.5, 0.25, 0.0),
                q,
            ];
            let mut body = Body::<f64>::new();
            let seed = body.mvfs(poly[0], geom_brep::FaceSense::ALONG).unwrap();
            let e0 = body
                .mev_line(
                    MevSite::Lone {
                        r#loop: seed.r#loop,
                    },
                    poly[1],
                    tol,
                )
                .unwrap();
            let mut prev = e0;
            let mut vs = vec![seed.vertex, e0.vertex];
            for x in &poly[2..] {
                prev = body
                    .mev_line(
                        MevSite::Fan {
                            he1: prev.he_minus,
                            he2: prev.he_minus,
                        },
                        *x,
                        tol,
                    )
                    .unwrap();
                vs.push(prev.vertex);
            }
            let (vlast, vprev) = (vs[vs.len() - 1], vs[vs.len() - 2]);
            let he_close = body.find_half_edge(seed.face, vlast, vprev).unwrap();
            let closing = body
                .mef_chord(
                    MefSite::Chords {
                        he1: he_close,
                        he2: e0.he_plus,
                    },
                    tol,
                )
                .unwrap();
            let (vp, vq) = (vs[0], vs[5]);
            let keep = body.get_vertex(vp).unwrap().point;
            let gone = body.get_vertex(vq).unwrap().point;
            body.vertices.get_mut(vq).unwrap().point = keep;
            body.points.remove(gone);
            plane_every_face(&mut body, tol);
            let edges: Vec<EdgeKey> = body.edges.iter().map(|(k, _)| k).collect();
            for e in edges {
                if e == closing.edge {
                    recarry_as_sweep(&mut body, e, c, true, tol);
                } else {
                    recarry_line(&mut body, e, tol);
                }
            }
            (body, vp)
        }

        #[test]
        fn a_horn_dipping_past_a_half_turn_reads_reflex_which_is_false() {
            let tol = Tol::witness();
            let band = Band::linear(tol).unwrap();
            let (body, vp) = horn(-5.5 * tol.eps(), 270.0, tol);
            let star =
                crate::star::Star::walk(&body, vp, &crate::sector_shape::SlitTips::of(&body), band)
                    .expect("today: the star is read");
            assert_eq!(
                star.bounds.len(),
                4,
                "today: reflex, a divider in each face (false: the horn is thin)"
            );
        }
    }

    /// **Tier 3's pinch corners on two curved sides, as the merge base
    /// reads them** (the review's probes of the departure unit): a planar
    /// lamina whose one loop passes the point `P = (0, 0)` twice, once between a line and a
    /// conic arc `E` (corner A: `E` leaving along `+x`, the line `x = 0`
    /// arriving, the face above `E`), once along a circle through `P`
    /// tangent to the x axis there (corner B, the face below the circle).
    mod pinched_curves {
        use super::*;

        /// The lamina. `arc_e` re-carries the edge `P → Q_E`; `c_center` is
        /// the centre of the circle the two edges through `P` (`Q_C → P`,
        /// `P → Q_C'`) are arcs of. `qe`, `qc`: the far ends' heights at
        /// `x = ±5`.
        pub(super) fn pinched(
            xf: f64,
            qe: f64,
            qc: (f64, f64),
            c_center: Point3<f64>,
            arc_e: impl Fn(&mut Body<f64>, EdgeKey, Tol),
            tol: Tol,
        ) -> Body<f64> {
            let p = Point3::new(0.0, 0.0, 0.0);
            let stand_in = Point3::new(0.0, -2.5, 0.0);
            let poly = [
                p,
                Point3::new(xf, qe, 0.0),
                Point3::new(xf, qc.0, 0.0),
                stand_in,
                Point3::new(-xf, qc.1, 0.0),
                Point3::new(-xf, -3.0, 0.0),
                Point3::new(xf + 1.0, -3.0, 0.0),
                Point3::new(xf + 1.0, 1.5, 0.0),
                Point3::new(0.0, 1.5, 0.0),
            ];
            let mut body = Body::<f64>::new();
            let seed = body.mvfs(poly[0], geom_brep::FaceSense::ALONG).unwrap();
            let e0 = body
                .mev_line(
                    MevSite::Lone {
                        r#loop: seed.r#loop,
                    },
                    poly[1],
                    tol,
                )
                .unwrap();
            let mut prev = e0;
            let mut vs = vec![seed.vertex, e0.vertex];
            for q in &poly[2..] {
                prev = body
                    .mev_line(
                        MevSite::Fan {
                            he1: prev.he_minus,
                            he2: prev.he_minus,
                        },
                        *q,
                        tol,
                    )
                    .unwrap();
                vs.push(prev.vertex);
            }
            let (vlast, vprev) = (vs[vs.len() - 1], vs[vs.len() - 2]);
            let he_close = body.find_half_edge(seed.face, vlast, vprev).unwrap();
            body.mef_chord(
                MefSite::Chords {
                    he1: he_close,
                    he2: e0.he_plus,
                },
                tol,
            )
            .unwrap();
            // The second pass's vertex onto P's point key.
            let (vp, vq) = (vs[0], vs[3]);
            let keep = body.get_vertex(vp).unwrap().point;
            let gone = body.get_vertex(vq).unwrap().point;
            body.vertices.get_mut(vq).unwrap().point = keep;
            body.points.remove(gone);
            plane_every_face(&mut body, tol);
            let edges: Vec<EdgeKey> = body.edges.iter().map(|(k, _)| k).collect();
            for e in edges {
                let he = body.get_edge(e).unwrap().he_plus;
                let (s, t) = edge_endpoints(&body, he).unwrap();
                let at_p = |q: Point3<f64>| q.distance(p) < 1e-12;
                let far = if at_p(s) { t } else { s };
                if (at_p(s) || at_p(t)) && (far.x.abs() - xf).abs() < 1e-12 {
                    if far.x > 0.0 && far.y == qe {
                        arc_e(&mut body, e, tol);
                    } else {
                        recarry_as_arc(&mut body, e, c_center, tol);
                    }
                } else {
                    recarry_line(&mut body, e, tol);
                }
            }
            body
        }

        /// Re-carries `edge` as the short arc between its ends of the
        /// ellipse about `center` with semi-axes `a` along x, `b` along y.
        fn recarry_ellipse(
            body: &mut Body<f64>,
            edge: EdgeKey,
            center: Point3<f64>,
            (a, b): (f64, f64),
            tol: Tol,
        ) {
            let stored = body.get_edge(edge).unwrap().clone();
            let (start, end) = edge_endpoints(body, stored.he_plus).unwrap();
            let u_ref = geom_core::Vec3::new(1.0, 0.0, 0.0);
            let (axis, t0, t1) = [1.0, -1.0]
                .into_iter()
                .find_map(|z| {
                    let axis = geom_core::Vec3::new(0.0, 0.0, z);
                    let v_ref = axis.cross(u_ref);
                    let angle = |q: Point3<f64>| {
                        let w = q - center;
                        (w.dot(v_ref) / b).atan2(w.dot(u_ref) / a)
                    };
                    let t0 = angle(start);
                    let t1 = t0 + (angle(end) - t0).rem_euclid(std::f64::consts::TAU);
                    (t1 - t0 < std::f64::consts::PI).then_some((axis, t0, t1))
                })
                .unwrap();
            let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(center, axis, u_ref),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            ));
            let he = stored.he_plus;
            let face = body
                .get_loop(body.get_half_edge(he).unwrap().parent_loop)
                .unwrap()
                .face;
            let surface = body.get_face(face).unwrap().surface;
            let spec = geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart(surface),
                carrier,
                param_start: t0,
                param_end: t1,
            };
            let surfaces = |key| body.resolve_surface(key);
            let curve = geom_brep::EdgeCurve::certify(
                spec,
                start,
                end,
                surfaces,
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                Band::linear(tol).unwrap(),
                geom_brep::NurbsLane::certified(),
            )
            .expect("the ellipse arc certifies");
            *body.curves.get_mut(stored.curve).unwrap() = CurveGeom::Certified(curve);
        }

        fn pinch_words(body: &Body<f64>, tol: Tol) -> Vec<String> {
            check_9_words(body, tol)
                .into_iter()
                .map(|e| match e {
                    ValidationError::PinchCornerCrossed { .. } => "PinchCornerCrossed".to_string(),
                    ValidationError::PinchCornerEscalated { source, .. } => {
                        format!("PinchCornerEscalated({:?})", source.predicate)
                    }
                    other => format!("{other:?}"),
                })
                .collect()
        }

        /// **Second order (the parting).** `E` is the ellipse of semi-axes
        /// 10 (along x) and 1 from the end of its minor axis: curvature
        /// 0.01 at `P`, height `1 − √(1 − x²/100)` over the tangent. The
        /// circle has curvature `0.01 + δ`, `δ = 1e-8`: height
        /// `r − √(r² − x²)`. The circle stands above the ellipse (inside
        /// corner A) only for `x < 0.02`, by at most ~5e-13; past it the
        /// ellipse rises away, 9.0e-3 above the circle at `x = 5`: the
        /// circle is OUTSIDE corner A over the part where both run, and
        /// the face is a valid pinch to any band above 1e-12.
        ///
        /// The merge base reads it a valid pinch (first order only: the
        /// circle leaves along `E`'s tangent, not inside); the cut's
        /// corner reading, one order down, would read the osculating
        /// circles' parting `Δκ·l²/2` and call it crossed.
        #[test]
        fn an_osculating_circle_along_an_ellipse_is_a_valid_pinch() {
            let tol = Tol::witness();
            let delta = 1e-8_f64;
            let r = 1.0 / (0.01 + delta);
            let h_e = |x: f64| 1.0 - (1.0 - x * x / 100.0).sqrt();
            let h_c = |x: f64| r - (r * r - x * x).sqrt();
            // What is true: the circle's greatest height over the ellipse.
            let mut worst = 0.0_f64;
            for k in 1..=20_000 {
                let x = 5.0 * f64::from(k) / 20_000.0;
                worst = worst.max(h_c(x) - h_e(x));
            }
            let body = pinched(
                5.0,
                h_e(5.0),
                (h_c(5.0), h_c(5.0)),
                Point3::new(0.0, r, 0.0),
                |b, e, tol| recarry_ellipse(b, e, Point3::new(0.0, 1.0, 0.0), (10.0, 1.0), tol),
                tol,
            );
            let words = pinch_words(&body, tol);
            // The control: the same face with the circle's curvature below
            // the ellipse's by the same δ.
            let r2 = 1.0 / (0.01 - delta);
            let h_c2 = |x: f64| r2 - (r2 * r2 - x * x).sqrt();
            let control = pinched(
                5.0,
                h_e(5.0),
                (h_c2(5.0), h_c2(5.0)),
                Point3::new(0.0, r2, 0.0),
                |b, e, tol| recarry_ellipse(b, e, Point3::new(0.0, 1.0, 0.0), (10.0, 1.0), tol),
                tol,
            );
            assert!(
                worst < 1e-12,
                "the circle never stands a band inside the corner"
            );
            assert_eq!(words, Vec::<String>::new(), "a valid pinch");
            assert_eq!(
                pinch_words(&control, tol),
                Vec::<String>::new(),
                "the control"
            );
        }

        /// **First order (C7).** `E` is an arc of the circle of radius 2
        /// about `(0, −2)`, bending DOWN from `P` (curvature 0.5); the
        /// other circle (radius 1, curvature 1, also bending down) leaves
        /// `P` tilted `θ = 1e-6` (at ε = 1e-9) ABOVE `E`'s tangent on the
        /// `+x` side. It stands above `E` (inside corner A) only for
        /// `s < 2θ/Δκ = 4e-6`, by at most `θ²/(2Δκ) = 1e-12`; past that it
        /// is below `E`, by 0.19 at `x = 1`.
        ///
        /// A row at today's outcome, which is false: read crossed on the
        /// merge base and here alike, the first-order tilt between the two
        /// tangents levered at the side's reach definite, though the arcs
        /// part the other way past `4θ`
        /// (`work/oneround/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`).
        #[test]
        fn a_tilt_between_two_curved_sides_reads_crossed() {
            let tol = Tol::witness();
            // `1e-6` at ε = 1e-9, scaled as `ε^(2/3)`, so at every ε the
            // tilt over the reach stays past the band and the stand-off
            // inside the corner, `θ²`, inside it.
            let theta = 1e-6_f64 * (tol.eps() / 1e-9).powf(2.0 / 3.0);
            // E: y = −2 + √(4 − x²). The other circle: centre
            // (sin θ, −cos θ), radius 1, through P with tangent (cos θ, sin θ).
            let c = Point3::new(theta.sin(), -theta.cos(), 0.0);
            let h_e = |x: f64| -2.0 + (4.0 - x * x).sqrt();
            let h_c = |x: f64| c.y + (1.0 - (x - c.x) * (x - c.x)).sqrt();
            let mut worst = 0.0_f64;
            for k in 1..=20_000 {
                let x = 0.9 * f64::from(k) / 20_000.0;
                worst = worst.max(h_c(x) - h_e(x));
                let x = 10.0 * theta * f64::from(k) / 20_000.0;
                worst = worst.max(h_c(x) - h_e(x));
            }
            let body = pinched(
                0.9,
                h_e(0.9),
                (h_c(0.9), h_c(-0.9)),
                c,
                |b, e, tol| recarry_as_arc(b, e, Point3::new(0.0, -2.0, 0.0), tol),
                tol,
            );
            let words = pinch_words(&body, tol);
            assert!(
                worst < tol.eps(),
                "the circle never stands a band inside the corner"
            );
            assert_eq!(
                words,
                vec![
                    "PinchCornerCrossed".to_string(),
                    "PinchCornerCrossed".to_string()
                ],
                "read crossed, as on the merge base"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod review_census_display_keys {
    /// **A census payload's keys ride in its `Debug`, never in its
    /// `Display`.** The `Display` is the sentence a person at the
    /// viewer reads, where an arena key is developer detail (the
    /// refusal standard); the typed payload — its `Debug`, and the
    /// fields a caller resolves against — carries every key. Both
    /// halves are held here, over every payload variant the samples
    /// render, so a rewording that put a key back on screen reds, and
    /// so does one that lost a key from the payload.
    ///
    /// Multiplicity, not containment, for the `Debug` half: the
    /// same-type pairs (`a`/`b`) are built from ONE key, so a payload
    /// that dropped either half would still contain it once.
    #[test]
    fn census_payload_keys_ride_in_debug_and_not_on_screen() {
        let samples = crate::test_support_samples::validation_error_samples();
        let mut checked = 0;
        for (label, e) in &samples {
            let keys_in_debug = format!("{e:?}").matches("Key(").count();
            match e {
                super::ValidationError::UnrecordedContact { contact, .. } => {
                    assert!(!contact.to_string().contains("Key("), "{label}: {contact}");
                    // Every contact names two entities.
                    assert!(keys_in_debug >= 2, "{label}: {e:?}");
                    checked += 1;
                }
                super::ValidationError::StaleContactDeclaration { declaration } => {
                    assert!(
                        !declaration.to_string().contains("Key("),
                        "{label}: {declaration}"
                    );
                    assert_eq!(keys_in_debug, 2, "{label}: {e:?}");
                    checked += 1;
                }
                _ => {}
            }
        }
        assert_eq!(
            checked, 15,
            "every CensusContact and StaleDeclaration sample"
        );
    }
}

/// **Check 1's offset-fit door, as the pass takes it** — the rows that
/// say what each of its two answers costs.
///
/// The battery is called directly because these rows are about the
/// PARAMETER: the public doors read the scalar's own seam
/// (`crate::AtRestPolicy::offset_fit_lane`), and a row that could only reach the
/// door the seam hands it could not tell an absent door from a scalar
/// that has none.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod offset_fit_door_rows {
    use geom_brep::OffsetFitLane;
    use geom_core::{Band, Tol};

    use super::{PlusVCheck, ValidationError, tier3_local_checks_marked};
    use crate::entity::FaceKey;
    use crate::fixtures::approx_faced_body;

    /// The battery over the one-`Approx`-face seed body, with whatever
    /// door the caller names.
    // bounds: at-rest — 2026-09-02, the certified at-rest validator: a test helper at its door's
    // bound
    fn check1<T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy>(
        door: Option<impl geom_brep::OffsetFitLaneOf<T>>,
    ) -> (Vec<ValidationError>, FaceKey) {
        let tol = Tol::witness();
        let (body, face) = approx_faced_body::<T>();
        let mut marks = slotmap::SecondaryMap::new();
        let (errors, _) = tier3_local_checks_marked(
            &body,
            &mut marks,
            &mut crate::Tier3Facts::default(),
            &mut crate::rest_facts::Coincidences::default(),
            tol,
            PlusVCheck::NotMade,
            door,
        );
        (errors, face)
    }

    /// **No door: the face is REPORTED, not skipped**, naming the face
    /// and the scalar the check ran at — here `f64`, the door's own
    /// scalar, handed none.
    #[test]
    fn no_door_refuses_the_approx_face_by_name() {
        let (errors, face) = check1::<f64>(None::<geom_core::NoLane>);
        assert!(
            errors.iter().any(|e| matches!(
                e,
                ValidationError::ApproxLaneUnsupported { face: f, scalar: "f64" } if *f == face
            )),
            "check 1 must report the face it could not re-derive: {errors:?}"
        );
    }

    /// **The `f64` door: the same face passes check 1**, and the
    /// certificate arm never fires — the door re-derives the claim the
    /// mint made, on the surface the mint made it about.
    #[test]
    fn the_f64_door_re_derives_the_approx_face() {
        let (errors, _) = check1::<f64>(Some(OffsetFitLane::fit()));
        assert!(
            !errors
                .iter()
                .any(|e| matches!(e, ValidationError::ApproxLaneUnsupported { .. })),
            "the `f64` door is present, so the absence arm may not fire: {errors:?}"
        );
        assert!(
            !errors
                .iter()
                .any(|e| matches!(e, ValidationError::ApproxCertification { .. })),
            "the surface was minted at this tolerance, so its re-derivation must hold: {errors:?}"
        );
    }

    /// **A refusing scalar reaches the same arm through its own seam.**
    /// The subject is the `f64` mint's surface lifted verbatim, which is
    /// the point: an `ApproxSurface<T>` is representable here, so the
    /// face arrives and the absence is about the DERIVATION.
    #[cfg(feature = "probe")]
    #[test]
    fn the_probe_seam_reaches_the_same_refusal() {
        let (errors, face) = check1::<geom_core::Probe>(
            <geom_core::Probe as crate::props::AtRestPolicy>::offset_fit_lane(),
        );
        assert!(
            errors.iter().any(|e| matches!(
                e,
                ValidationError::ApproxLaneUnsupported { face: f, scalar: "telemetry probe" }
                    if *f == face
            )),
            "the probe scalar has no fit, so its face must report the absence, naming the \
             probe: {errors:?}"
        );
    }

    /// **The seam is what the passes actually read.** The rows above
    /// name the door by hand; this one takes [`tier3_local_checks`],
    /// which reads `T::offset_fit_lane()` — so an `f64` arm that stopped
    /// answering would refuse every `Approx` face in production, and
    /// this is the row that says so.
    #[test]
    fn the_f64_seam_is_what_check_1_reads() {
        let tol = Tol::witness();
        let (body, face) = approx_faced_body::<f64>();
        let (errors, _) =
            super::tier3_local_checks(&body, tol, Some(crate::props::QuadLane::certified()));
        assert!(
            !errors.iter().any(
                |e| matches!(e, ValidationError::ApproxLaneUnsupported { face: f, .. } if *f == face)
            ),
            "the `f64` seam answers the door, so check 1 must re-derive rather than refuse: \
             {errors:?}"
        );
    }

    /// A scalar with no offset fit: its seam answers `None`. One row
    /// per scalar.
    fn no_door<T: crate::props::AtRestPolicy>(named: &str) {
        assert!(
            T::offset_fit_lane().is_none(),
            "{named} has no offset fit, so its seam must answer `None`"
        );
    }

    /// **The seam's roster**: `f64` answers the door, and the tiers
    /// over it do not. A scalar that gained one silently would pass
    /// every green corpus and only these rows.
    #[test]
    fn only_f64_answers_the_seam() {
        assert!(
            <f64 as crate::props::AtRestPolicy>::offset_fit_lane().is_some(),
            "the `f64` fit is the door's one constructor"
        );
        no_door::<geom_core::Sym<f64>>("the symbolic tier over `f64`");
        no_door::<geom_core::Dual<f64>>("the dual tier over `f64`");
    }

    /// The recording scalar is `f64` with a sink attached everywhere
    /// else, and it still has no fit: the fit is written at `f64` the
    /// TYPE, not at "whatever behaves like `f64`".
    #[cfg(feature = "probe")]
    #[test]
    fn the_probe_has_no_door() {
        no_door::<geom_core::Probe>("the telemetry probe");
    }

    /// The certifying interval scalar certifies plenty and still has no
    /// fit — the arm that makes the two absences distinguishable.
    #[test]
    fn the_interval_scalar_has_no_door() {
        no_door::<geom_core::interval::Interval>("the interval scalar");
    }

    /// **The door IS the free function**, limb for limb, bit for bit —
    /// the assertion that the bodies moved rather than being rewritten.
    ///
    /// **What this row does NOT see**: a door re-pointed at the
    /// neighbouring `_at` instrument. The certificate's limbs are
    /// MEASUREMENTS of the pair in front of them and do not move with
    /// the target; the target only classifies, which is the invariant
    /// `ApproxCertification`'s own doc asserts. What sees that is the
    /// wiring row beside the door
    /// (`geom_brep::offset_fit_lane`'s `wiring_rows`, which compares
    /// the stored function pointer) and the `_at` census
    /// (`tests/shell_tolerance_chain.rs`, which reds on a door in that
    /// file reaching any numeric-target routine but the remap's).
    /// What this row holds is that the body behind the door is the
    /// same derivation the free function runs.
    #[test]
    fn the_door_is_the_offset_fit_module_bit_for_bit() {
        let tol = Tol::witness();
        let approx = crate::fixtures::bowed_offset_approx::<f64>();
        let door = OffsetFitLane::fit()
            .recertify(&approx, tol)
            .expect("the surface re-certifies at the tolerance it was minted at");
        let free = geom_brep::recertify_approx(&approx, tol)
            .expect("the free function agrees that it re-certifies");
        crate::fixtures::assert_certificates_agree("check 1's recertify door", &door, &free);
    }

    /// The checks window renders every meter refusal whole at rest: a
    /// lead that says what the verdict decided ("may" on a zero
    /// verdict, which is band-decided), and the ending the meter's own
    /// decision gives that verdict, the table the fit's message reads
    /// too — the lever always; the conditional tighten, valued, on a
    /// band-decided arm with a positive margin; the report clause on a
    /// zero floor; the lever alone on a sign-certain arm and on a
    /// straddling margin; and a poisoned margin keeps the lever.
    #[test]
    fn a_meter_refusal_renders_whole_at_rest() {
        use geom_brep::OffsetFitError;
        use geom_brep::offset_meters::{Meter, MeterError};
        use geom_brep::recourse::{Classified, Refused};
        use geom_core::{Indeterminate, MarginDiag};
        const LEAD: &str = "a face's fitted offset surface no longer certifies against the surface it approximates";
        const SPLIT: &str = "Recourse: split the face clear of any pole, cusp or pinch";
        const DISTANCE: &str =
            "Recourse: use an offset distance of smaller magnitude, or offset to the other side";
        let band = Band::new(1e-9, 1e-8).unwrap();
        let zero = |m| {
            Refused::Zero(Classified {
                margin: MarginDiag::value(m),
                band,
            })
        };
        let says = |error| {
            ValidationError::ApproxCertification {
                face: FaceKey::default(),
                error: OffsetFitError::Meter(error),
            }
            .render(geom_brep::recourse::Reading::AtRest)
        };
        let escalated = |meter: Meter, margin| MeterError::Escalated {
            meter,
            source: Indeterminate {
                margin,
                band,
                predicate: Some(meter.predicate()),
                terminal_sliver: false,
            },
        };
        let close = "whether this face can be offset is undecided";
        let wide = MarginDiag::enclosure(-2.0e-9, 4.0e-9);
        let rows = [
            (
                says(escalated(Meter::NormalFloor, MarginDiag::value(5.0e-9))),
                format!(
                    "{LEAD}: {close}. {SPLIT}, or, if this thinness is intended, tighten the \
                     tolerance below 5e-10 m"
                ),
            ),
            (
                says(escalated(Meter::CurvatureHeadroom, wide)),
                format!("{LEAD}: {close}. {DISTANCE}"),
            ),
            (
                says(escalated(Meter::NormalFloor, MarginDiag::INVALID)),
                format!(
                    "{LEAD}: {close}. {SPLIT}; an unreadable margin may indicate a kernel or \
                     file defect worth reporting"
                ),
            ),
            (
                says(MeterError::NormalFloor {
                    floor: 1.0e-9,
                    speed_lever: 2.0,
                    verdict: zero(5.0e-10),
                }),
                format!(
                    "{LEAD}: the face's surface normal may degenerate, so it may have no offset. \
                     {SPLIT}, or, if this thinness is intended, tighten the tolerance below \
                     5e-11 m"
                ),
            ),
            (
                says(MeterError::NormalFloor {
                    floor: 0.0,
                    speed_lever: 2.0,
                    verdict: zero(0.0),
                }),
                format!(
                    "{LEAD}: the face's surface normal may degenerate, so it may have no offset. \
                     {SPLIT}; if it has none, this may indicate a kernel bug worth reporting"
                ),
            ),
            (
                says(MeterError::CurvatureHeadroom {
                    reach: 0.5,
                    kappa: (2.0, 0.5),
                    verdict: zero(5.0e-10),
                }),
                format!(
                    "{LEAD}: the offset may fold over itself on this face. {DISTANCE}, or, if \
                     this clearance is intended, tighten the tolerance below 5e-11 m"
                ),
            ),
            (
                says(MeterError::CurvatureHeadroom {
                    reach: 0.5,
                    kappa: (2.0, 0.5),
                    verdict: Refused::Negative {
                        margin: geom_core::MarginDiag::value(-0.1),
                    },
                }),
                format!("{LEAD}: the offset folds over itself on this face. {DISTANCE}"),
            ),
        ];
        for (msg, want) in rows {
            assert_eq!(msg, want);
        }
    }

    /// The checks window ends each refinement refusal in its routed
    /// sentence: a loop still improving when its sample cap ran out
    /// names splitting the face and no loosening at all, and a
    /// loop that stopped improving names loosening as the last resort,
    /// whole, with nothing after it.
    #[test]
    fn a_refinement_refusal_ends_in_its_routed_sentence() {
        use geom_brep::{BestBound, OffsetFitError};
        let best = BestBound {
            bound: 1.5e-9,
            grid: (4, 5),
        };
        let says = |error| {
            ValidationError::ApproxCertification {
                face: FaceKey::default(),
                error,
            }
            .render(geom_brep::recourse::Reading::AtRest)
        };
        let split = [
            says(OffsetFitError::WallReached {
                wall: geom_brep::OffsetFitWall::SampleCap { cap: 64 },
                rounds: 3,
                grid: (64, 5),
                achieved: 2e-9,
                tolerance: 1e-9,
                best,
            }),
            says(OffsetFitError::WallReached {
                wall: geom_brep::OffsetFitWall::Work {
                    budget: 512,
                    spent: 480,
                },
                rounds: 3,
                grid: (32, 5),
                achieved: 2e-9,
                tolerance: 1e-9,
                best,
            }),
        ];
        for msg in split {
            assert!(msg.ends_with("Recourse: split the face"), "{msg}");
            assert!(!msg.contains("loosen"), "{msg}");
        }
        let last_resort = [
            says(OffsetFitError::RefinementStalled {
                rounds: 3,
                grid: (5, 5),
                achieved: 2e-9,
                tolerance: 1e-9,
                best,
            }),
            says(OffsetFitError::BoundNotFinite {
                rounds: 3,
                grid: (5, 5),
                d: 1e-3,
                tolerance: 1e-9,
                best: Some(best),
            }),
        ];
        for msg in last_resort {
            assert!(msg.ends_with(geom_core::KERNEL_LIMIT_RECOURSE), "{msg}");
        }
    }
}

/// The checks window reads the certifier's typed routing (D4 ¶1): each
/// undecided decision says, whole, why it refused in that decision's own
/// words and ends in the one ending its refused arms share — its own
/// lever and the tolerance below `m/K` for a sized decision, the file's
/// defect ending for an exact residual or chart pick (the window reads a
/// body at rest), and the last resort for an approximation. A definite
/// contradiction at rest keeps the defect ending. None offers a
/// declaration: certification takes none.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod certify_escalation_rows {
    use geom_brep::PlaneNurbsRefusal as P;
    use geom_brep::recourse::{Classified, Refused};
    use geom_brep::{CertCheck, CertifyError};
    use geom_core::{Band, Indeterminate, MarginDiag};

    /// A band-decided zero verdict on `m` at the rows' fixed band.
    fn zero(m: f64) -> Refused {
        Refused::Zero(Classified {
            margin: MarginDiag::value(m),
            band: Band::new(1.0e-9, 1.0e-8).unwrap(),
        })
    }

    use super::ValidationError;
    use crate::entity::EdgeKey;

    fn says(error: CertifyError) -> String {
        ValidationError::EdgeCertification {
            edge: EdgeKey::default(),
            error,
        }
        .render(geom_brep::recourse::Reading::AtRest)
    }

    /// A fixed band, so the quoted `m/K` is the same at every eps row.
    fn escalated(check: CertCheck, margin: MarginDiag) -> String {
        says(CertifyError::Escalated {
            check,
            sample: 4,
            cause: Indeterminate {
                margin,
                band: Band::new(1.0e-9, 1.0e-8).unwrap(),
                // UNDECIDED-NAME: the certify cause escalated() wraps for these routes
                predicate: Some("a_probe"),
                terminal_sliver: false,
            },
        })
    }

    fn tube_zero(margin: f64) -> Refused {
        Refused::Zero(Classified {
            margin: MarginDiag::value(margin),
            band: Band::new(1.0e-9, 1.0e-8).unwrap(),
        })
    }

    #[test]
    fn a_certify_refusal_renders_its_decisions_sentence() {
        const LEAD: &str = "an edge's stored curve does not certify against its faces: ";
        let in_band = MarginDiag::value(5.0e-9);
        let rows = [
            (
                escalated(CertCheck::Transversality, in_band),
                "its faces meet too nearly tangentially to decide at this tolerance. Recourse: \
                 move the geometry so the surfaces cross at a clearer angle, or, if this angle is \
                 intended, tighten the tolerance below 5e-10 m",
            ),
            (
                escalated(CertCheck::ParamSpan, in_band),
                "its length is too close to zero to decide at this tolerance. Recourse: move \
                 the geometry so this edge runs forward over a clear length, or, if this length is \
                 intended, tighten the tolerance below 5e-10 m",
            ),
            // Read at rest and not decided, it is reported as undecided
            // (ONEHOME fork 259): at a point, the last resort.
            (
                escalated(CertCheck::EndpointStart, in_band),
                "whether it lies where its description says is undecided. Recourse: loosen the \
                 tolerance, as a last resort; this refusal may indicate a kernel bug worth \
                 reporting",
            ),
            (
                escalated(
                    CertCheck::SurfaceResidual {
                        surface: crate::SurfaceKey::default(),
                    },
                    MarginDiag::INVALID,
                ),
                "whether it lies where its description says is undecided. There is no way \
                 through: this is a kernel defect or a damaged \
                 file; report it",
            ),
            // Read over a box and not decided, it is reported as
            // undecided (ONEHOME fork 259), in the box scalars' recourse.
            (
                escalated(
                    CertCheck::ChartImage,
                    MarginDiag::enclosure(-2.0e-9, 4.0e-9),
                ),
                "where it sits on its face's parameter chart is undecided. Recourse: narrow the \
                 box, or evaluate at the symbolic scalar",
            ),
            // A zero verdict where zero does not pass is band-decided
            // (D4 ¶1 (i)): the lever, and the tolerance its margin gives.
            (
                says(CertifyError::NotTransverse {
                    lever: None,
                    sample: 4,
                    verdict: zero(5.0e-10),
                }),
                "its faces are tangent where its description says they cross. Recourse: move \
                 the geometry so the surfaces cross at a clearer angle, or, if this angle is \
                 intended, tighten the tolerance below 5e-11 m",
            ),
            // A degenerate spline face is the face's own fact, and its
            // lever is the face: constant along an axis, or too large
            // to bound — never "no way through yet".
            (
                says(CertifyError::PlaneNurbs(
                    geom_brep::PlaneNurbsRefusal::ChartSpeed(geom_brep::ChartSpeedRefusal::Zero {
                        axis: geom_brep::ChartAxis::V,
                    }),
                )),
                "its spline face is constant along v, so the check cannot measure a length \
                 across it. Recourse: move the geometry so the spline face varies along both \
                 of its parameter directions",
            ),
            (
                says(CertifyError::PlaneNurbs(
                    geom_brep::PlaneNurbsRefusal::ChartSpeed(
                        geom_brep::ChartSpeedRefusal::NotFinite {
                            axis: geom_brep::ChartAxis::U,
                        },
                    ),
                )),
                "its spline face is too large for the check to bound how fast it moves along u. \
                 Recourse: move the geometry to a scale where the spline face's control points \
                 stay well inside the range of finite numbers",
            ),
            // Exact tangency where the stored description says the faces
            // cross is a stored contradiction.
            (
                says(CertifyError::NotTransverse {
                    lever: None,
                    sample: 4,
                    verdict: zero(0.0),
                }),
                "its faces are tangent where its description says they cross. There is no way \
                 through: this is a kernel defect or a damaged file; report it",
            ),
            // A definite stored contradiction no move or loosening
            // reaches: an approximation's residual, and the lane's limb.
            (
                says(CertifyError::ResidualExceeded {
                    check: CertCheck::SurfaceResidual {
                        surface: crate::SurfaceKey::default(),
                    },
                    sample: 0,
                    margin: geom_core::MarginDiag::value(3e-8),
                }),
                "its stored description does not match its geometry. There is no way through: \
                 this is a kernel defect or a damaged file; report it",
            ),
            (
                says(CertifyError::PlaneNurbs(
                    geom_brep::PlaneNurbsRefusal::Limb {
                        limb: geom_brep::ssi::SsiLimb::OnLocus,
                        margin: geom_core::MarginDiag::value(2.0e-8),
                    },
                )),
                "its stored description does not match its geometry. There is no way through: \
                 this is a kernel defect or a damaged file; report it",
            ),
            // A certified bound on the miss past the tolerance
            // contradicts nothing stored: the certificate's limit.
            (
                says(CertifyError::ResidualExceeded {
                    check: CertCheck::TangentHull,
                    sample: 0,
                    margin: geom_core::MarginDiag::value(3e-8),
                }),
                "the check's certified bound on how far it strays from its faces exceeds the \
                 tolerance. Recourse: loosen the tolerance, as a last resort; this refusal may \
                 indicate a kernel bug worth reporting",
            ),
            // Against the plane the bound is the carrier's own; against
            // the spline face it reads the carrier through the check's
            // image.
            (
                says(CertifyError::PlaneNurbs(
                    geom_brep::PlaneNurbsRefusal::Limb {
                        limb: geom_brep::ssi::SsiLimb::HullSup,
                        margin: geom_core::MarginDiag::value(2.0e-8),
                    },
                )),
                "the check's certified bound on how far it strays from its faces exceeds the \
                 tolerance. Recourse: loosen the tolerance, as a last resort; this refusal may \
                 indicate a kernel bug worth reporting",
            ),
            (
                says(CertifyError::PlaneNurbs(
                    geom_brep::PlaneNurbsRefusal::Limb {
                        limb: geom_brep::ssi::SsiLimb::HullSupChart,
                        margin: geom_core::MarginDiag::value(2.0e-8),
                    },
                )),
                "the check's certified bound on how far it strays from its spline face, read \
                 through the check's own image of it on that face, exceeds the tolerance. \
                 Recourse: loosen the tolerance, as a last resort; this refusal may indicate a \
                 kernel bug worth reporting",
            ),
            // The lane's own image misses where the carrier is on the
            // face: the certificate's limit, never the carrier's fault.
            (
                says(CertifyError::PlaneNurbs(
                    geom_brep::PlaneNurbsRefusal::Limb {
                        limb: geom_brep::ssi::SsiLimb::ImageMiss,
                        margin: geom_core::MarginDiag::value(4.6e-4),
                    },
                )),
                "it is on its spline face where the check looked, but the check's own image of \
                 it there misses by more than the tolerance. Recourse: loosen the tolerance, as \
                 a last resort; this refusal may indicate a kernel bug worth reporting",
            ),
            (
                says(CertifyError::AnalyticRung3(
                    geom_brep::AnalyticRung3Refusal::KernelLimit {
                        operand: geom::SurfaceKind::Torus,
                        bound: 2.0e-8,
                        margin: geom_core::MarginDiag::value(2.0e-8),
                        stop: geom_brep::HullStop::Stall,
                        width: 2.0e-15,
                        extent: 3.0,
                    },
                )),
                "the check's certified bound on how far it strays from its faces does not clear \
                 the tolerance, the kernel's approximation limit. Halving the curve's spans \
                 stopped lowering the bound. Recourse: loosen the tolerance, as a last resort; \
                 this refusal may indicate a kernel bug worth reporting",
            ),
            // A span shorter than the tolerance is a length a user may
            // intend; one of no length, or reversed, is one no
            // construction mints, and a winding past a full turn a stored
            // contradiction.
            (
                says(CertifyError::IntervalNotForward {
                    verdict: zero(5.0e-10),
                }),
                "its length is within the tolerance of zero. Recourse: move the geometry so \
                 this edge runs forward over a clear length, or, if this length is intended, \
                 tighten the tolerance below 5e-11 m",
            ),
            (
                says(CertifyError::IntervalNotForward { verdict: zero(0.0) }),
                "its length is within the tolerance of zero. There is no way through: this is a \
                 kernel defect or a damaged file; report it",
            ),
            (
                says(CertifyError::IntervalNotForward {
                    verdict: Refused::Negative {
                        margin: MarginDiag::value(-1.0e-3),
                    },
                }),
                "its parameter interval does not run forward. There is no way through: this is \
                 a kernel defect or a damaged file; report it",
            ),
            (
                says(CertifyError::WindingExceeded),
                "its arc spans more than one full turn. There is no way through: this is a \
                 kernel defect or a damaged file; report it",
            ),
            (
                says(CertifyError::PeriodicView(geom::PeriodicViewError::Span {
                    asked: (0.5, 2.75),
                    window: (0.0, 2.0),
                })),
                "its parameter interval is not a span of its closed spline the kernel can read. \
                 There is no way through: this is a kernel defect or a damaged file; report it",
            ),
            // The tangent tube's margin is a lower bound: a Negative is
            // the certificate's limit, which the lever reaches.
            (
                says(CertifyError::TubeNotSeparated {
                    verdict: Refused::Negative {
                        margin: MarginDiag::value(-1.0e-3),
                    },
                }),
                "its faces are not certainly curving apart along it, so the check cannot prove \
                 they fix where it runs, which its description says they do. Recourse: move the \
                 geometry so the faces curve apart more clearly where they touch",
            ),
            // The lane's tube refusal is the verdict on a lower bound of
            // the transversality: a clearance proved above zero quotes the
            // tolerance below `m/K`; a straddle reads `0`, which shows
            // only that the certificate could not clear it, so it keeps
            // the lever and never ends as a defect.
            (
                says(CertifyError::PlaneNurbs(P::TubeStraddles {
                    verdict: tube_zero(0.0),
                    boxes: 4,
                    stop: None,
                })),
                "its faces are not certainly crossing along it, so they do not fix where it \
                 runs. Recourse: move the geometry so the surfaces cross at a clearer angle",
            ),
            (
                says(CertifyError::PlaneNurbs(P::TubeStraddles {
                    verdict: tube_zero(3.0e-10),
                    boxes: 4,
                    stop: None,
                })),
                "its faces are not certainly crossing along it, so they do not fix where it \
                 runs. Recourse: move the geometry so the surfaces cross at a clearer angle, or, \
                 if this angle is intended, tighten the tolerance below 3e-11 m",
            ),
            (
                says(CertifyError::PlaneNurbs(P::TubeStraddles {
                    verdict: Refused::Negative {
                        margin: geom_core::MarginDiag::value(-3.0e-9),
                    },
                    boxes: 4,
                    stop: None,
                })),
                "its faces are not certainly crossing along it, so they do not fix where it \
                 runs. Recourse: move the geometry so the surfaces cross at a clearer angle",
            ),
            // A certificate escalation ends by its limb's decision: the
            // tube's in-band margin is the transversality's, and a
            // poisoned reported transversality, which no geometry
            // reaches, is a defect.
            (
                says(CertifyError::PlaneNurbs(P::Escalated {
                    limb: geom_brep::ssi::SsiLimb::Tube,
                    cause: Indeterminate {
                        margin: MarginDiag::value(5.0e-9),
                        band: Band::new(1.0e-9, 1.0e-8).unwrap(),
                        // UNDECIDED-NAME: the cause a certify refusal's sentence is rendered for
                        predicate: Some("a_probe"),
                        terminal_sliver: false,
                    },
                })),
                "its faces meet too nearly tangentially to decide at this tolerance. Recourse: \
                 move the geometry so the surfaces cross at a clearer angle, or, if this angle is \
                 intended, tighten the tolerance below 5e-10 m",
            ),
            (
                escalated(
                    CertCheck::PlaneNurbsReportedTransversality,
                    MarginDiag::INVALID,
                ),
                "the check's own summary of how clearly its faces cross came out unreadable. \
                 There is no way through: this is a kernel defect or a damaged file; report it",
            ),
        ];
        for (msg, tail) in rows {
            assert_eq!(msg, format!("{LEAD}{tail}"));
        }
    }
}

/// The door roster, checked against the source: the module doc's table
/// between the `door-roster` markers is the set of at-rest doors, and a
/// door this file defines or the crate root re-exports that the table
/// lacks — or a door the table names that neither side has — fails here.
///
/// It reads source text, so it refuses loudly on the shapes it cannot
/// parse rather than reading past them: a `pub use validate::` group
/// with a nested `{…}` or an `as` alias, a table cell that is neither
/// `✓ + `_structural``, `✓` nor `— (…)`. A top-level `pub fn` is read
/// through its qualifiers (`const`, `async`, `unsafe`, `extern "…"`).
/// What it cannot see at all: a door defined outside this file
/// (`props`' measurement doors, or a future submodule), a door spelled
/// by a macro, a `pub fn` not at column 0 (a nested module's, or one
/// whose name sits on a later line than `fn`), a re-export further out
/// (the `pncad` prelude, `pncad-py`), and a door whose name kept its
/// shape while its meaning moved — the behaviour rows own that class.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod door_roster {
    use std::collections::BTreeSet;
    use test_utils::source::{code_only, comments_only, sentinel_region};

    const SOURCE: &str = include_str!("validate.rs");
    const LIB: &str = include_str!("lib.rs");
    /// The tier-1 and tier-2 validators and the battery's kept facts:
    /// public, and outside the matrix because they take no form (the
    /// module doc says why).
    const FORMLESS: [&str; 3] = ["validate", "validate_closed", "geometric"];
    const STEMS: [&str; 3] = [
        "validate_geometric",
        "validate_pseudomanifold",
        "contact_marks",
    ];
    /// The suffixes, in the one order they compose in.
    const SUFFIXES: [&str; 2] = ["_certificate", "_structural"];

    fn backticked(cell: &str) -> &str {
        cell.strip_prefix('`')
            .and_then(|c| c.strip_suffix('`'))
            .unwrap_or_else(|| panic!("a roster name is backticked: {cell:?}"))
    }

    /// The roster, DERIVED from the module doc's table — read from the
    /// PROSE view between the two markers, so the table is found only
    /// where a reader of the rendered doc finds it. The header row names
    /// each column's suffix (`plain` is none); each body row names a pass,
    /// and each cell says which of that column's doors exist.
    fn roster() -> Vec<String> {
        let prose = comments_only(SOURCE);
        let region = sentinel_region(
            &prose,
            "validate.rs's door roster",
            "<!-- door-roster:begin -->",
            "<!-- door-roster:end -->",
        );
        let rows: Vec<Vec<&str>> = prose[region]
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && *line != "//!")
            .map(|line| {
                let row = line
                    .strip_prefix("//! |")
                    .and_then(|r| r.strip_suffix('|'))
                    .unwrap_or_else(|| panic!("a roster line is a table row: {line:?}"));
                row.split('|').map(str::trim).collect()
            })
            .collect();
        let (header, body) = rows
            .split_first()
            .expect("the roster table has a header row");
        assert!(
            body.first()
                .is_some_and(|r| r.iter().all(|c| c.chars().all(|ch| ch == '-'))),
            "the roster table's second row is its `|---|` rule"
        );
        let suffixes: Vec<&str> = header[1..]
            .iter()
            .map(|c| if *c == "plain" { "" } else { backticked(c) })
            .collect();
        let mut doors = Vec::new();
        for row in &body[1..] {
            assert_eq!(
                row.len(),
                header.len(),
                "a roster row has every column: {row:?}"
            );
            let pass = backticked(row[0]);
            for (cell, suffix) in row[1..].iter().zip(&suffixes) {
                let door = format!("{pass}{suffix}");
                match *cell {
                    "✓ + `_structural`" => {
                        doors.push(door.clone());
                        doors.push(format!("{door}_structural"));
                    }
                    "✓" => doors.push(door),
                    hole if hole.starts_with("— (") => {}
                    other => panic!("{door}: a roster cell reads {other:?}"),
                }
            }
        }
        doors
    }

    /// Every top-level `pub fn` this file defines, less the formless two,
    /// read from the CODE view (a `pub fn` in a comment or a literal is
    /// not a door), through its qualifiers.
    fn defined() -> BTreeSet<String> {
        code_only(SOURCE)
            .lines()
            .filter_map(|line| line.strip_prefix("pub "))
            .filter_map(|rest| {
                let at = rest.find("fn ")?;
                let qualifiers = &rest[..at];
                let known = qualifiers.split_whitespace().all(|q| {
                    matches!(q, "const" | "async" | "unsafe" | "extern")
                        || (q.starts_with('"') && q.ends_with('"'))
                });
                known.then_some(&rest[at + "fn ".len()..])
            })
            .map(|rest| {
                let end = rest
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(rest.len());
                rest[..end].to_owned()
            })
            .filter(|name| !FORMLESS.contains(&name.as_str()))
            .collect()
    }

    /// Every function the crate root re-exports from this module, less
    /// the formless two — every `pub use validate::…;` statement, a group
    /// or a single path, refusing the two shapes it would misread.
    fn exported() -> BTreeSet<String> {
        let code = code_only(LIB);
        let open = "pub use validate::";
        let mut names = BTreeSet::new();
        let mut from = 0;
        while let Some(at) = code[from..].find(open) {
            let start = from + at + open.len();
            let end = start
                + code[start..]
                    .find(';')
                    .expect("a `pub use` statement ends in `;`");
            let path = code[start..end].trim();
            let list = match path.strip_prefix('{').and_then(|p| p.strip_suffix('}')) {
                Some(group) => {
                    assert!(
                        !group.contains('{'),
                        "a nested group in `pub use validate::{{…}}` — the census reads one level"
                    );
                    group
                }
                None => path,
            };
            for item in list.split(',').map(str::trim).filter(|i| !i.is_empty()) {
                assert!(
                    !item.contains(" as "),
                    "an aliased re-export `{item}` — the census cannot name the door it exports"
                );
                let name = item.rsplit("::").next().unwrap_or(item);
                if name.starts_with(|c: char| c.is_ascii_lowercase()) && !FORMLESS.contains(&name) {
                    names.insert(name.to_owned());
                }
            }
            from = end;
        }
        assert!(
            !names.is_empty(),
            "the crate root re-exports the validators"
        );
        names
    }

    #[test]
    fn door_roster_is_the_exported_set() {
        let listed = roster();
        let roster: BTreeSet<String> = listed.iter().cloned().collect();
        assert_eq!(
            roster.len(),
            listed.len(),
            "a door listed twice: {listed:?}"
        );
        let defined = defined();
        assert_eq!(
            defined.difference(&roster).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "a public door this file defines that the roster lacks"
        );
        assert_eq!(
            roster.difference(&defined).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "a roster door this file does not define"
        );
        let exported = exported();
        assert_eq!(
            exported.symmetric_difference(&roster).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "the crate root's re-exports and the roster disagree"
        );
    }

    /// Every door is a stem and its suffixes in their one order, and
    /// every door holding a certified lane has its `_structural` twin
    /// (H5 ruling 3) — so a hole in the matrix is a stated roster
    /// decision, never a spelling drift.
    #[test]
    fn every_door_is_a_stem_and_ordered_suffixes_with_its_structural_twin() {
        let roster: BTreeSet<String> = roster().into_iter().collect();
        for door in &roster {
            let stem = STEMS
                .iter()
                .find(|stem| door.starts_with(**stem))
                .unwrap_or_else(|| panic!("{door} begins with none of the three passes"));
            let mut rest = &door[stem.len()..];
            for suffix in SUFFIXES {
                rest = rest.strip_prefix(suffix).unwrap_or(rest);
            }
            assert_eq!(rest, "", "{door}: suffixes out of order or unknown");
            if !door.ends_with("_structural") {
                let twin = format!("{door}_structural");
                assert!(roster.contains(&twin), "{door} has no {twin}");
            }
        }
    }

    /// A unit brick with one face re-stored on a spindle sheet about the
    /// vertical axis through `(0.5, 0.5)`, centred at height `z`: the
    /// face, and tier 3's findings for it.
    #[allow(clippy::unwrap_used)]
    fn brick_face_on_a_sheet(
        pick: impl Fn(&[geom_core::Point3<f64>]) -> bool,
        center: geom_core::Point3<f64>,
        major_radius: f64,
        minor_radius: f64,
    ) -> Vec<crate::ValidationError> {
        let tol = geom_core::Tol::witness();
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let corners = |body: &crate::body::Body<f64>, face: crate::FaceKey| {
            let f = body.get_face(face).unwrap();
            let crate::entity::LoopBoundary::Cycle { first } =
                body.loops.get(f.outer).unwrap().boundary
            else {
                panic!("a brick face's loop is a cycle")
            };
            body.loop_cycle(first)
                .unwrap()
                .iter()
                .map(|&he| {
                    let he = body.half_edges.get(he).unwrap();
                    *body
                        .points
                        .get(body.vertices.get(he.start).unwrap().point)
                        .unwrap()
                })
                .collect::<Vec<_>>()
        };
        let face = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| pick(&corners(&body, k)))
            .unwrap();
        let key = body.get_face(face).unwrap().surface;
        *body.surface_mut(key).unwrap() = geom::Surface::Spindle {
            frame: geom::Frame::new(
                center,
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            sheet: geom::SpindleSheet::fixture(
                major_radius,
                minor_radius,
                geom_core::Tol::witness(),
            ),
        };
        crate::AtRestBody::validate(crate::Built::of(body), tol)
            .err()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| {
                matches!(
                    e,
                    crate::ValidationError::SheetApexReached { face: f, .. }
                    | crate::ValidationError::ChartSingularityNotAVertex { face: f, .. }
                    | crate::ValidationError::ChartSingularityUndecided { face: f, .. }
                    if *f == face
                )
            })
            .collect()
    }

    fn top(c: &[geom_core::Point3<f64>]) -> bool {
        c.iter().all(|p| p.z == 1.0)
    }

    fn reached(
        findings: &[crate::ValidationError],
    ) -> Vec<geom_brep::chart_singularity::Singularity> {
        findings
            .iter()
            .filter_map(|e| match e {
                crate::ValidationError::SheetApexReached { point, .. } => Some(*point),
                _ => None,
            })
            .collect()
    }

    /// **A sheet apex at a vertex of its face passes**, as a pole
    /// there does: the brick's top face on a lemon (`R = −0.3`,
    /// `r = 0.5`, apexes `0.4` above and below its centre) whose upper
    /// apex is the corner `(1, 1, 1)`. The placement reads it at the
    /// vertex; the lower apex, off the face, the walk of its loop shows
    /// outside.
    #[test]
    fn a_sheet_apex_at_a_face_vertex_passes() {
        let findings = brick_face_on_a_sheet(top, geom_core::Point3::new(1.0, 1.0, 0.6), -0.3, 0.5);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// **A sheet apex in its face's interior is no vertex**: the
    /// lemon's upper apex at the top face's centre `(0.5, 0.5, 1)`. The
    /// walk of the face's loop places it inside, as a pole there is
    /// placed (the reviewers' lemon probe), and the lower apex outside.
    #[test]
    fn a_sheet_apex_inside_a_face_is_not_a_vertex() {
        use geom_brep::chart_singularity::Singularity::SheetApexUp;
        let findings = brick_face_on_a_sheet(top, geom_core::Point3::new(0.5, 0.5, 0.6), -0.3, 0.5);
        assert!(
            matches!(
                findings.as_slice(),
                [crate::ValidationError::ChartSingularityNotAVertex {
                    point: SheetApexUp,
                    lies: crate::SingularityLies::Interior,
                    ..
                }]
            ),
            "{findings:?}"
        );
    }

    /// **A sheet apex inside an edge is no vertex**, refused as a pole
    /// there is: the upper apex at the midpoint `(0.5, 1, 1)` of a top
    /// edge; the lower apex the walk shows outside.
    #[test]
    fn a_sheet_apex_inside_an_edge_is_not_a_vertex() {
        use geom_brep::chart_singularity::Singularity::SheetApexUp;
        let findings = brick_face_on_a_sheet(top, geom_core::Point3::new(0.5, 1.0, 0.6), -0.3, 0.5);
        assert!(
            findings.iter().any(|e| matches!(
                e,
                crate::ValidationError::ChartSingularityNotAVertex {
                    point: SheetApexUp,
                    lies: crate::SingularityLies::InsideEdge { .. },
                    ..
                }
            )),
            "{findings:?}"
        );
        assert!(reached(&findings).is_empty(), "{findings:?}");
    }

    /// **A sheet face shown clear of its apexes passes**: the lemon's
    /// axis three units off the face, both apexes far outside it, which
    /// the walk of the face's loop through the sheet's chart reads. A
    /// sheet apex whose side is unread is never exempt, as a pole's is,
    /// so with the walk unwired both refuse `SheetApexReached`.
    #[test]
    fn a_sheet_face_shown_clear_of_its_apexes_passes() {
        let findings = brick_face_on_a_sheet(top, geom_core::Point3::new(3.5, 0.5, 0.6), -0.3, 0.5);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// **A horn a hair past `R = r`, accepted in band, closes at one
    /// finite cusp**: the sheet's mint decides it a horn, its chart's
    /// apexes are both the centre (the clamped radicand of
    /// `geom::sheet_apex`, where `√(r² − R²)` was NaN), which its chart
    /// lists at both copies, `v = ±π`, and tier 3 reads the cusp, at the
    /// top face's centre, as reached.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_horn_a_hair_past_r_closes_at_one_finite_cusp() {
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let (minor, major) = (0.5_f64, 0.5 + 0.25 * band.zero());
        assert!(major > minor, "a hair past the horn");
        assert!(geom::SpindleSheet::given(major, minor, band).is_ok());
        let center = geom_core::Point3::new(0.5, 0.5, 1.0);
        let sheet = geom::Surface::Spindle {
            frame: geom::Frame::new(
                center,
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            sheet: geom::SpindleSheet::fixture(major, minor, geom_core::Tol::witness()),
        };
        let poles = crate::chart::Chart::of(&sheet).unwrap().poles();
        let vs: Vec<f64> = poles.iter().map(|&(_, v)| v).collect();
        assert_eq!(
            vs,
            [core::f64::consts::PI, -core::f64::consts::PI],
            "{poles:?}"
        );
        for (p, _) in &poles {
            assert_eq!((p.x, p.y, p.z), (center.x, center.y, center.z), "{poles:?}");
        }
        let findings = brick_face_on_a_sheet(top, center, major, minor);
        assert_eq!(reached(&findings).len(), 2, "{findings:?}");
    }
}

/// **A finished body holding a record no gate confirmed**, for the rows
/// that pin a door's gate reading the records its carry lands. No door
/// stages one: a finished operand holds no record its own gate did not
/// confirm, and a `⊔` takes its records off its arrivals. So this
/// writes one into a finished body's fields, which only this module can
/// reach, and is compiled for tests alone (the `test-support` feature
/// for the crates above this one).
#[cfg(any(test, feature = "test-support"))]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub mod unconfirmed {
    use super::*;
    use crate::test_support_fixtures::brick;
    use crate::{BooleanResult, Cell, Cited, Cites, Contact, union};

    /// `finished` holding `extra` beside its own records, unread.
    #[must_use]
    pub fn holding<T: crate::props::AtRestPolicy>(
        finished: &AtRestBody<T>,
        extra: crate::ContactRecords,
    ) -> AtRestBody<T> {
        let mut records = finished.records.clone();
        records.extend(extra.rows().iter().cloned());
        AtRestBody {
            records,
            ..finished.clone()
        }
    }

    /// Two cubes kissing at (1, 1, 1), finished, holding the kiss and a
    /// record of the first cube's `x = 0` face on the second's `x = 2`
    /// face, which do not meet.
    #[must_use]
    pub fn kiss_holding_a_false_record(tol: Tol) -> AtRestBody<f64> {
        let at_rest = |b| crate::finish(b, tol).unwrap();
        let a = at_rest(crate::Built::of(brick::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            tol,
        )));
        let b = at_rest(crate::Built::of(brick::<f64>(
            (1.0, 2.0),
            (1.0, 2.0),
            (1.0, 2.0),
            tol,
        )));
        let BooleanResult::Body(kiss) = union(&a, &b, tol).unwrap() else {
            panic!("the kiss is empty");
        };
        let face_at_x = |x: f64| {
            kiss.body
                .faces()
                .find(|(f, _)| {
                    kiss.body.face(*f).is_some_and(|face| {
                        matches!(
                            face.surface(),
                            Ok(crate::Surface::Plane { frame })
                                if frame.axis().x.abs() == 1.0 && frame.origin().x == x
                        )
                    })
                })
                .map(|(f, _)| f)
                .unwrap()
        };
        holding_a_faces_record(&kiss.body, face_at_x(0.0), face_at_x(2.0), 7)
    }

    /// `finished` holding a record of its faces `a` and `b` touching,
    /// citing row `row`, unread.
    fn holding_a_faces_record(
        finished: &AtRestBody<f64>,
        a: FaceKey,
        b: FaceKey,
        row: u32,
    ) -> AtRestBody<f64> {
        let touch = Contact::new(finished, Cell::Face(a), Cell::Face(b)).unwrap();
        holding(
            finished,
            [Cited::new(touch, Cites::decided(row))]
                .into_iter()
                .collect(),
        )
    }

    /// Two unit blocks `3ε` apart across `x = 1`, finished bare, holding
    /// a record of their facing faces touching: past the zero band and
    /// inside the escalation edge, so the census reads it in band.
    #[must_use]
    pub fn blocks_holding_an_in_band_record(tol: Tol) -> crate::AtRestBody<f64> {
        let gap = 1.0 + 3.0 * tol.eps();
        let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let block = brick::<f64>((gap, gap + 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let keys = crate::graft_disjoint_all_keyed(&mut body, &block).unwrap();
        let face_at = |b: &crate::Body<f64>, x: f64| {
            b.faces()
                .find(|(_, f)| {
                    matches!(
                        b.get_surface(f.surface),
                        Ok(geom::Surface::Plane { frame })
                            if frame.axis().x.abs() == 1.0 && frame.origin().x == x
                    )
                })
                .map(|(k, _)| k)
                .unwrap()
        };
        let near = face_at(&body, 1.0);
        let far = keys.face(face_at(&block, gap)).unwrap();
        let finished = crate::finish(crate::Built::of(body), tol).unwrap();
        holding_a_faces_record(&finished, near, far, 0)
    }

    /// Whether `findings` are the one false record, refused.
    #[must_use]
    pub fn the_false_record_alone(findings: &crate::NotFinished) -> bool {
        matches!(
            findings.as_slice(),
            [ValidationError::ContactContradicted { .. }]
        )
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]
mod lone_vertex_ring_ladder {
    use super::*;
    use crate::euler::MevSite;
    use crate::test_support_fixtures::plane_every_face;
    use geom_core::{Point3, Tol};

    /// Check 9's ring findings on `body`, by variant name.
    fn words(body: &Body<f64>, tol: Tol) -> Vec<String> {
        let (errors, _) = tier3_local_checks(body, tol, Some(crate::props::QuadLane::certified()));
        errors
            .into_iter()
            .filter(|e| crate::test_support::check_9_face(e).is_some())
            .map(|e| {
                let s = format!("{e:?}");
                s.split(['{', ' ']).next().unwrap_or("").to_string()
            })
            .collect()
    }

    /// **A lone-vertex ring clear of its outer loop by more than the
    /// band reads as any ring does.** The unit cube's top cap with a
    /// kemr'd strut tip moved off the cap's far edge and far corner by
    /// multiples of the escalation threshold `kε`, inward and outward:
    /// inward it is no finding, outward it is `RingOutsideOuter`. The
    /// distances in band are the contact arms' (a meeting or an
    /// escalation, `check_9_refuses_a_lone_vertex_ring_on_its_outer_loop`
    /// holds the touch itself); these are the ones a lone-vertex ring
    /// was already read at before the arms saw it.
    #[test]
    fn a_lone_vertex_ring_clear_of_the_band_reads_as_any_ring() {
        let tol = Tol::witness();
        let (eps, k) = (tol.eps(), tol.k());
        let t = crate::test_support_fixtures::geometric_cube::<f64>(tol);
        let root = t.body.get_half_edge(t.mefs[1].he_plus).unwrap().start;
        let r = vertex_point(&t.body, root).unwrap();
        let far = (1.0 - r.x, 1.0 - r.y);
        // Inward from the far edge and corner is toward the root.
        let iy = if r.y > far.1 { 1.0 } else { -1.0 };
        let ix = if r.x > far.0 { 1.0 } else { -1.0 };
        for d in [2.0 * k * eps, 10.0 * k * eps, 100.0 * k * eps] {
            for (name, at, want) in [
                ("edge", Point3::new(0.5, far.1 + iy * d, 1.0), vec![]),
                (
                    "corner",
                    Point3::new(far.0 + ix * d, far.1 + iy * d, 1.0),
                    vec![],
                ),
                (
                    "edge-out",
                    Point3::new(0.5, far.1 - iy * d, 1.0),
                    vec!["RingOutsideOuter"],
                ),
            ] {
                let mut body = t.body.clone();
                let strut = body
                    .mev_line(
                        MevSite::Fan {
                            he1: t.mefs[1].he_plus,
                            he2: t.mefs[1].he_plus,
                        },
                        at,
                        tol,
                    )
                    .unwrap();
                body.kemr(strut.he_plus, strut.he_minus).unwrap();
                plane_every_face(&mut body, tol);
                assert_eq!(words(&body, tol), want, "{name} at d = {d:e}");
            }
        }
    }
}

/// **How often the finish read an approximating slot's certificate and
/// how often it derived one** (O5): what a row reads to see the finish
/// read by support. Counts in test builds only, on the thread the finish
/// runs on (check 1 walks the faces on its caller's thread), so rows
/// run as threads of one process do not share counts.
pub(crate) mod offset_read_tally {
    #[cfg(any(test, feature = "test-support"))]
    thread_local! {
        static TALLY: core::cell::Cell<(usize, usize)> = const { core::cell::Cell::new((0, 0)) };
    }

    /// One read of a slot's certificate.
    pub(crate) fn read() {
        #[cfg(any(test, feature = "test-support"))]
        TALLY.with(|t| t.set((t.get().0 + 1, t.get().1)));
    }

    /// One derivation on a moved support.
    pub(crate) fn derived() {
        #[cfg(any(test, feature = "test-support"))]
        TALLY.with(|t| t.set((t.get().0, t.get().1 + 1)));
    }

    /// `(reads, derivations)` on this thread since the last take, which
    /// resets them.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn take() -> (usize, usize) {
        TALLY.with(|t| t.replace((0, 0)))
    }
}
