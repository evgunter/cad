//! Random VALID Euler-op sequence generation + the make/kill roundtrip
//! machinery (test support, M1 PR 4).
//!
//! The proptest suite at the bottom drives the four properties the PR
//! promises; the building blocks are `pub(crate)`, and PR 5's validator
//! fuzzing (see `crate::validate`'s tests) reuses the generator as its
//! fuzz source:
//!
//! - [`choose_op`] — walk the current body, enumerate every applicable
//!   `(operator, site)` candidate deterministically, and pick one by a
//!   weighted choice driven entirely by the caller's decision integers
//!   (proptest's seeded values). No ambient randomness: the same body
//!   and decisions always pick the same op (D9-style determinism, which
//!   also makes proptest shrinking meaningful). The catalog is the ten
//!   Euler operators plus the structural non-operator mutators that
//!   mint or kill through the same postcondition: `ring_move` (the
//!   demotion claim's least obvious tier-1 preserver — separating-curve
//!   argument, `crate::euler_ring`), `split_edge` (whose Euler
//!   vector IS `mev`'s, so nothing but a catalog row distinguishes the
//!   randomised sites it reaches — struts, self-loop digons — from the
//!   ones `mev` already covers; `crate::split` calls exactly those
//!   coincidence cases delicate) and `movefac` (the shell partition).
//!   `kfmrh` carries TWO rows for the same reason `split_edge` needs
//!   one of its own: its shell-fusion form's Euler vector is not its
//!   same-shell form's — the shell term carries the surgery instead of
//!   the genus term — so only a catalog row separates the two, and
//!   with the two forms behind one row the fusion had no witness at
//!   all (the site filter asked for one shell). The catalog is not an
//!   inventory of the public mutation surface and does not claim to
//!   be: it is the ops whose sites this walk can enumerate.
//!
//!   **`movefac` earns its row as the enabler, not only for itself.**
//!   Of the doors THIS CATALOG holds it is the only one that puts a
//!   second shell in a solid — `mvfs` mints one shell per solid, and
//!   `mfkrh`'s component split leaves the single shell ENTITY in place
//!   — so without it no walk ever builds the multi-shell solid the
//!   fusion form needs, and the fusion row would be asked on every
//!   step and drawn on none.
//!
//!   **Scoped to the catalog on purpose**, because the crate has other
//!   shell-minting doors and they are not this walk's: the boolean
//!   pipeline's combine step inserts a whole operand's shells into the
//!   destination (`crate::boolean::combine`) and `insert_void`
//!   transplants a cavity's shells into an existing solid
//!   (`crate::boolean::voids`). Neither is an Euler surgery or a
//!   structural mutator over one body, which is what this catalog
//!   enumerates sites for.
//! - [`apply`] — execute a choice (coordinates for the vertex-minting
//!   ops come from a caller-owned counter, so every vertex gets distinct
//!   coordinates and canonical forms are sharp).
//! - [`roundtrip`] — execute a choice AND its exact inverse
//!   (make ∘ kill), or the choice and a derived re-make (kill ∘ make),
//!   asserting canonical-form restoration via [`crate::iso`].
//! - [`teardown`] — drive a body all the way back to empty arenas
//!   through kill-direction ops only (plus the ring-resolving
//!   `mfkrh`/`mekr` moves), the completeness-in-reverse check.
//! - [`Ledger`] — the running Euler–Poincaré tuple `(v, e, f, h, r, s)`
//!   — `s` the SHELL count, eq. 9.2's own term, with the solid arena
//!   length carried beside it — checked against derived arena counts
//!   and eq. 9.2 after every op.
//!
//! # The sites with no re-make (skipped in roundtrips)
//!
//! [`roundtrip`] skips (returns [`RoundtripOutcome::SkippedIrreversible`])
//! exactly the configurations that are valid ops but have **no
//! re-make from the site** (the taxonomy was sharpened by the PR 4
//! review — the mate-alone `kef` kill is re-makeable more often than
//! first claimed). [`OpChoice::may_skip_roundtrip`] is the list of
//! arms this section covers, and the fuzz row asserts a skip lands in
//! one of them.
//!
//! Two of the four are shell bookkeeping rather than kill sites:
//!
//! - `movefac(shell)` where some component the partition moves out has
//!   no ring-free face. The re-make mirrors the fusion arm's run
//!   backwards: per minted shell, `kfmrh(f1, f2)` fuses it back into
//!   `shell` and `mfkrh` re-promotes the face that fusion demoted, so a
//!   `c`-component shell pairs `c − 1` fusions with `c − 1` promotions.
//!   `f2` must be a ring-free face of the moved component (`kfmrh`'s
//!   `FaceHasRings`), and [`movefac_remake_sites`] searches for one
//!   per component BEFORE the partition, since a `roundtrip` that
//!   discovers mid-way that it cannot finish has already mutated the
//!   body. The shell order the canonical form compares positionally
//!   (`crate::iso`'s honest limits) comes back whatever order the
//!   fusions run in: `movefac` appends the minted shells after every
//!   shell the solid held, and each fusion keeps `shell` where it
//!   stands and removes one minted shell from the solid's list.
//! - `kfmrh`'s fusion form, where the three-op re-make
//!   (`mfkrh` re-promotes the demoted ring, `movefac` re-partitions
//!   the complex that promotion disconnects again) does not land back
//!   on the same body: when either side was already more than one
//!   component, `movefac` re-splits into every component it finds
//!   rather than the one shell it was; and when `f2`'s shell is not
//!   its solid's last, the fusion `retain`s it out and the re-make
//!   appends the replacement at the end, moving a shell order the
//!   canonical form compares positionally (`crate::iso`'s honest
//!   limits). Both are read before the kill by [`fusion_remake_shell`].
//!
//! The other two are kill sites proper:
//!
//! - `kev(he)` wherever the far vertex carries a fan — the general
//!   merge and the "mirror" adjacency (`next(mate(he)) == he`) alike.
//!   The kill itself runs in the walk, through the describing door
//!   with every merged member re-stated where it lands
//!   ([`chord_redescriptions`]); what has no re-make is the site.
//!   Restoring it needs a `mev` that moves the merged fan back onto a
//!   vertex at the dead one's coordinates, and `mev`'s re-basing gate
//!   refuses to start an edge at a vertex its chord does not run to —
//!   which the merge made true of every merged member, re-described
//!   to run to the survivor. (Killing the same edge from a valence-1
//!   far vertex is the segment or strut kill, which IS exactly
//!   invertible.)
//!
//!   **Measured** on the 64 × 32 stream set
//!   [`tests::selection_is_pinned_over_a_fixed_stream_set`] pins: 134
//!   `Kev` selections, of which 48 execute the roundtrip (the strut
//!   and segment kills) and 86 skip — 20 the mirror adjacency and 66
//!   the general fan merge. [`mev_fan_candidates`] offers strut sites
//!   only (375 selected on those streams), and
//!   [`assert_run_site_refuses`] reaches its refusal 290 times over
//!   them, so the refusal that replaced the run-moving steps is itself
//!   fuzzed. No step of those streams holds an edge whose carrier its
//!   own endpoints left, which [`split_site`] and
//!   [`assert_run_site_refuses`] now assert rather than filter on.
//! - `kef(he)` where the mate's loop is `[mate]` alone (the killed edge
//!   is then necessarily a self-loop, tol) AND the surviving singleton loop
//!   is a ring — or the outer of a face that has rings. The one-op
//!   re-make `mef(Chords{next(he), next(he)})` re-splits from the
//!   surviving side, which necessarily leaves the big loop on the
//!   survivor's face — the wrong side of the ring distribution. When
//!   the survivor is the outer of a RING-FREE face (the only shape
//!   `mef` itself creates), that same re-make IS exact up to
//!   isomorphism — face identities swap and the oracle does not track
//!   keys — and [`roundtrip`] performs it rather than skipping.
//!
//! Completeness is unharmed (the pre-kill bodies are still
//! Euler-reachable — build the fan/cycle first and strut/cut last); the
//! make/kill pairing is exact **per site**, not per edge half. See
//! `crate::euler_kill`'s docs.

// Test-support code: panicking is a test's failure mechanism (L5).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::EdgeCurveSpec;
use geom_core::{Band, Decide, Point3, Sign, Tol};

use crate::body::Body;
use crate::entity::{
    EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopBoundary, LoopKey, ShellKey, SolidKey,
};
use crate::euler::{MefSite, MevSite};
use crate::euler_kill::MergedMember;
use crate::euler_ring::{KemrResult, MekrSite};
use crate::glue::{FaceSetComponents, LoopClaims, face_set_glue};
use crate::iso::canonical_form;
use crate::readback::{EulerCounts, euler_counts};

/// One applicable operator invocation: the op plus a fully resolved
/// site. Produced by [`choose_op`], consumed by [`apply`]/[`roundtrip`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpChoice {
    Mvfs,
    MevLone(LoopKey),
    MevFan(HalfEdgeKey, HalfEdgeKey),
    MefChords(HalfEdgeKey, HalfEdgeKey),
    MefLone(LoopKey),
    Kemr(HalfEdgeKey, HalfEdgeKey, Door),
    Mekr(MekrSite),
    Kfmrh(FaceKey, FaceKey, Door),
    /// `kfmrh`'s **shell-fusion** form: `f1` and `f2` lie in DIFFERENT
    /// shells of ONE solid, so the operator re-homes `f2`'s shell's
    /// surviving faces into `f1`'s shell and kills `f2`'s shell
    /// (`crate::euler_ring`'s `kfmrh`). Its own row because its Euler
    /// vector is not the same-shell form's: the shell term carries the
    /// surgery instead of the genus term (`s −1, h 0` against
    /// `s 0, h +1`), so nothing but a catalog row separates the two.
    KfmrhFuse(FaceKey, FaceKey, Door),
    Mfkrh(LoopKey, Door),
    Kev(HalfEdgeKey),
    Kef(HalfEdgeKey, Door),
    Kvfs(SolidKey),
    /// The non-Euler public mutator (`ring_move(ring, to_face)`).
    /// ring_move's tier-1 preservation is by the records (see its docs
    /// in `crate::euler_ring`); what it leaves χ is the per-component
    /// theorem's ([`crate::euler_theorem`]).
    RingMove(LoopKey, FaceKey, Door),
    /// `split_edge(edge, t)`. The parameter is derived from the edge's
    /// own certified interval by [`split_site`], not carried here, so
    /// the choice stays `Copy`/`Eq` and the site stays deterministic.
    SplitEdge(EdgeKey),
    /// The other non-Euler public mutator (`movefac(shell)`): the
    /// shell whose incidence complex has fallen into `c ≥ 2` components
    /// is partitioned into one shell per component (`crate::movefac`).
    ///
    /// **It is in the catalog because it is the only door that mints a
    /// shell into an existing solid**, and therefore the only way a
    /// walk reaches the multi-shell solids [`OpChoice::KfmrhFuse`]
    /// needs: `mvfs` mints one shell per solid, and `mfkrh`'s
    /// component split leaves the single shell ENTITY in place.
    Movefac(ShellKey),
}

/// Which of an operator's two doors a choice runs: the
/// keys-only door, or its `_minting` twin at the walk's band. A
/// generated body stores no pcurve row, so the two plan nothing and
/// agree on every site; each candidate is offered through both, so the
/// lane drives both through its tier-1 checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Door {
    KeysOnly,
    Minting,
}

impl Door {
    const BOTH: [Self; 2] = [Self::KeysOnly, Self::Minting];
}

/// `kfmrh(f1, f2)` through `door`.
fn kfmrh_by(
    body: &mut Body<f64>,
    f1: FaceKey,
    f2: FaceKey,
    door: Door,
    tol: Tol,
) -> crate::euler_ring::KfmrhResult {
    match door {
        Door::KeysOnly => body.kfmrh(f1, f2),
        Door::Minting => body.kfmrh_minting(f1, f2, tol),
    }
    .unwrap()
}

/// The sense of every face the generator makes: `mvfs` and every
/// `mfkrh` plug pass it, and `mef` hands the new face its old one's. So
/// a re-make that plugs a ring `kfmrh` demoted rebuilds that face with
/// the sense it had — the assumption [`kfmrh_then_plug`] asserts for
/// [`roundtrip`]'s `Kfmrh`, `KfmrhFuse` and `Movefac` arms.
const GENERATOR_SENSE: bool = true;

/// `kfmrh(f1, f2)` through `door`, then the `mfkrh` plug that
/// re-promotes the ring it demoted, as a face of [`GENERATOR_SENSE`].
fn kfmrh_then_plug(body: &mut Body<f64>, f1: FaceKey, f2: FaceKey, door: Door, tol: Tol) {
    assert_eq!(
        body.get_face(f2).expect("face resolves").sense,
        geom_brep::FaceSense::of_same_sense(GENERATOR_SENSE),
        "the face {f2:?} kfmrh demotes has the sense its plug re-makes",
    );
    let result = kfmrh_by(body, f1, f2, door, tol);
    mfkrh_plug_by(body, result.ring, door, tol);
}

/// `mfkrh_plug(ring, GENERATOR_SENSE)` through `door`: the twin is handed the
/// placeholder the sugar hands the keys-only door.
fn mfkrh_plug_by(
    body: &mut Body<f64>,
    ring: LoopKey,
    door: Door,
    tol: Tol,
) -> crate::euler_kill::MfkrhCreated {
    match door {
        Door::KeysOnly => {
            body.mfkrh_plug(ring, geom_brep::FaceSense::of_same_sense(GENERATOR_SENSE))
        }
        Door::Minting => body.mfkrh_minting(
            ring,
            crate::euler::FaceSurface::Pending {
                sense: geom_brep::FaceSense::of_same_sense(GENERATOR_SENSE),
            },
            tol,
        ),
    }
    .unwrap()
}

/// `kef(he)` through `door`.
fn kef_by(body: &mut Body<f64>, he: HalfEdgeKey, door: Door, tol: Tol) {
    match door {
        Door::KeysOnly => body.kef(he),
        Door::Minting => body.kef_minting(he, tol),
    }
    .unwrap();
}

/// `kemr(he1, he2)` through `door`.
fn kemr_by(
    body: &mut Body<f64>,
    he1: HalfEdgeKey,
    he2: HalfEdgeKey,
    door: Door,
    tol: Tol,
) -> KemrResult {
    match door {
        Door::KeysOnly => body.kemr(he1, he2),
        Door::Minting => body.kemr_minting(he1, he2, tol),
    }
    .unwrap()
}

/// `ring_move(ring, to_face)` through `door`.
fn ring_move_by(body: &mut Body<f64>, ring: LoopKey, to_face: FaceKey, door: Door, tol: Tol) {
    match door {
        Door::KeysOnly => body.ring_move(ring, to_face),
        Door::Minting => body.ring_move_minting(ring, to_face, tol),
    }
    .unwrap();
}

impl OpChoice {
    /// The op's Euler vector (Mäntylä Table 9.1, our per-op docs) when
    /// it is applied to `body`, which is read before the op runs.
    pub(crate) fn ep_vector(&self, body: &Body<f64>) -> EulerVector {
        match self {
            Self::Mvfs => EulerVector {
                v: 1,
                f: 1,
                s: 1,
                solids: 1,
                ..Default::default()
            },
            // `split_edge` shares this arm because it shares the
            // vector: an edge split IS a mev applied mid-edge.
            Self::MevLone(_) | Self::MevFan(..) | Self::SplitEdge(_) => EulerVector {
                v: 1,
                e: 1,
                ..Default::default()
            },
            Self::MefChords(..) | Self::MefLone(_) => EulerVector {
                e: 1,
                f: 1,
                ..Default::default()
            },
            Self::Kemr(..) => EulerVector {
                e: -1,
                r: 1,
                ..Default::default()
            },
            Self::Mekr(_) => EulerVector {
                e: 1,
                r: -1,
                ..Default::default()
            },
            Self::Kfmrh(..) => EulerVector {
                f: -1,
                h: 1,
                r: 1,
                ..Default::default()
            },
            // The fusion form pays for the demoted face out of the
            // SHELL term, not the genus term: eq. 9.2 with Δf = −1,
            // Δr = +1 and Δs = −1 forces Δh = 0 (the connected sum of
            // two components' genera is their sum, so no handle is
            // made). Reading this row's `s` as the solid count — which
            // the fusion leaves alone — is what hid the whole form
            // from property (b).
            Self::KfmrhFuse(..) => EulerVector {
                f: -1,
                r: 1,
                s: -1,
                ..Default::default()
            },
            Self::Mfkrh(..) => EulerVector {
                f: 1,
                h: -1,
                r: -1,
                ..Default::default()
            },
            Self::Kev(_) => EulerVector {
                v: -1,
                e: -1,
                ..Default::default()
            },
            Self::Kef(..) => EulerVector {
                e: -1,
                f: -1,
                ..Default::default()
            },
            Self::Kvfs(_) => EulerVector {
                v: -1,
                f: -1,
                s: -1,
                solids: -1,
                ..Default::default()
            },
            // NOT an Euler operator: pure reparenting, zero vector.
            Self::RingMove(..) => EulerVector::default(),
            // NOT an Euler operator either, but not zero: the
            // partition of a `c`-component shell mints `c − 1` shells,
            // and the ledger's `s` is the shell count. Eq. 9.2 then
            // moves `h` with it — each promotion that disconnected the
            // shell drove the derived genus one BELOW the honest
            // per-component sum (see [`Ledger::check`]), and
            // distributing the components into real shells is what
            // pays it back.
            Self::Movefac(shell) => {
                let minted = shell_components(body, *shell) as i64 - 1;
                EulerVector {
                    h: minted,
                    s: minted,
                    ..Default::default()
                }
            }
        }
    }

    /// Whether [`roundtrip`] is DOCUMENTED as possibly skipping this
    /// choice — the four arms that hold a site with no re-make
    /// (module docs), per kind; [`OpChoice::may_skip_roundtrip_at`]
    /// narrows two of them to the site. A skip on any other choice is
    /// property (c) quietly ceasing to run, so the fuzz row asserts
    /// against this list rather than against a measured constant.
    pub(crate) fn may_skip_roundtrip(&self) -> bool {
        matches!(
            self,
            Self::Kev(_) | Self::Kef(..) | Self::KfmrhFuse(..) | Self::Movefac(_)
        )
    }

    /// [`OpChoice::may_skip_roundtrip`] refined by the SITE, for the
    /// two arms where the site is what decides.
    ///
    /// The per-KIND list is too coarse to see anything about `Kev`:
    /// every `Kev` is on it, so a bound built from it reads the same
    /// whether the skip covers the mirror adjacency alone or every fan
    /// merge — it could not have reported the widening this walk took.
    /// The kill's taxonomy is decidable from the pre-kill
    /// neighbourhood, though: `kev(he)` has a single-op re-make exactly
    /// where the far vertex carries NO fan (`next(he) == mate(he)` —
    /// the strut and segment kills), so that is asked here and a `Kev`
    /// on any other site must execute its roundtrip. `Movefac` skips
    /// exactly where [`movefac_remake_sites`] finds no site, which is
    /// the question [`roundtrip`] itself asks. The other two arms fall
    /// through to the kind, though both decide their skip from pre-kill
    /// reads too
    /// (`work/topo/kef-and-kfmrh-fuse-roundtrip-skips-are-admitted-per-kind.md`).
    pub(crate) fn may_skip_roundtrip_at(&self, body: &Body<f64>) -> bool {
        // An unresolvable site is the operator's to refuse, not this
        // classifier's: both arms leave the skip permitted and let the
        // roundtrip's own unwrap be the loud one.
        match *self {
            Self::Kev(he) => match (body.mate(he), body.get_half_edge(he)) {
                (Some(mate), Some(he_data)) => he_data.next != mate,
                _ => true,
            },
            Self::Movefac(shell) => {
                body.get_shell(shell).is_none() || movefac_remake_sites(body, shell).is_none()
            }
            _ => self.may_skip_roundtrip(),
        }
    }
}

/// One operator's signed Euler–Poincaré shift `(Δv, Δe, Δf, Δh, Δr, Δs)`,
/// plus the solid count the identity does not read.
///
/// The same components as the running [`Ledger`], carried as a shift
/// rather than a count. Call sites name only the nonzero components
/// and take the rest from the derived zero, so a site reads as the
/// op's actual shift.
///
/// **`s` is the SHELL count** — eq. 9.2's `S`, per Mäntylä ch. 9 — and
/// `solids` is the arena length beside it, which no term of the
/// identity reads. They move together for `mvfs` and `kvfs` and
/// nowhere else, which is exactly why one cannot stand in for the
/// other: `movefac` mints a shell inside a solid and `kfmrh`'s fusion
/// form kills one, both leaving the solid count alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct EulerVector {
    pub v: i64,
    pub e: i64,
    pub f: i64,
    pub h: i64,
    pub r: i64,
    pub s: i64,
    pub solids: i64,
}

/// The running Euler–Poincaré ledger `(v, e, f, h, r, s)` — `s` the
/// shell count — with the solid arena length carried beside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Ledger {
    pub v: i64,
    pub e: i64,
    pub f: i64,
    pub h: i64,
    pub r: i64,
    pub s: i64,
    pub solids: i64,
}

impl Ledger {
    /// Adds an op's Euler vector.
    pub(crate) fn apply(&mut self, delta: EulerVector) {
        self.v += delta.v;
        self.e += delta.e;
        self.f += delta.f;
        self.h += delta.h;
        self.r += delta.r;
        self.s += delta.s;
        self.solids += delta.solids;
    }

    /// Checks the ledger against the body: v/e/f/s/solids are arena
    /// counts — **`s` the SHELL count**, eq. 9.2's `S` — r is the
    /// summed ring count, and h must satisfy eq. 9.2
    /// (`v − e + f = 2(s − h) + r`) with the derived genus matching the
    /// ledger's.
    ///
    /// **Why the shell count and not the solid count.** They agree on
    /// every body a `mvfs`-only walk can build, so reading eq. 9.2's
    /// `S` off the solid arena passes for as long as no operator
    /// separates them — and then property (b) is silent about exactly
    /// the two ops that do: `movefac`'s partition and `kfmrh`'s
    /// shell-fusion form both leave the solid count alone. The solid
    /// count is checked too, on its own term, because `mvfs`/`kvfs`
    /// are the only ops that may move it and a ledger that stopped
    /// saying so would stop noticing.
    ///
    /// The derived h may go negative on a tier-1 transient
    /// ([`EulerCounts::h`]); `movefac` pays it back
    /// ([`OpChoice::Movefac`]'s vector is `h +1, s +1`). The
    /// per-component form is the theorem checked last
    /// ([`crate::euler_theorem`]).
    pub(crate) fn check(&self, body: &Body<f64>) -> Result<(), String> {
        let counts = euler_counts(body);
        let EulerCounts { v, e, f, r, s } = counts;
        let solids = body.solids().count() as i64;
        if (v, e, f, s, solids, r) != (self.v, self.e, self.f, self.s, self.solids, self.r) {
            return Err(format!(
                "ledger mismatch: body (v{v} e{e} f{f} s{s} solids{solids} r{r}) \
                 vs ledger {self:?}"
            ));
        }
        // Eq. 9.2 rearranged: h = s − (v − e + f − r) / 2, with the
        // parity checked before the halving by the door itself.
        let derived_h = counts.h().map_err(|refusal| refusal.to_string())?;
        if derived_h != self.h {
            return Err(format!(
                "h mismatch: derived h = {derived_h}, ledger h = {}",
                self.h
            ));
        }
        crate::euler_theorem::check_component_theorem(body)
    }
}

/// Bodies stop growing once they hold this many half-edges (the make
/// weights drop to zero and the kill weights rise).
const GROW_CAP: usize = 28;

/// Picks one applicable `(op, site)` from the current body, driven by
/// two decision integers (see the module docs). `None` only when
/// NOTHING is applicable, which for this catalog means the body is
/// empty and even `mvfs` was weighted out — in practice never, since
/// `mvfs` keeps weight on empty bodies.
pub(crate) fn choose_op(body: &Body<f64>, d1: u32, d2: u32, tol: Tol) -> Option<OpChoice> {
    let grow = body.half_edges().count() < GROW_CAP;
    let w = |grown: u32, shrunk: u32| if grow { grown } else { shrunk };
    type Enumerate = fn(&Body<f64>, Tol) -> Vec<OpChoice>;
    type Probe = fn(&Body<f64>, Tol) -> bool;
    // (weight, enumerator, short-circuiting emptiness probe) per op
    // kind, in fixed catalog order.
    //
    // **What the roll actually needs from a row.** Its weight, and
    // whether it has any candidate at all — the list itself only for
    // the one row the roll lands on. A zero-weight row is asked
    // nothing: it adds nothing to the total and the selection loop
    // skips it, so its candidates cannot change the choice. A row
    // whose enumeration is cheap answers emptiness by building the
    // list, which is then kept for the roll; a row that carries a
    // `Some(probe)` is one whose enumeration is expensive enough that
    // building a list the roll then discards is not affordable —
    // `split_edge_candidates` re-certifies every edge and meters its
    // split point against every vertex, and the roll lands on that
    // row a small fraction of the times the row is asked. No ratio is
    // written here: it is a function of the weights below and of the
    // body, and a constant beside a table that determines it is a
    // constant nothing keeps true.
    let kinds: [(u32, Enumerate, Option<Probe>); 16] = [
        (
            if body.solids().count() < 2 {
                w(1, 0)
            } else {
                0
            },
            mvfs_candidates,
            None,
        ),
        (w(5, 0), mev_lone_candidates, None),
        (w(6, 0), mev_fan_candidates, None),
        (w(6, 0), mef_chords_candidates, None),
        (w(2, 0), mef_lone_candidates, None),
        (3, kemr_candidates, None),
        (w(3, 1), mekr_candidates, None),
        (2, kfmrh_candidates, None),
        // The fusion form, whose candidates need a multi-shell solid
        // and so exist only after `movefac` has run. Real weight for
        // the same reason `kvfs` has it: the window is narrow and a
        // modest weight would leave the row asked but almost never
        // drawn. It carries a probe because its enumeration is the
        // catalog's only `O(F²)` sweep and the window it needs is shut
        // on most steps.
        (4, kfmrh_fuse_candidates, Some(any_kfmrh_fuse)),
        (w(2, 1), mfkrh_candidates, None),
        // The shell partition — the catalog's only door to a
        // multi-shell solid, and make-direction in the shell arena, so
        // it is weighted out once the body stops growing. Its
        // candidates are the multi-component shells `mfkrh` leaves
        // behind, and finding them is a glue walk per shell, so the
        // row answers emptiness through a probe that stops at the
        // first one rather than labelling every shell.
        (w(4, 0), movefac_candidates, Some(any_movefac)),
        // The non-Euler public mutator rides along at modest weight:
        // candidates exist whenever any face carries a ring, which kemr
        // (always-on weight) produces steadily.
        (w(2, 1), ring_move_candidates, None),
        // `split_edge` is make-direction (mev's vector), so it is
        // weighted out once the body stops growing. Candidates exist
        // whenever any edge does, which is nearly always — modest
        // weight keeps it from crowding out the sites only the other
        // make ops reach.
        (w(3, 0), split_edge_candidates, Some(any_split_edge)),
        (w(2, 6), kev_candidates, None),
        (w(2, 6), kef_candidates, None),
        // kvfs candidates are rare (a solid must be exactly skeletal),
        // so give the row real weight when one exists — otherwise the
        // random arm almost never rolls it (review SHOULD-3). Teardown
        // still exercises kvfs deterministically at the end of every
        // proptest case; this weight only adds mid-sequence coverage.
        (4, kvfs_candidates, None),
    ];
    // The rows the roll can land on — weighted in, and non-empty — in
    // catalog order, so the total and the walk below are the ones the
    // eager form computed.
    let mut rows: Vec<(u32, Rolled)> = Vec::new();
    for (weight, enumerate, probe) in kinds {
        if weight == 0 {
            continue;
        }
        match probe {
            None => {
                let candidates = enumerate(body, tol);
                if !candidates.is_empty() {
                    rows.push((weight, Rolled::Built(candidates)));
                }
            }
            Some(any) => {
                if any(body, tol) {
                    rows.push((weight, Rolled::Deferred(enumerate)));
                }
            }
        }
    }
    let total: u32 = rows.iter().map(|(weight, _)| weight).sum();
    if total == 0 {
        return None;
    }
    let mut roll = d1 % total;
    for (weight, row) in rows {
        if roll < weight {
            let candidates = match row {
                Rolled::Built(candidates) => candidates,
                Rolled::Deferred(enumerate) => enumerate(body, tol),
            };
            let index = (d2 as usize) % candidates.len();
            return Some(candidates[index]);
        }
        roll -= weight;
    }
    None // unreachable: roll < total by construction
}

/// A row that survived the weight and emptiness gates, holding either
/// the candidates already built or the enumerator that will build them
/// if the roll lands here.
enum Rolled {
    Built(Vec<OpChoice>),
    Deferred(fn(&Body<f64>, Tol) -> Vec<OpChoice>),
}

/// `mvfs` needs no site — it mints a fresh solid — so its single
/// candidate exists whenever the row carries weight.
fn mvfs_candidates(_body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    vec![OpChoice::Mvfs]
}

fn mev_lone_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    empty_loops(body)
        .into_iter()
        .map(OpChoice::MevLone)
        .collect()
}

fn mef_lone_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    empty_loops(body)
        .into_iter()
        .map(OpChoice::MefLone)
        .collect()
}

fn empty_loops(body: &Body<f64>) -> Vec<LoopKey> {
    body.loops()
        .filter(|(_, l)| matches!(l.boundary, LoopBoundary::Empty { .. }))
        .map(|(k, _)| k)
        .collect()
}

/// `mev`'s fan sites, which on this walk are the STRUT sites and
/// nothing else (`he1 == he2`, the empty run).
///
/// A site with `he1 != he2` re-bases a non-empty run onto the new
/// vertex, and `mev`'s re-basing gate refuses it unless the run's
/// carriers pass through that vertex. This walk mints every vertex at
/// its own coordinates (the minting policy, [`apply`]) and every edge
/// it mints carries a certified chord, so on a generated body they
/// never do: the operator refuses, and this enumerator lists
/// applicable sites, not addressable ones. Fans themselves are still
/// built and walked — a valence-k vertex is k strut mevs — and what
/// is unreachable from here is splitting one.
///
/// **The refusal this rests on is asserted, not argued**:
/// [`assert_run_site_refuses`] runs on every `MevFan` step, at the
/// body in hand and the point about to be minted, and says why a
/// refusing op cannot be a candidate instead.
fn mev_fan_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    body.half_edges()
        .map(|(he, _)| OpChoice::MevFan(he, he))
        .collect()
}

fn mef_chords_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    let mut out = Vec::new();
    for (_, loop_data) in body.loops() {
        // loop-discard: unaudited — no arm that asks the same question of the same pair is named
        let LoopBoundary::Cycle { first } = loop_data.boundary else {
            continue;
        };
        let cycle = body.loop_cycle(first).expect("valid body: cycle closes");
        for &he1 in &cycle {
            for &he2 in &cycle {
                out.push(OpChoice::MefChords(he1, he2));
            }
        }
    }
    out
}

fn kemr_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    let mut out = Vec::new();
    for (_, edge) in body.edges() {
        let plus = body.get_half_edge(edge.he_plus).expect("half resolves");
        let minus = body.get_half_edge(edge.he_minus).expect("half resolves");
        if plus.parent_loop == minus.parent_loop {
            // Both argument orders: the side association differs.
            for (he1, he2) in [(edge.he_plus, edge.he_minus), (edge.he_minus, edge.he_plus)] {
                out.extend(Door::BOTH.map(|door| OpChoice::Kemr(he1, he2, door)));
            }
        }
    }
    out
}

fn mekr_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    let mut out = Vec::new();
    for face in body.face_views() {
        let loops: Vec<LoopKey> = face.loops().map(|(lk, ..)| lk).collect();
        for &target in &loops {
            for &ring in &face.record().rings {
                if target == ring {
                    continue;
                }
                let target_boundary = body.get_loop(target).expect("loop resolves").boundary;
                let ring_boundary = body.get_loop(ring).expect("loop resolves").boundary;
                match (target_boundary, ring_boundary) {
                    (
                        LoopBoundary::Cycle { first: t_first },
                        LoopBoundary::Cycle { first: r_first },
                    ) => {
                        let t_cycle = body.loop_cycle(t_first).expect("cycle closes");
                        let r_cycle = body.loop_cycle(r_first).expect("cycle closes");
                        for &t in &t_cycle {
                            for &r in &r_cycle {
                                out.push(OpChoice::Mekr(MekrSite::Cycles { target: t, ring: r }));
                            }
                        }
                    }
                    (LoopBoundary::Cycle { first: t_first }, LoopBoundary::Empty { .. }) => {
                        for t in body.loop_cycle(t_first).expect("cycle closes") {
                            out.push(OpChoice::Mekr(MekrSite::EmptyRing { target: t, ring }));
                        }
                    }
                    (LoopBoundary::Empty { .. }, LoopBoundary::Cycle { first: r_first }) => {
                        for r in body.loop_cycle(r_first).expect("cycle closes") {
                            out.push(OpChoice::Mekr(MekrSite::EmptyTarget { target, ring: r }));
                        }
                    }
                    (LoopBoundary::Empty { vertex: u }, LoopBoundary::Empty { vertex: w }) => {
                        if u != w {
                            out.push(OpChoice::Mekr(MekrSite::BothEmpty { target, ring }));
                        }
                    }
                }
            }
        }
    }
    out
}

fn kfmrh_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    let mut out = Vec::new();
    for (f1, face1) in body.faces() {
        for (f2, face2) in body.faces() {
            if f1 != f2 && face1.shell == face2.shell && face2.rings.is_empty() {
                out.extend(Door::BOTH.map(|door| OpChoice::Kfmrh(f1, f2, door)));
            }
        }
    }
    out
}

/// Every site of `kfmrh`'s shell-fusion form: two faces in DIFFERENT
/// shells of ONE solid, with `f2` ring-free.
///
/// The three conditions are the operator's own plan phase, in its
/// order (`crate::euler_ring`'s `kfmrh`): distinct faces, one solid
/// (`CrossSolid` is the refusal for the other case — combining bodies
/// is the boolean pipeline's combine step, not an Euler surgery), and
/// `f2` ring-free (`FaceHasRings`). Both argument orders are
/// generated: the pair is ordered, `f2` being the face that dies.
fn kfmrh_fuse_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    let mut out = Vec::new();
    for (f1, face1) in body.faces() {
        let solid1 = body
            .solid_of_face(f1)
            .expect("valid body: face and shell resolve");
        for (f2, face2) in body.faces() {
            if f1 == f2 || face1.shell == face2.shell || !face2.rings.is_empty() {
                continue;
            }
            let solid2 = body
                .solid_of_face(f2)
                .expect("valid body: face and shell resolve");
            if solid1 == solid2 {
                out.extend(Door::BOTH.map(|door| OpChoice::KfmrhFuse(f1, f2, door)));
            }
        }
    }
    out
}

/// Whether [`kfmrh_fuse_candidates`] would return anything, without
/// building it.
///
/// The cheap half is the gate: the form needs two shells in one solid,
/// so a body whose every solid holds one shell — which is every body
/// until `movefac` has run, and most bodies after — answers `false`
/// off the solid list alone and never touches the `O(F²)` sweep. The
/// sweep still runs when that gate passes, because "two shells in one
/// solid" is necessary and NOT sufficient (no face of the other shell
/// need be ring-free) and a probe that says `true` over an empty
/// enumeration would send the roll to a modulo by zero.
fn any_kfmrh_fuse(body: &Body<f64>, tol: Tol) -> bool {
    any_multi_shell_solid(body) && !kfmrh_fuse_candidates(body, tol).is_empty()
}

/// Whether any solid holds more than one shell.
fn any_multi_shell_solid(body: &Body<f64>) -> bool {
    body.solids().any(|(_, solid)| solid.shells.len() > 1)
}

/// Every shell whose incidence complex has fallen into two or more
/// connected components — the post-`mfkrh` transient `movefac` exists
/// to distribute.
///
/// A site is the shell alone: `movefac` on a `c`-component shell mints
/// `c − 1` shells, and [`OpChoice::ep_vector`] derives `c` from the body
/// it is applied to rather than carrying it in the choice.
fn movefac_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    movefac_sites(body).map(OpChoice::Movefac).collect()
}

/// Whether [`movefac_candidates`] would return anything, without
/// building it. Same iterator, stopped at the first item, so the two
/// cannot disagree about emptiness — which is what [`choose_op`]'s
/// roll needs from this row and all it needs.
///
/// The saving is the tail of the shell scan and the `Vec`: a shell
/// that answers the predicate ends the walk, and a body with no
/// multi-component shell — the common case — still pays one
/// [`shell_components`] per shell, which is the price of the
/// predicate itself.
///
/// **The shell-count gate [`any_kfmrh_fuse`] uses does not transfer
/// here, and gating on it would kill the row.** This row's candidates
/// are the multi-component shells inside a ONE-shell solid — that is
/// the post-`mfkrh` transient the partition exists to resolve, and it
/// is the state every multi-shell solid is reached THROUGH. A gate of
/// "some solid holds two shells" would answer `false` on exactly the
/// bodies this row is for. No cheaper necessary condition is
/// available either: a second component is what the glue walk
/// detects, and a face count cannot see one.
fn any_movefac(body: &Body<f64>, _tol: Tol) -> bool {
    movefac_sites(body).next().is_some()
}

fn movefac_sites(body: &Body<f64>) -> impl Iterator<Item = ShellKey> + '_ {
    let claims = LoopClaims::of(body);
    body.shells()
        .filter(move |&(shell, _)| shell_glue(body, &claims, shell).count >= 2)
        .map(|(shell, _)| shell)
}

/// The number of connected components of `shell`'s incidence complex
/// under the glue relation `movefac` partitions on
/// ([`crate::glue::face_set_glue`]).
pub(crate) fn shell_components(body: &Body<f64>, shell: ShellKey) -> usize {
    shell_glue(body, &LoopClaims::of(body), shell).count
}

/// [`shell_components`]' components themselves, as `movefac` reads
/// them: seeded in the shell's face-list order, each listing its faces
/// in that order. Component `k` is the one `movefac`'s result puts in
/// its `k`-th shell.
fn shell_component_faces(body: &Body<f64>, shell: ShellKey) -> Vec<Vec<FaceKey>> {
    let faces = &body.get_shell(shell).expect("shell resolves").faces;
    shell_glue(body, &LoopClaims::of(body), shell).components(faces)
}

/// `shell`'s glue, for a body the generator built through the
/// operators: a torn record, or a hop off the shell, panics naming it.
fn shell_glue(body: &Body<f64>, claims: &LoopClaims, shell: ShellKey) -> FaceSetComponents {
    let faces = &body.get_shell(shell).expect("shell resolves").faces;
    let glue = face_set_glue(body, claims, faces, EntityId::Shell(shell));
    assert!(
        glue.leaving.is_empty(),
        "seqgen: shell {shell:?}'s glue walk leaves it: {:?}",
        glue.leaving
    );
    glue
}

/// The re-make of `movefac(shell)`, read BEFORE the partition: `f1`,
/// the face that seeds the component the partition leaves in `shell`,
/// and one ring-free `f2` per component it moves out, in component
/// order — or `None` where a moved component has no ring-free face for
/// `kfmrh` to demote. A connected shell moves nothing and gets an empty
/// `f2` list. A shell with no faces has no component to keep; it is a
/// tier-1 defect, and this panics on it.
fn movefac_remake_sites(body: &Body<f64>, shell: ShellKey) -> Option<(FaceKey, Vec<FaceKey>)> {
    let components = shell_component_faces(body, shell);
    let (stays, moved) = components
        .split_first()
        .expect("a tier-1 shell has a face, so a component to keep");
    let f2s = moved
        .iter()
        .map(|faces| {
            faces
                .iter()
                .copied()
                .find(|&face| body.get_face(face).expect("face resolves").rings.is_empty())
        })
        .collect::<Option<Vec<_>>>()?;
    Some((stays[0], f2s))
}

fn mfkrh_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    let mut out = Vec::new();
    for (_, face) in body.faces() {
        for &ring in &face.rings {
            out.extend(Door::BOTH.map(|door| OpChoice::Mfkrh(ring, door)));
        }
    }
    out
}

/// Every genuine ring reparenting: each ring of each face, moved to
/// every OTHER same-shell face (the same-face no-op is excluded — it
/// exercises nothing). Deterministic double sweep of the face arena.
fn ring_move_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    let mut out = Vec::new();
    for (from, face) in body.faces() {
        for &ring in &face.rings {
            for (to, target) in body.faces() {
                if to != from && target.shell == face.shell {
                    out.extend(Door::BOTH.map(|door| OpChoice::RingMove(ring, to, door)));
                }
            }
        }
    }
    out
}

/// Every edge whose carrier [`split_site`] admits: the curve entry
/// must be certified (null scaffolding has nothing to split) and must
/// still describe the edge's current endpoints. A certified interval
/// is forward by construction, so an interior fraction of it is
/// definitely interior on both sides.
fn split_edge_candidates(body: &Body<f64>, tol: Tol) -> Vec<OpChoice> {
    split_edge_sites(body, tol).collect()
}

/// Whether [`split_edge_candidates`] would return anything, without
/// building it. Same iterator, stopped at the first item: the two
/// cannot disagree about emptiness, which is what [`choose_op`]'s roll
/// needs from this row and all it needs.
fn any_split_edge(body: &Body<f64>, tol: Tol) -> bool {
    split_edge_sites(body, tol).next().is_some()
}

fn split_edge_sites(body: &Body<f64>, tol: Tol) -> impl Iterator<Item = OpChoice> + '_ {
    body.edges()
        .map(|(e, _)| e)
        .filter(move |e| split_site(body, *e, tol).is_some())
        .map(OpChoice::SplitEdge)
}

/// Where in an edge's interval a split lands. **Not the midpoint.**
/// Every point this generator mints sits on the counter lattice
/// `(n, 0.5, 0.25)`, so the midpoint of the chord from `n` to `n + 2`
/// is vertex `n + 1`'s own point exactly: a midpoint split would
/// manufacture coordinate-coincident vertices, which `mef_chord` then
/// refuses on the zero-length chord (`StatedInterval`) and which
/// sit inside the isomorphism oracle's documented twin blind spot.
/// The nearest `f64` to `(√5 − 1)/2` is of course rational, so this
/// constant is a way of MISSING the lattice, not a proof that it
/// cannot be hit — what enforces distinctness is
/// [`split_site`]'s separation filter.
const SPLIT_FRACTION: f64 = geom_core::GOLDEN_SECTION;

/// `edge`'s split parameter together with the parent's OWN spec,
/// rebuilt from the certified curve — `None` when the edge is not
/// splittable.
///
/// **Why the re-certification is an assertion.** `split_edge`
/// certifies both children against the CURRENT endpoint points, so a
/// carrier its own endpoint left is one it refuses on — and tier 1
/// does not constrain such a carrier and the isomorphism oracle
/// ignores carriers, so nothing else in this lane would see one. No
/// op this walk applies leaves one: `mev`'s fan site refuses to move a
/// run its chords do not follow, and every `kev` goes through the
/// describing door with [`chord_redescriptions`], which states the
/// merged members where they land. So the parent's certificate is
/// re-derived here through [`geom_brep::EdgeCurve::recertify`] — the
/// door `split_edge` and tier 3 certify through — and
/// ASSERTED rather than filtered on, over every edge this is asked
/// about: all of them where [`split_edge_candidates`] builds the list,
/// and the edges up to the first splittable one where
/// [`any_split_edge`] only asks whether there is one. A stale carrier
/// there is a walk that left one behind.
///
/// **Why the spec comes back with it.** `split_edge` is the only
/// catalog member that REPLACES existing geometry rather than only
/// minting: the parent survives as the first child, carrying the
/// `[t₀, t]` restriction. The inverse kill merges the parent back over
/// the whole original span, so the captured spec is what it hands the
/// describing door to complete the inverse — exactly, for any
/// carrier (the self-loop circles `mef_chord` mints included), which
/// a `line_between` guess would not be.
fn split_site(body: &Body<f64>, edge: EdgeKey, tol: Tol) -> Option<(f64, EdgeCurveSpec<f64>)> {
    let curve = body.proven_edge(edge).certified()?;
    let (start, end) = body.edge_vertices(edge)?;
    let p0 = *body.get_point(body.get_vertex(start)?.point)?;
    let p1 = *body.get_point(body.get_vertex(end)?.point)?;
    let band = Band::linear(tol).ok()?;
    if let Err(error) = curve.recertify(
        p0,
        p1,
        |k| body.get_surface(k).cloned(),
        crate::edge_wedge_reach(body, edge, band)?.bounds(),
        band,
        geom_brep::NurbsLane::certified(),
    ) {
        panic!("edge {edge:?} carries a carrier its own endpoints left: {error:?}");
    }
    let (t0, t1) = curve.params();
    let t = SPLIT_FRACTION.mul_add(t1 - t0, t0);
    // **The generator's coordinate-distinctness policy, enforced.**
    // Every OTHER minting op takes its point from the counter, which
    // makes distinctness free; a split point is derived from GEOMETRY,
    // so two edges over the same pair of points mint the same point —
    // two self-loops at one vertex (identical stated circles), or two
    // parallel edges over one vertex pair. The
    // separation must be DEFINITE, not merely bitwise: two such splits
    // land one ulp apart, and `mef_chord` then refuses their chord as
    // an unmeterable zero-length carrier. Same metering the chord
    // sugar uses, so a candidate that passes here cannot poison one.
    // It is also what keeps the distinct-coordinate minting policy
    // true of the one op whose point comes from GEOMETRY rather than
    // the counter — the policy [`mev_fan_candidates`] reads to know
    // its run sites refuse, and the irreversible-`kev` taxonomy reads
    // to know its fan merges have no re-make.
    //
    // Raw `Decide::sign_within` rather than the `k_stats` funnel, and
    // the rule genuinely does not bite here (`boolean/ops.rs` records
    // why the bypass was retired in kernel code): this is a
    // TEST-SUPPORT generator over `Body<f64>` only, never instantiated
    // at the recording scalar, so there is no K row to misattribute —
    // and the decision is a candidate filter, not a kernel predicate
    // any output depends on.
    let minted = curve.carrier().eval(t);
    if body.vertex_points().map(|(_, p)| p).any(|p| {
        !matches!(
            p.distance(minted).sign_within(band).map(|d| d.sign),
            Ok(Sign::Positive)
        )
    }) {
        return None;
    }
    Some((
        t,
        EdgeCurveSpec {
            description: curve.restated_description(),
            carrier: curve.stored_carrier().clone(),
            param_start: t0,
            param_end: t1,
        },
    ))
}

fn kev_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    body.half_edges()
        .filter(|&(he, he_data)| body.half_edge_end(he) != Some(he_data.start))
        .map(|(he, _)| OpChoice::Kev(he))
        .collect()
}

/// A describing kill's list: each merged member with its spec.
type Redescriptions = Vec<(EdgeKey, EdgeCurveSpec<f64>)>;

/// What this walk hands [`Body::kev_describing`](crate::construction::Construct::kev_describing) when it kills `he`:
/// every merged member ([`Body::kev_merged_members`](crate::construction::Construct::kev_merged_members)), re-described as
/// the straight chord between the endpoints the merge gives it — or,
/// where the merge closes it onto one point, the unit circle stated
/// there ([`crate::test_support_fixtures::unit_circle_from`]).
///
/// **Why every member and not only the ones that need it.** On the
/// counter lattice two distinct vertices never share a point, so a
/// member's stored carrier, pinned to the dying vertex's point, never
/// describes it at the survivor's: the keys-only [`Body::kev`](crate::construction::Construct::kev) names
/// every certified member here
/// ([`crate::EulerOpError::MergeRebasesCarriers`]). Re-describing them
/// is the walk speaking as the modeler, which is what a describing kill
/// is for, and it keeps every carrier the walk leaves behind certified
/// against its own endpoints — which is what lets [`split_site`] and
/// [`assert_run_site_refuses`] assert coherence rather than filter on
/// it. What the walk does NOT list is drawn separately, on a clone
/// ([`assert_unlisted_members_answer_to_the_gate`]).
fn chord_redescriptions(
    body: &Body<f64>,
    he: HalfEdgeKey,
) -> (Vec<MergedMember<f64>>, Redescriptions) {
    let members = body
        .kev_merged_members(he)
        .expect("valid body: a kev site's merged fan resolves");
    let chords = members.iter().map(chord_of).collect();
    (members, chords)
}

/// [`chord_redescriptions`] over a body that need not be valid: `None`
/// where [`Body::kev_merged_members`](crate::construction::Construct::kev_merged_members) refuses. Its caller is
/// `review_d18`'s kill through either door.
pub(crate) fn try_chord_redescriptions(
    body: &Body<f64>,
    he: HalfEdgeKey,
) -> Option<Redescriptions> {
    let members = body.kev_merged_members(he).ok()?;
    Some(members.iter().map(chord_of).collect())
}

/// One member's chord where the merge lands it (see
/// [`chord_redescriptions`]).
fn chord_of(member: &MergedMember<f64>) -> (EdgeKey, EdgeCurveSpec<f64>) {
    let bits = |p: Point3<f64>| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    let spec = if bits(member.start) == bits(member.end) {
        crate::test_support_fixtures::unit_circle_from(member.start)
    } else {
        EdgeCurveSpec::line_between(member.start, member.end)
    };
    (member.edge, spec)
}

/// **The keys-only kill under fuzz.** Every edge this walk mints is
/// certified, so a kill with a non-empty merged fan has a certified
/// member and [`Body::kev`](crate::construction::Construct::kev) must refuse it, naming every member in orbit
/// order ([`crate::EulerOpError::MergeRebasesCarriers`]); a kill with
/// an empty fan it must take. Asked on a clone, beside the describing
/// kill the walk applies — the shape [`assert_run_site_refuses`] has for
/// `mev`.
fn assert_keys_only_kill_answers(body: &Body<f64>, he: HalfEdgeKey, members: &[MergedMember<f64>]) {
    let got = body.clone().kev(he).map(|_| ());
    if members.is_empty() {
        assert_eq!(got, Ok(()), "kev({he:?}) merges no fan and must kill");
    } else {
        let edges = members.iter().map(|m| m.edge).collect();
        assert_eq!(
            got,
            Err(crate::EulerOpError::MergeRebasesCarriers { edges }),
            "kev({he:?}) merges certified members and must refuse, naming each"
        );
    }
}

/// **The describing kill's unlisted-member gate under fuzz.** The walk
/// lists every merged member, so this draws a subset to leave unlisted
/// — at least one, from the lattice counter, so a replayed stream
/// draws the same — and asks [`Body::kev_describing`](crate::construction::Construct::kev_describing) on a clone.
/// Oracle: each unlisted member's stored carrier re-certified at the
/// endpoints the merge gives it, straight through
/// [`geom_brep::EdgeCurve::recertify`]; the first that fails, in orbit
/// order, is named [`crate::EulerOpError::RebasedCarrier`], and with
/// none failing the kill goes through. (On the counter lattice every
/// unlisted member fails; the oracle does not assume it.)
fn assert_unlisted_members_answer_to_the_gate(
    body: &Body<f64>,
    he: HalfEdgeKey,
    members: &[MergedMember<f64>],
    chords: &[(EdgeKey, EdgeCurveSpec<f64>)],
    draw: u32,
    tol: Tol,
) {
    if members.is_empty() {
        return;
    }
    let forced = draw as usize % members.len();
    let unlisted = |i: usize| i == forced || (draw >> (i % 32)) & 1 == 1;
    let listed: Vec<(EdgeKey, EdgeCurveSpec<f64>)> = chords
        .iter()
        .enumerate()
        .filter(|&(i, _)| !unlisted(i))
        .map(|(_, entry)| entry.clone())
        .collect();
    let band = Band::linear(tol).expect("the walk's band is valid");
    let expected = members
        .iter()
        .enumerate()
        .filter(|&(i, _)| unlisted(i))
        .map(|(_, m)| m)
        .find(|m| {
            body.proven_edge(m.edge)
                .certified()
                .expect("the walk mints no null edge")
                .recertify(
                    m.start,
                    m.end,
                    |k| body.get_surface(k).cloned(),
                    crate::edge_wedge_reach(body, m.edge, band)
                        .expect("the walk mints no null edge")
                        .bounds(),
                    band,
                    geom_brep::NurbsLane::certified(),
                )
                .is_err()
        })
        .map(|m| m.edge);
    let got = body.clone().kev_describing(he, &listed, tol).map(|_| ());
    match expected {
        Some(edge) => assert!(
            matches!(got, Err(crate::EulerOpError::RebasedCarrier { edge: e, .. }) if e == edge),
            "kev_describing({he:?}) leaving {edge:?} unlisted must refuse it: {got:?}"
        ),
        None => assert_eq!(got, Ok(()), "every unlisted member passes where it lands"),
    }
}

fn kef_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    let mut out = Vec::new();
    for (he, he_data) in body.half_edges() {
        let mate = body.mate(he).expect("valid body: mate resolves");
        let mate_loop = body.get_half_edge(mate).expect("half resolves").parent_loop;
        if mate_loop == he_data.parent_loop {
            continue;
        }
        let dying_face = body
            .get_loop(he_data.parent_loop)
            .expect("loop resolves")
            .face;
        let mate_face = body.get_loop(mate_loop).expect("loop resolves").face;
        if dying_face == mate_face {
            continue;
        }
        if !body
            .get_face(dying_face)
            .expect("face resolves")
            .rings
            .is_empty()
        {
            continue;
        }
        out.extend(Door::BOTH.map(|door| OpChoice::Kef(he, door)));
    }
    out
}

fn kvfs_candidates(body: &Body<f64>, _tol: Tol) -> Vec<OpChoice> {
    body.solids()
        .filter(|&(solid, _)| is_skeletal(body, solid))
        .map(|(solid, _)| OpChoice::Kvfs(solid))
        .collect()
}

/// `true` iff the solid is exactly the skeletal `mvfs` state.
fn is_skeletal(body: &Body<f64>, solid: SolidKey) -> bool {
    let [shell] = body.shells_of_solid(solid).expect("solid resolves")[..] else {
        return false;
    };
    let [face] = body.get_shell(shell).expect("shell resolves").faces[..] else {
        return false;
    };
    let face_data = body.get_face(face).expect("face resolves");
    face_data.rings.is_empty()
        && matches!(
            body.get_loop(face_data.outer)
                .expect("loop resolves")
                .boundary,
            LoopBoundary::Empty { .. }
        )
}

/// Distinct coordinates for the vertex-minting ops, from a caller-owned
/// counter.
fn next_point(counter: &mut u32) -> Point3<f64> {
    *counter += 1;
    Point3::new(f64::from(*counter), 0.5, 0.25)
}

/// `true` iff `edge`'s stored certificate still re-derives against its
/// own endpoints — the at-rest question [`split_site`] asks of a split
/// candidate, asked here of a fan site's moved run.
fn carrier_is_coherent(body: &Body<f64>, edge: EdgeKey, tol: Tol) -> bool {
    let Some(view) = body.edge(edge) else {
        return false;
    };
    let Some((start, end)) = body.edge_vertices(edge) else {
        return false;
    };
    let (Some(p0), Some(p1)) = (
        body.get_vertex(start).and_then(|v| body.get_point(v.point)),
        body.get_vertex(end).and_then(|v| body.get_point(v.point)),
    ) else {
        return false;
    };
    let (Some(curve), Ok(band)) = (view.certified(), Band::linear(tol)) else {
        return false;
    };
    let Some(reach_read) = crate::edge_wedge_reach(body, edge, band) else {
        return false;
    };
    let reach = reach_read.bounds();
    curve
        .recertify(
            *p0,
            *p1,
            |k| body.get_surface(k).cloned(),
            reach,
            band,
            geom_brep::NurbsLane::certified(),
        )
        .is_ok()
}

/// **The re-basing gate under fuzz**, at the site
/// [`mev_fan_candidates`] narrowed away.
///
/// That enumerator offers strut sites only, and its reason is a CLAIM
/// about every body this walk builds: a run site's chords never reach a
/// freshly minted point, so the certified door refuses it. The claim is
/// checked here, on the body in hand and at the very point about to be
/// minted, rather than left standing in prose — so the narrowing and
/// the refusal it rests on move together.
///
/// **Why the run sites are not candidates instead.** A candidate is an
/// op the walk APPLIES: `apply` unwraps it, the E–P ledger adds its
/// Euler vector, [`roundtrip`] re-makes it, and the pinned selection
/// fingerprint counts it. An op that refuses does none of those and
/// would have to be excluded from each in turn, and what the walk would
/// learn from applying it is exactly what this assertion already says.
///
/// The moved edge's carrier is asserted coherent first: the gate
/// carries a carrier that ALREADY missed its endpoint
/// (`euler`'s `certify_rebased_run`), so this assertion would read
/// nothing on one, and no op this walk applies leaves one
/// ([`split_site`] says why).
fn assert_run_site_refuses(body: &Body<f64>, he1: HalfEdgeKey, point: Point3<f64>, tol: Tol) {
    let orbit = body.vertex_orbit(he1).expect("valid body: orbit closes");
    if orbit.len() < 2 {
        return; // valence 1: the only fan site here IS the strut
    }
    let i = orbit
        .iter()
        .position(|&h| h == he1)
        .expect("the orbit contains its own seed");
    let he2 = orbit[(i + 1) % orbit.len()];
    let edge = body.get_half_edge(he1).expect("resolves").edge;
    assert!(
        carrier_is_coherent(body, edge, tol),
        "edge {edge:?} carries a carrier its own endpoints left"
    );
    let err = body
        .clone()
        .mev_line(MevSite::Fan { he1, he2 }, point, tol)
        .expect_err("a run site at a freshly minted point must refuse");
    assert!(
        matches!(err, crate::EulerOpError::RebasedCarrier { edge: e, .. } if e == edge),
        "the run site refused, but not for its moved run: {err:?}"
    );
}

/// `mef` at `site` with the walk's curve: the chord sugar's line between
/// two vertices, or at one vertex the unit circle stated from it, so a
/// self-loop the walk makes is a closed edge with a carrier, which every
/// later op reads.
fn mef_stated(body: &mut Body<f64>, site: MefSite, tol: Tol) -> crate::euler::MefCreated {
    let start = |he| body.get_half_edge(he).unwrap().start;
    let one = match site {
        MefSite::Chords { he1, he2 } => (start(he1) == start(he2)).then(|| start(he1)),
        MefSite::Lone { r#loop } => match body.get_loop(r#loop).unwrap().boundary {
            crate::LoopBoundary::Empty { vertex } => Some(vertex),
            crate::LoopBoundary::Cycle { .. } => None,
        },
    };
    match one {
        Some(v) => {
            let p = crate::readback::vertex_point(body, v).unwrap();
            body.mef(
                site,
                crate::test_support_fixtures::unit_circle_from(p),
                crate::euler::FaceSurface::Inherit,
                tol,
            )
            .unwrap()
        }
        None => body.mef_chord(site, tol).unwrap(),
    }
}

/// `mekr` at `site` with the walk's curve, as [`mef_stated`] states it
/// ([`crate::review_d18::mekr_site_chord`]).
fn mekr_stated(
    body: &mut Body<f64>,
    site: crate::euler_ring::MekrSite,
    tol: Tol,
) -> crate::euler_ring::MekrResult {
    let chord = crate::review_d18::mekr_site_chord(body, site).unwrap();
    body.mekr(site, chord, tol).unwrap()
}

/// Executes one choice. Panics on operator errors: [`choose_op`] only
/// returns applicable sites, so an error here is a bug in either the
/// enumeration or the operator.
pub(crate) fn apply(body: &mut Body<f64>, choice: OpChoice, counter: &mut u32, tol: Tol) {
    match choice {
        OpChoice::Mvfs => {
            body.mvfs(
                next_point(counter),
                geom_brep::FaceSense::of_same_sense(GENERATOR_SENSE),
            )
            .unwrap();
        }
        OpChoice::MevLone(l) => {
            body.mev_line(MevSite::Lone { r#loop: l }, next_point(counter), tol)
                .unwrap();
        }
        OpChoice::MevFan(he1, he2) => {
            let point = next_point(counter);
            assert_run_site_refuses(body, he1, point, tol);
            body.mev_line(MevSite::Fan { he1, he2 }, point, tol)
                .unwrap();
        }
        OpChoice::MefChords(he1, he2) => {
            mef_stated(body, MefSite::Chords { he1, he2 }, tol);
        }
        OpChoice::MefLone(l) => {
            mef_stated(body, MefSite::Lone { r#loop: l }, tol);
        }
        OpChoice::Kemr(he1, he2, door) => {
            kemr_by(body, he1, he2, door, tol);
        }
        OpChoice::Mekr(site) => {
            mekr_stated(body, site, tol);
        }
        OpChoice::Kfmrh(f1, f2, door) | OpChoice::KfmrhFuse(f1, f2, door) => {
            kfmrh_by(body, f1, f2, door, tol);
        }
        OpChoice::Mfkrh(ring, door) => {
            mfkrh_plug_by(body, ring, door, tol);
        }
        OpChoice::Movefac(shell) => {
            body.movefac(shell).unwrap();
        }
        OpChoice::Kev(he) => {
            let (members, chords) = chord_redescriptions(body, he);
            assert_keys_only_kill_answers(body, he, &members);
            assert_unlisted_members_answer_to_the_gate(body, he, &members, &chords, *counter, tol);
            body.kev_describing(he, &chords, tol).unwrap();
        }
        OpChoice::Kef(he, door) => {
            kef_by(body, he, door, tol);
        }
        OpChoice::Kvfs(solid) => {
            body.kvfs(solid).unwrap();
        }
        OpChoice::RingMove(ring, to_face, door) => {
            ring_move_by(body, ring, to_face, door, tol);
        }
        OpChoice::SplitEdge(e) => {
            let (t, _) =
                split_site(body, e, tol).expect("a split candidate has a splittable carrier");
            body.split_edge(e, t, tol).unwrap();
        }
    }
}

/// The shell [`roundtrip`] must re-partition to invert a shell fusion
/// of `f1` and `f2` — `f1`'s shell — or `None` when the site is one
/// the three-op re-make does not land back on (module docs).
///
/// Both conditions are read BEFORE the kill, from the same arena the
/// operator's plan phase reads:
///
/// - **Each side is one component.** `movefac` re-splits into every
///   component it finds, so a multi-component side would come back as
///   several shells rather than the one it was.
/// - **`f2`'s shell is its solid's LAST.** The fusion `retain`s it out
///   of the solid's shell list and the re-make appends the replacement
///   at the end, so anywhere else the shell ORDER changes — which the
///   canonical form compares positionally (`crate::iso`'s honest
///   limits).
fn fusion_remake_shell(body: &Body<f64>, f1: FaceKey, f2: FaceKey) -> Option<ShellKey> {
    let shell1 = body.get_face(f1)?.shell;
    let shell2 = body.get_face(f2)?.shell;
    let claims = LoopClaims::of(body);
    if shell_glue(body, &claims, shell1).count != 1 || shell_glue(body, &claims, shell2).count != 1
    {
        return None;
    }
    let solid = body.get_shell(shell2)?.solid;
    (body.shells_of_solid(solid)?.last() == Some(&shell2)).then_some(shell1)
}

/// What [`roundtrip`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoundtripOutcome {
    /// Op and inverse ran; canonical form was asserted restored.
    Done,
    /// The choice was one of the documented sites with no re-make
    /// (module docs); nothing was executed.
    SkippedIrreversible,
}

/// Executes `choice` followed by its exact inverse (make ∘ kill) or by
/// the derived re-make (kill ∘ make), asserting that the canonical form
/// is restored. The body nets zero change up to isomorphism.
pub(crate) fn roundtrip(
    body: &mut Body<f64>,
    choice: OpChoice,
    counter: &mut u32,
    tol: Tol,
) -> RoundtripOutcome {
    let before = canonical_form(body);
    match choice {
        // ---- make ∘ kill: the created keys address the inverse. ----
        OpChoice::Mvfs => {
            let created = body
                .mvfs(
                    next_point(counter),
                    geom_brep::FaceSense::of_same_sense(GENERATOR_SENSE),
                )
                .unwrap();
            body.kvfs(created.solid).unwrap();
        }
        OpChoice::MevLone(l) => {
            let created = body
                .mev_line(MevSite::Lone { r#loop: l }, next_point(counter), tol)
                .unwrap();
            body.kev(created.he_plus).unwrap();
        }
        OpChoice::MevFan(he1, he2) => {
            let created = body
                .mev_line(MevSite::Fan { he1, he2 }, next_point(counter), tol)
                .unwrap();
            body.kev(created.he_plus).unwrap();
        }
        OpChoice::MefChords(he1, he2) => {
            let created = mef_stated(body, MefSite::Chords { he1, he2 }, tol);
            body.kef(created.he_minus).unwrap();
        }
        OpChoice::MefLone(l) => {
            let created = mef_stated(body, MefSite::Lone { r#loop: l }, tol);
            body.kef(created.he_minus).unwrap();
        }
        OpChoice::Mekr(site) => {
            let created = mekr_stated(body, site, tol);
            body.kemr(created.he_plus, created.he_minus).unwrap();
        }
        OpChoice::Mfkrh(ring, door) => {
            let old_face = body.get_loop(ring).expect("ring resolves").face;
            let created = mfkrh_plug_by(body, ring, door, tol);
            kfmrh_by(body, old_face, created.face, door, tol);
        }
        OpChoice::RingMove(ring, to_face, door) => {
            // Self-paired: move there, move back. Exact up to ring-list
            // order, which the canonical form sorts away (iso docs).
            let old_face = body.get_loop(ring).expect("ring resolves").face;
            ring_move_by(body, ring, to_face, door, tol);
            ring_move_by(body, ring, old_face, door, tol);
        }
        OpChoice::SplitEdge(e) => {
            // The inverse is a kill that re-describes: `split_edge`
            // replaced the parent's description with the `[t₀, t]`
            // child, so the kill that merges the parent back over the
            // whole span hands it the parent's own spec (see
            // `split_site`), and topology and geometry come back in one
            // step.
            let (t, spec) =
                split_site(body, e, tol).expect("a split candidate has a splittable carrier");
            let created = body.split_edge(e, t, tol).unwrap();
            body.kev_describing(created.he_minus, &[(e, spec)], tol)
                .unwrap();
        }
        // ---- kill ∘ make: the re-make site is derived pre-kill. ----
        OpChoice::Kemr(he1, he2, door) => {
            let he1_next = body.get_half_edge(he1).expect("resolves").next;
            let he2_next = body.get_half_edge(he2).expect("resolves").next;
            let old_loop = body.get_half_edge(he1).expect("resolves").parent_loop;
            let ring_side_empty = he1_next == he2;
            let old_side_empty = he2_next == he1;
            let result = kemr_by(body, he1, he2, door, tol);
            let site = match (ring_side_empty, old_side_empty) {
                (false, false) => MekrSite::Cycles {
                    target: he2_next,
                    ring: he1_next,
                },
                (true, false) => MekrSite::EmptyRing {
                    target: he2_next,
                    ring: result.ring,
                },
                (false, true) => MekrSite::EmptyTarget {
                    target: old_loop,
                    ring: he1_next,
                },
                (true, true) => MekrSite::BothEmpty {
                    target: old_loop,
                    ring: result.ring,
                },
            };
            mekr_stated(body, site, tol);
        }
        OpChoice::Kfmrh(f1, f2, door) => kfmrh_then_plug(body, f1, f2, door, tol),
        OpChoice::KfmrhFuse(f1, f2, door) => {
            // The fusion is two surgeries at once, so its re-make is
            // three ops: `mfkrh` re-promotes the demoted ring, and
            // `movefac` re-mints the shell the fusion killed by
            // re-partitioning the complex that promotion just
            // disconnected again. Exact on the sites the module docs
            // name; the rest report the skip.
            let Some(surviving_shell) = fusion_remake_shell(body, f1, f2) else {
                return RoundtripOutcome::SkippedIrreversible;
            };
            kfmrh_then_plug(body, f1, f2, door, tol);
            body.movefac(surviving_shell).unwrap();
        }
        OpChoice::Movefac(shell) => {
            // The fusion arm above run backwards: `kfmrh` fuses each
            // minted shell back into `shell`, and `mfkrh` re-promotes
            // the face that fusion demoted. Every fusion keeps `shell`
            // and kills a minted one, which `movefac` appended after
            // every shell the solid already held, so the solid's shell
            // list comes back as it was. The sites are read before the
            // partition, since a skip decided afterwards would leave
            // the body mutated.
            let Some((f1, f2s)) = movefac_remake_sites(body, shell) else {
                return RoundtripOutcome::SkippedIrreversible;
            };
            let minted = body.movefac(shell).unwrap();
            assert_eq!(
                minted.len(),
                f2s.len() + 1,
                "movefac minted a shell per moved component"
            );
            for (&f2, &shell2) in f2s.iter().zip(&minted[1..]) {
                assert_eq!(
                    body.get_face(f2).expect("face resolves").shell,
                    shell2,
                    "the re-make site {f2:?} moved with its component",
                );
                kfmrh_then_plug(body, f1, f2, Door::KeysOnly, tol);
            }
        }
        OpChoice::Kvfs(solid) => {
            // Record the lone vertex's coordinates for the re-make.
            let shell = body.shells_of_solid(solid).expect("resolves")[0];
            let face = body.get_shell(shell).expect("resolves").faces[0];
            let outer = body.get_face(face).expect("resolves").outer;
            let LoopBoundary::Empty { vertex } = body.get_loop(outer).expect("resolves").boundary
            else {
                panic!("kvfs candidate must be skeletal");
            };
            let point = body.get_vertex(vertex).expect("resolves").point;
            let coords = *body.get_point(point).expect("resolves");
            body.kvfs(solid).unwrap();
            body.mvfs(coords, geom_brep::FaceSense::of_same_sense(GENERATOR_SENSE))
                .unwrap();
        }
        OpChoice::Kev(he) => {
            let he_data = body.get_half_edge(he).expect("resolves").clone();
            let mate = body.mate(he).expect("mate resolves");
            let mate_data = body.get_half_edge(mate).expect("resolves").clone();
            let (b, d) = (he_data.next, mate_data.next);
            let w = mate_data.start;
            let w_coords = *body
                .get_point(body.get_vertex(w).expect("resolves").point)
                .expect("resolves");
            if b != mate {
                // A fan merges. Every re-make is a `mev` that moves that
                // fan back onto a vertex at `w_coords`, and `mev`'s
                // re-basing gate refuses to put an edge on a vertex its
                // chord does not run to — which is what the merge makes
                // true of every merged member, re-described to run to
                // the survivor (module docs).
                return RoundtripOutcome::SkippedIrreversible;
            }
            let l1 = he_data.parent_loop;
            body.kev(he).unwrap();
            let site = if d == he {
                MevSite::Lone { r#loop: l1 } // segment kill
            } else {
                MevSite::Fan { he1: d, he2: d } // strut kill
            };
            body.mev_line(site, w_coords, tol).unwrap();
        }
        OpChoice::Kef(he, door) => {
            let he_data = body.get_half_edge(he).expect("resolves").clone();
            let mate = body.mate(he).expect("mate resolves");
            let mate_data = body.get_half_edge(mate).expect("resolves").clone();
            let (b, d) = (he_data.next, mate_data.next);
            let l2 = mate_data.parent_loop;
            if d == mate && b != he {
                // The mate-alone site (the killed edge is necessarily a
                // self-loop). Re-makeable by one op iff the surviving
                // singleton loop is the outer of a ring-free face —
                // module docs; the re-make re-splits from the surviving
                // side, so the survivor's face must be shaped like the
                // face mef mints.
                let survivor_face = body.get_loop(l2).expect("resolves").face;
                let survivor_face_data = body.get_face(survivor_face).expect("resolves");
                if survivor_face_data.outer != l2 || !survivor_face_data.rings.is_empty() {
                    return RoundtripOutcome::SkippedIrreversible;
                }
                kef_by(body, he, door, tol);
                mef_stated(body, MefSite::Chords { he1: b, he2: b }, tol);
            } else {
                kef_by(body, he, door, tol);
                let site = if b == he && d == mate {
                    MefSite::Lone { r#loop: l2 } // self-loop pair kill
                } else if b == he {
                    MefSite::Chords { he1: d, he2: d } // circular-face kill
                } else {
                    MefSite::Chords { he1: b, he2: d } // general splice
                };
                mef_stated(body, site, tol);
            }
        }
    }
    let after = canonical_form(body);
    assert_eq!(
        before, after,
        "roundtrip failed to restore the canonical form for {choice:?}",
    );
    RoundtripOutcome::Done
}

/// Drives the body back to completely empty arenas through the kill
/// direction (the ultimate kill-hygiene check): kef/kev/kemr shrink the
/// structure, mfkrh/mekr/kfmrh resolve rings and empty-outer faces, and
/// kvfs retires each skeletal solid. Panics if no progress is possible
/// (a completeness bug) or the step cap is exceeded.
///
/// **The `*_candidates(body).first()` reads below build a list to take
/// one element, and that is deliberate.** It is the shape
/// [`choose_op`] does not use, for a reason that does not carry here:
/// these three enumerators are pointer walks over the arenas, and the
/// cost of the shape is a rounding error against what the kill ops
/// themselves cost — the whole of teardown is ~1% of this lane, and
/// making these reads lazy moved ~1% of THAT. Enumerate lazily where
/// the enumerator is expensive, which here it is not.
pub(crate) fn teardown(body: &mut Body<f64>, tol: Tol) {
    let cap =
        10 * (body.half_edges().count() + body.faces().count() + body.vertices().count()) + 100;
    for _ in 0..cap {
        if body.solids().count() == 0 {
            assert_eq!(body.shells().count(), 0);
            assert_eq!(body.faces().count(), 0);
            assert_eq!(body.loops().count(), 0);
            assert_eq!(body.half_edges().count(), 0);
            assert_eq!(body.edges().count(), 0);
            assert_eq!(body.vertices().count(), 0);
            assert_eq!(body.points().count(), 0);
            assert_eq!(body.curves().count(), 0);
            assert_eq!(body.surface_slots().count(), 0);
            // Kill hygiene, the whole point: no provenance record
            // outlives its entity.
            assert_eq!(body.solid_provenance.len(), 0);
            assert_eq!(body.shell_provenance.len(), 0);
            assert_eq!(body.face_provenance.len(), 0);
            assert_eq!(body.loop_provenance.len(), 0);
            assert_eq!(body.half_edge_provenance.len(), 0);
            assert_eq!(body.edge_provenance.len(), 0);
            assert_eq!(body.vertex_provenance.len(), 0);
            return;
        }
        if let Some(OpChoice::Kef(he, door)) = kef_candidates(body, tol).first().copied() {
            kef_by(body, he, door, tol);
            continue;
        }
        if let Some(OpChoice::Kev(he)) = kev_candidates(body, tol).first().copied() {
            let (_, chords) = chord_redescriptions(body, he);
            body.kev_describing(he, &chords, tol).unwrap();
            continue;
        }
        if let Some(OpChoice::Kemr(he1, he2, door)) = kemr_candidates(body, tol).first().copied() {
            kemr_by(body, he1, he2, door, tol);
            continue;
        }
        // Cycle rings: promote to a face (kef will consume it next).
        if let Some(ring) = first_cycle_ring(body) {
            body.mfkrh_plug(ring, geom_brep::FaceSense::ALONG).unwrap();
            continue;
        }
        // Empty rings: absorb with mekr, then kill the fresh edge (and
        // the stranded vertex) with kev — a compound step so the
        // potential still shrinks.
        if let Some(site) = first_empty_ring_site(body) {
            let created = mekr_stated(body, site, tol);
            body.kev(created.he_plus).unwrap();
            continue;
        }
        // Extra empty-outer faces (mfkrh leftovers): fold into a
        // sibling face as an empty ring.
        if let Some((f1, f2)) = first_empty_outer_extra_face(body) {
            body.kfmrh(f1, f2).unwrap();
            continue;
        }
        if let Some(OpChoice::Kvfs(solid)) = kvfs_candidates(body, tol).first().copied() {
            body.kvfs(solid).unwrap();
            continue;
        }
        panic!("teardown stuck: no applicable kill-direction step");
    }
    panic!("teardown step cap exceeded");
}

/// The first ring with a `Cycle` boundary, in face/ring scan order.
fn first_cycle_ring(body: &Body<f64>) -> Option<LoopKey> {
    for (_, face) in body.faces() {
        for &ring in &face.rings {
            if matches!(
                body.get_loop(ring).expect("loop resolves").boundary,
                LoopBoundary::Cycle { .. }
            ) {
                return Some(ring);
            }
        }
    }
    None
}

/// A mekr site absorbing the first empty ring into a sibling loop of
/// its face.
fn first_empty_ring_site(body: &Body<f64>) -> Option<MekrSite> {
    for face in body.face_views() {
        for &ring in &face.record().rings {
            // loop-discard: unaudited — no arm that asks the same question of the same pair is
            // named
            let LoopBoundary::Empty { vertex: w } =
                body.get_loop(ring).expect("loop resolves").boundary
            else {
                continue;
            };
            // Prefer a cycle target (outer first, then other rings).
            for (target, target_data, _) in face.loops() {
                if target == ring {
                    continue;
                }
                match target_data.boundary {
                    LoopBoundary::Cycle { first } => {
                        return Some(MekrSite::EmptyRing {
                            target: first,
                            ring,
                        });
                    }
                    LoopBoundary::Empty { vertex: u } if u != w => {
                        return Some(MekrSite::BothEmpty { target, ring });
                    }
                    // loop-discard: unaudited — no arm that asks the same question of the same pair
                    // is named
                    LoopBoundary::Empty { .. } => {}
                }
            }
        }
    }
    None
}

/// An `(f1, f2)` pair where `f2` is a ring-free empty-outer face and
/// `f1` is another face of the same SOLID — `kfmrh` folds it away,
/// through the same-shell form when the sibling shares `f2`'s shell
/// and through the shell-fusion form when it does not.
///
/// **The cross-shell reach is what lets teardown finish.** `kvfs`
/// retires a solid only when it is exactly skeletal — one shell, one
/// face — so a solid that `movefac` partitioned reaches the end of
/// the kill direction as several single-face shells with no same-shell
/// sibling between them, and a same-shell-only search sticks there.
/// Fusion is the step that folds one shell into the next; the demoted
/// ring is then an empty ring, which the `mekr` + `kev` compound above
/// absorbs.
fn first_empty_outer_extra_face(body: &Body<f64>) -> Option<(FaceKey, FaceKey)> {
    for (f2, face2) in body.faces() {
        if !face2.rings.is_empty() {
            continue;
        }
        if !matches!(
            body.get_loop(face2.outer).expect("loop resolves").boundary,
            LoopBoundary::Empty { .. }
        ) {
            continue;
        }
        let solid2 = body
            .solid_of_face(f2)
            .expect("valid body: face and shell resolve");
        // Same shell first, so a body with one shell per solid takes
        // exactly the step it always took.
        let sibling = body
            .faces()
            .find(|&(f1, face1)| f1 != f2 && face1.shell == face2.shell)
            .or_else(|| {
                body.faces().find(|&(f1, _)| {
                    f1 != f2
                        && body
                            .solid_of_face(f1)
                            .expect("valid body: face and shell resolve")
                            == solid2
                })
            });
        if let Some((f1, _)) = sibling {
            return Some((f1, f2));
        }
    }
    None
}

#[cfg(test)]
mod random_op_sequences;

#[cfg(test)]
mod tests {
    use geom_core::Tol;
    use proptest::prelude::*;

    use super::*;
    use crate::fixtures::ops_holed_box;
    use crate::validate::validate;

    /// One proptest decision per step: op-kind roll, site roll, and a
    /// mode roll (every fourth mode value turns the step into a
    /// make/kill roundtrip instead of a plain op).
    type Decision = (u32, u32, u32);

    /// What one decision vector did to property (c): how many steps the
    /// mode roll SELECTED for a roundtrip, how many of those executed,
    /// and how many were skipped as documented sites with no
    /// re-make. `skippable` counts the selections that could legally skip
    /// at all — see [`RoundtripTally::skippable`].
    #[derive(Clone, Copy, Default)]
    pub(super) struct RoundtripTally {
        pub(super) selected: usize,
        pub(super) executed: usize,
        pub(super) skipped: usize,
        /// Selections [`OpChoice::may_skip_roundtrip_at`] admits.
        /// Every documented irreversible subcase lives in one of those
        /// arms of [`roundtrip`], so a selection on any other choice
        /// MUST execute — which is what bounds the skip count against
        /// the run rather than against a measured constant. For `Kev`
        /// the admission is per-SITE, so a strut or segment kill
        /// counts here as a selection that must execute.
        pub(super) skippable: usize,
    }

    impl RoundtripTally {
        pub(super) fn add(&mut self, other: Self) {
            self.selected += other.selected;
            self.executed += other.executed;
            self.skipped += other.skipped;
            self.skippable += other.skippable;
        }
    }

    /// Runs properties (a)–(d) over one decision vector and returns what
    /// it did to property (c).
    pub(super) fn run_properties(decisions: &[Decision]) -> Result<RoundtripTally, TestCaseError> {
        let mut body = Body::<f64>::new();
        let mut ledger = Ledger::default();
        let mut counter = 0_u32;
        let mut tally = RoundtripTally::default();
        for &(d1, d2, d3) in decisions {
            let Some(choice) = choose_op(&body, d1, d2, Tol::witness()) else {
                return Err(TestCaseError::fail("no applicable op (kernel bug)"));
            };
            if d3 % 4 == 0 {
                // Property (c): op ∘ exact inverse nets nothing. The
                // site classification is read BEFORE the roundtrip,
                // which is the only moment the pre-kill neighbourhood
                // exists.
                let may_skip = choice.may_skip_roundtrip_at(&body);
                tally.selected += 1;
                if may_skip {
                    tally.skippable += 1;
                }
                if roundtrip(&mut body, choice, &mut counter, Tol::witness())
                    == RoundtripOutcome::Done
                {
                    tally.executed += 1;
                } else {
                    // Every documented no-re-make subcase sits in an
                    // arm [`OpChoice::may_skip_roundtrip`] names. A
                    // skip anywhere else is property (c) quietly
                    // ceasing to run, not a case the design excuses.
                    prop_assert!(
                        may_skip,
                        "roundtrip skipped {:?}, which has no documented \
                         no-re-make subcase at this site",
                        choice
                    );
                    tally.skipped += 1;
                }
                // The ledger is unchanged by a balanced pair.
            } else {
                let delta = choice.ep_vector(&body);
                apply(&mut body, choice, &mut counter, Tol::witness());
                ledger.apply(delta);
            }
            // Property (a): tier-1 validity after every op. (The debug
            // postconditions inside each op already asserted this along
            // the way, including mid-roundtrip; this is the explicit
            // end-of-step check.)
            prop_assert_eq!(validate(&body), Ok(()), "after {:?}", choice);
            // Property (b): the E–P ledger matches the derived counts
            // at every step.
            if let Err(msg) = ledger.check(&body) {
                return Err(TestCaseError::fail(format!("after {choice:?}: {msg}")));
            }
        }
        // Property (d): everything built can be killed back to nothing;
        // arenas AND provenance maps end empty (asserted inside).
        teardown(&mut body, Tol::witness());
        Ok(tally)
    }

    /// Issue #60, distilled: the shrunken proptest vector whose final
    /// step is a `kef` make/kill roundtrip on a degenerate self-loop
    /// chain carrying two coordinate-identical detached ring twins.
    /// The kef/mef surgery restores ring ownership exactly (raw keys
    /// verified); the failure was the ISO ORACLE's scan-order tie-break
    /// leaking into the face section's outer/ring pairing (a false
    /// negative between isomorphic bodies) — fixed by the committed-
    /// label references in `dart_attachment`. Fast deterministic
    /// counterpart of the re-enabled `cc dda6d5e0…` regression entry.
    #[test]
    fn issue_60_kef_roundtrip_on_coincident_ring_twins() {
        let decisions: Vec<Decision> = vec![
            (0, 0, 14868277),
            (472887944, 3650618882, 1063284414),
            (3974652754, 53826561, 1194232959),
            (3782466455, 750708255, 4131529245),
            (1488373601, 4187241673, 3209066119),
            (2687912414, 268335096, 2031319549),
            (4224888891, 1920513483, 1450773358),
            (2822490516, 3933833678, 313172872),
            (3514019111, 1100428855, 3964918795),
            (3436239477, 3172141881, 1592581843),
            (3802339228, 1771633292, 3668445379),
            (319016958, 3829296104, 758000795),
            (325828484, 2991645150, 1544977337),
            (488374670, 2078562704, 1362431087),
            (2335041233, 1578878958, 801679061),
            (3357132999, 2384639771, 1140201813),
            (1045913028, 1493252069, 1090158457),
            (2343923927, 76525332, 740650425),
            (2655057477, 2335352993, 3173262319),
            (1340868668, 3579545898, 3421628349),
            (2695053902, 1905818496, 3424962875),
            (3658407461, 1803296621, 3777469705),
            (1666265687, 2248595257, 94376607),
            (2980353478, 2061075975, 2860288224),
        ];
        // The vector's final step IS a kef roundtrip, so this run pins
        // that the roundtrip machinery executes rather than skipping.
        assert!(run_properties(&decisions).unwrap().executed > 0);
    }

    #[test]
    fn teardown_handles_the_genus_one_acceptance_body() {
        // Deterministic teardown of the holed box: genus, rings, and 24
        // edges all unwound to nothing.
        let t = ops_holed_box(Tol::witness());
        let mut body = t.body;
        teardown(&mut body, Tol::witness());
    }

    /// `movefac`'s re-make lands back on the body it partitioned: on a
    /// shell of three components (two fusions, two promotions), and on
    /// a two-component shell that is NOT its solid's last — the site
    /// where a fusion that kept the minted shell instead of `shell`
    /// would move the shell order the canonical form compares
    /// positionally. [`roundtrip`] asserts the canonical form itself.
    #[test]
    fn movefac_roundtrip_restores_the_partitioned_shell() {
        let tol = Tol::witness();
        let mut counter = 0_u32;

        let (mut body, shell, _, _) = crate::fixtures::detached_digons(2);
        assert_eq!(shell_components(&body, shell), 3, "three components");
        let choice = OpChoice::Movefac(shell);
        assert!(!choice.may_skip_roundtrip_at(&body), "the site is found");
        assert_eq!(
            roundtrip(&mut body, choice, &mut counter, tol),
            RoundtripOutcome::Done,
            "the three-component shell round-trips",
        );
        assert_eq!(
            validate(&body),
            Ok(()),
            "tier 1 after the three-component re-make"
        );

        let (mut body, shell, seed, promoted) = crate::fixtures::detached_digons(2);
        body.movefac(shell).unwrap();
        let ring = body.kfmrh(seed, promoted[0]).unwrap().ring;
        body.mfkrh_plug(ring, geom_brep::FaceSense::ALONG).unwrap();
        let solid = body.get_shell(shell).unwrap().solid;
        let shells = body.shells_of_solid(solid).unwrap().to_vec();
        assert_eq!(shells.len(), 2, "two shells");
        assert_eq!(shells[0], shell, "the partitioned shell is not the last");
        assert_eq!(shell_components(&body, shell), 2, "two components");
        assert_eq!(
            roundtrip(&mut body, OpChoice::Movefac(shell), &mut counter, tol),
            RoundtripOutcome::Done,
            "the shell ahead of another round-trips",
        );
        assert_eq!(
            validate(&body),
            Ok(()),
            "tier 1 after the re-make ahead of a shell"
        );

        // c = 3 ahead of a shell: the one body found where a fusion
        // that keeps a minted shell goes red with more than one fusion.
        let (mut body, shell, seed, promoted) = crate::fixtures::detached_digons(3);
        body.movefac(shell).unwrap();
        for &face in &promoted[..2] {
            let ring = body.kfmrh(seed, face).unwrap().ring;
            body.mfkrh_plug(ring, geom_brep::FaceSense::ALONG).unwrap();
        }
        let solid = body.get_shell(shell).unwrap().solid;
        let shells = body.shells_of_solid(solid).unwrap().to_vec();
        assert_eq!(shells.len(), 2, "two shells (c = 3)");
        assert_eq!(
            shells[0], shell,
            "the partitioned shell is not the last (c = 3)"
        );
        assert_eq!(
            shell_components(&body, shell),
            3,
            "three components ahead of a shell"
        );
        assert_eq!(
            roundtrip(&mut body, OpChoice::Movefac(shell), &mut counter, tol),
            RoundtripOutcome::Done,
            "the three-component shell ahead of another round-trips",
        );
        assert_eq!(
            validate(&body),
            Ok(()),
            "tier 1 after the c = 3 re-make ahead of a shell"
        );
    }

    /// Plants an empty ring on `face`: a strut off its outer cycle's
    /// first half-edge to `tip`, killed into a ring by `kemr`.
    fn plant_ring(body: &mut Body<f64>, face: FaceKey, tip: Point3<f64>) {
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("a detached digon face has a cycle outer");
        };
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: first,
                    he2: first,
                },
                tip,
                Tol::witness(),
            )
            .unwrap();
        body.kemr(strut.he_plus, strut.he_minus).unwrap();
        assert!(
            !body.get_face(face).unwrap().rings.is_empty(),
            "the ring is planted"
        );
    }

    /// The re-make's one skip: a moved component with no ring-free face
    /// for `kfmrh` to demote. One ringed face leaves the component
    /// another to demote; every face ringed is the skip, decided before
    /// the partition and announced by the classifier.
    #[test]
    fn movefac_roundtrip_demotes_a_ring_free_face_or_skips() {
        let tol = Tol::witness();
        let mut counter = 0_u32;

        let (mut body, shell, _, _) = crate::fixtures::detached_digons(2);
        let ringed = shell_component_faces(&body, shell)[1][0];
        plant_ring(&mut body, ringed, Point3::new(0.5, 5.0, 0.0));
        let (_, f2s) = movefac_remake_sites(&body, shell).expect("a ring-free face remains");
        assert_ne!(f2s[0], ringed, "the ringed face is not the demoted one");
        let choice = OpChoice::Movefac(shell);
        assert!(
            !choice.may_skip_roundtrip_at(&body),
            "one ringed face: the site is found"
        );
        assert_eq!(
            roundtrip(&mut body, choice, &mut counter, tol),
            RoundtripOutcome::Done,
            "a component with one ringed face round-trips",
        );
        assert_eq!(validate(&body), Ok(()), "tier 1 after the ringed re-make");

        let (mut body, shell, _, _) = crate::fixtures::detached_digons(2);
        let moved = shell_component_faces(&body, shell)[2].clone();
        assert_eq!(moved.len(), 2, "a digon component has two faces");
        for (i, &face) in moved.iter().enumerate() {
            plant_ring(&mut body, face, Point3::new(0.5 + i as f64, 6.0, 0.0));
        }
        let choice = OpChoice::Movefac(shell);
        assert!(
            choice.may_skip_roundtrip_at(&body),
            "every face ringed: the skip is admitted"
        );
        let before = canonical_form(&body);
        assert_eq!(
            roundtrip(&mut body, choice, &mut counter, tol),
            RoundtripOutcome::SkippedIrreversible,
            "a component with every face ringed skips",
        );
        assert_eq!(
            canonical_form(&body),
            before,
            "the skip leaves the body untouched"
        );
    }

    #[test]
    fn generator_is_deterministic_for_equal_decisions() {
        // Same decision stream ⇒ same op sequence ⇒ deep-identical
        // bodies (the D9 replay story, through the generator).
        let decisions: Vec<Decision> = (0..24_u32)
            .map(|i| (i.wrapping_mul(2_654_435_761), i.wrapping_mul(40_503), i))
            .collect();
        let build = || {
            let mut body = Body::<f64>::new();
            let mut ledger = Ledger::default();
            let mut counter = 0_u32;
            for &(d1, d2, _) in &decisions {
                let choice = choose_op(&body, d1, d2, Tol::witness()).expect("an op applies");
                let delta = choice.ep_vector(&body);
                apply(&mut body, choice, &mut counter, Tol::witness());
                ledger.apply(delta);
                assert_eq!(ledger.check(&body), Ok(()));
            }
            body
        };
        let a = build();
        let b = build();
        assert_eq!(
            crate::fixtures::deep_snapshot(&a),
            crate::fixtures::deep_snapshot(&b)
        );
    }

    /// **What op a given roll selects, pinned over a fixed stream
    /// set.** 64 deterministic decision streams of 32 steps each,
    /// replayed through [`choose_op`] and [`apply`], fingerprinted by
    /// the sequence of ops chosen. Every candidate filter in the
    /// catalog feeds this, so the pin covers the whole selection path:
    /// the weights, the catalog order, the emptiness tests, and the
    /// enumerators' order.
    ///
    /// **Why a pin and not a property.** Making enumeration lazy — or
    /// reordering a filter, or short-circuiting one — is supposed to
    /// leave the choice for a given roll alone, and nothing else here
    /// can tell: the properties hold for any distribution, and
    /// `generator_is_deterministic_for_equal_decisions` compares a run
    /// against itself, so it stays green while the walk moves under
    /// it. This is the differential the in-process comparison is not.
    ///
    /// **The constant is not a target to preserve.** It is a report of
    /// what this generator selects. If it moves, the question is
    /// whether the new distribution is the one intended: re-pin
    /// deliberately and say in the PR what moved the walk and why —
    /// never adjust a filter to bring the old number back.
    #[test]
    fn selection_is_pinned_over_a_fixed_stream_set() {
        const FINGERPRINT: u64 = 12_351_788_739_244_568_152;
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        let mut fold = |bytes: &[u8]| {
            for b in bytes {
                hash ^= u64::from(*b);
                hash = hash.wrapping_mul(0x100_0000_01b3);
            }
        };
        let mut chosen = 0_usize;
        for seed in 0..64_u32 {
            let mut x = seed.wrapping_mul(2_654_435_761).wrapping_add(12_345);
            let mut roll = || {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                x
            };
            let mut body = Body::<f64>::new();
            let mut counter = 0_u32;
            for _ in 0..32 {
                let (d1, d2) = (roll(), roll());
                let Some(choice) = choose_op(&body, d1, d2, Tol::witness()) else {
                    fold(b"NONE");
                    continue;
                };
                fold(format!("{choice:?}").as_bytes());
                apply(&mut body, choice, &mut counter, Tol::witness());
                chosen += 1;
            }
        }
        // A walk that chose nothing would fingerprint stably too.
        assert_eq!(chosen, 64 * 32, "every step should have an applicable op");
        assert_eq!(
            hash, FINGERPRINT,
            "the generator selects a different op sequence than this pin records. \
             That is a change to the DISTRIBUTION, not a test failure to paper over: \
             decide whether the new walk is the one intended, then re-pin here and say \
             in the PR what moved it.",
        );
    }
}
