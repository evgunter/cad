//! D5 provenance: persistent topological identity from birth.
//!
//! Every topology entity carries a provenance record from the moment it is
//! created — which operation created it, from which inputs. This does not
//! solve the topological naming problem, but recording identity at birth
//! is cheap and retrofitting it onto anonymous entities is nearly
//! impossible (D5 in `docs/DESIGN.md`).
//!
//! Since M1 PR 2 the record is **typed per operator**: each Euler
//! operator stamps everything it mints with its own variant carrying the
//! site (argument keys) it was applied at — [`Provenance::Mvfs`],
//! [`Provenance::Mev`], [`Provenance::Mef`], (PR 3)
//! [`Provenance::Kemr`], [`Provenance::Mekr`], and (PR 4)
//! [`Provenance::Mfkrh`]. Operators that mint nothing (`kfmrh`,
//! `ring_move`, and PR 4's `kvfs`/`kev`/`kef`) have no variant: a
//! provenance record is a **birth record**, written once when the entity
//! is created and never rewritten — a loop that `kfmrh` demotes to a
//! ring, that `mfkrh` promotes back to an outer loop, or that
//! `ring_move` reparents, keeps the record of the operation that
//! *created* it. Symmetrically, kill-direction operators **remove** the
//! records of the entities they kill (a `SecondaryMap` entry outliving
//! its entity would be a leak; the validator's bidirectional provenance
//! pass makes such leaks loud in both directions). Together with deterministic
//! minting (D9), the provenance records are the derivation's fingerprints
//! in the materialized body (D1: a `Body` is never authoritative — it is
//! the evaluation of its construction, and provenance points back at that
//! construction). Later PRs extend the variant set operator by operator;
//! M4's persistent naming builds its stable references on top. Extending
//! this enum is a compiler-guided change across every match site, per the
//! workspace's closed-enum style (D3).
//!
//! Storage shape: a `slotmap::SecondaryMap<Key, Provenance>` per entity
//! kind inside [`Body`](crate::Body), not an inline field on each entity.
//! This keeps the entity structs pure containment data (what a shape *is*)
//! with identity bookkeeping parallel to it (where it *came from*), and it
//! lets M4's naming machinery attach richer records without touching
//! entity layout. Both the raw builder API and the Euler operators record
//! a `Provenance` at every topology insertion, so an entity without
//! provenance is unrepresentable.

use crate::entity::{HalfEdgeKey, LoopKey};
use crate::euler::{MefSite, MevSite};
use crate::euler_ring::MekrSite;

/// Why a topology entity exists (D5).
///
/// The site payloads record the operator's argument keys — keys are
/// body-lineage-scoped (see [`Body`](crate::Body)), so a provenance
/// record is meaningful exactly where its entity is. The recorded keys
/// are the arguments **as they were at call time**: a kill-direction
/// record (e.g. [`Provenance::Kemr`], which kills the very half-edges it
/// was addressed by) may hold keys that no longer resolve — the record
/// is historical, not a live reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provenance {
    /// Created directly — by test scaffolding through the crate-internal
    /// raw builder (`pub(crate)` since M1 PR 5; the Euler operators are
    /// the only public construction path) — rather than by an operator.
    Primordial {
        /// A static label naming the creating context (e.g.
        /// `"test:tiny-body"`).
        op: &'static str,
    },
    /// Created by [`Body::mvfs`](crate::construction::Construct::mvfs) (which consumes
    /// nothing, so there are no argument keys to record): the skeletal
    /// body's solid, shell, face, empty loop, and lone vertex.
    Mvfs,
    /// Created by [`Body::mev`](crate::construction::Construct::mev): the new vertex, edge,
    /// and both half-edges.
    Mev {
        /// The site the operator was applied at (its argument keys).
        site: MevSite,
    },
    /// Created by [`Body::mef`](crate::construction::Construct::mef): the new face, loop,
    /// edge, and both half-edges.
    Mef {
        /// The site the operator was applied at (its argument keys).
        site: MefSite,
    },
    /// Created by [`Body::kemr`](crate::construction::Construct::kemr): the new ring loop
    /// (the only entity `kemr` mints). The recorded half-edges are the
    /// killed edge's two halves and no longer resolve (see the type
    /// docs: records are historical).
    Kemr {
        /// `kemr`'s first argument — the half whose side became this
        /// ring.
        he1: HalfEdgeKey,
        /// `kemr`'s second argument — the half whose side kept the old
        /// loop.
        he2: HalfEdgeKey,
    },
    /// Created by [`Body::mekr`](crate::construction::Construct::mekr): the new edge and
    /// both half-edges.
    Mekr {
        /// The site the operator was applied at (its argument keys).
        site: MekrSite,
    },
    /// Created by [`Body::mfkrh`](crate::construction::Construct::mfkrh): the new face (the
    /// only topology entity `mfkrh` mints — the promoted loop survives
    /// with its own birth record).
    Mfkrh {
        /// `mfkrh`'s argument — the ring promoted to the new face's
        /// outer loop. A **surviving** key, unlike [`Provenance::Kemr`]'s
        /// (the loop outlives the call), though later kills may of
        /// course retire it; records are historical either way.
        ring: LoopKey,
    },
    /// Created by [`Body::mev_null`](crate::construction::Construct::mev_null) (M3 PR 1):
    /// the new coincident vertex, the null edge, and both half-edges.
    MevNull {
        /// The site the operator was applied at (its argument keys).
        site: MevSite,
        /// The declared F9 side of the new vertex.
        new_side: crate::null::NewVertexSide,
    },
    /// Created by [`Body::split_edge`](crate::construction::Construct::split_edge) (M3
    /// PR 1): the new interior vertex, the new (second-child) edge, and
    /// both its half-edges.
    ///
    /// **The records never cycle.** Each is written as its edge's key
    /// is minted and names an edge that exists already, so each hop
    /// goes to an edge minted earlier; a graft forwards them through a
    /// one-to-one map of keys, which maps a chain onto a chain.
    ///
    /// **A copy of these records is as sound as the records.** Naming
    /// tables copy them out of a body before a kill drops them: a
    /// split's `SplitNaming::joined_lineage`, and a Boolean's
    /// `BooleanNaming::killed_lineage`, `BooleanNaming::carved_lineage`
    /// and `DiscardRow::boundary_chains`. A body holds one record per edge,
    /// written when the key is minted (here, or by a graft forwarding
    /// one) and never rewritten, and an arena never hands a key out
    /// twice; so every copied hop is the one record its edge held, a
    /// copy gives an edge no parent but its record's however often it
    /// repeats the hop, and its hops cycle only where the records do.
    /// None of them is a list of mints: each is written in kill order,
    /// which can put a child before its parent. [`split_lineage_root`]
    /// is the walk that chases the records and their copies to a root,
    /// refusing exactly where they cycle.
    SplitEdge {
        /// The edge that was split (a surviving key: it becomes the
        /// first child).
        edge: crate::entity::EdgeKey,
    },
    /// Created by [`Body::movefac`](crate::construction::Construct::movefac) (M3 PR 1):
    /// a new shell minted to re-home one connected component.
    Movefac {
        /// The shell that was partitioned.
        shell: crate::entity::ShellKey,
    },
    /// Created by
    /// [`Body::move_shells_to_new_solid`](crate::construction::Construct::move_shells_to_new_solid):
    /// a new solid minted to own shells moved out of another.
    MoveShells {
        /// The solid the shells were moved out of.
        solid: crate::entity::SolidKey,
    },
}

/// Where a record's keys go when its entity changes arena (a graft):
/// one rewrite per key kind a [`Provenance`] payload can carry.
pub(crate) trait ForwardKeys {
    fn half_edge(&mut self, k: HalfEdgeKey) -> HalfEdgeKey;
    fn loop_(&mut self, k: LoopKey) -> LoopKey;
    fn edge(&mut self, k: crate::entity::EdgeKey) -> crate::entity::EdgeKey;
    fn shell(&mut self, k: crate::entity::ShellKey) -> crate::entity::ShellKey;
    fn solid(&mut self, k: crate::entity::SolidKey) -> crate::entity::SolidKey;
}

impl Provenance {
    /// The same record with every payload key rewritten by `f` — the
    /// record an entity carries into another arena, where its source
    /// keys would name strangers.
    pub(crate) fn forwarded(&self, f: &mut impl ForwardKeys) -> Self {
        use crate::euler::{MefSite as Ef, MevSite as Ev};
        use crate::euler_ring::MekrSite as Ek;
        fn mev<F: ForwardKeys>(f: &mut F, s: Ev) -> Ev {
            match s {
                Ev::Fan { he1, he2 } => Ev::Fan {
                    he1: f.half_edge(he1),
                    he2: f.half_edge(he2),
                },
                Ev::Lone { r#loop } => Ev::Lone {
                    r#loop: f.loop_(r#loop),
                },
            }
        }
        match self {
            Self::Primordial { op } => Self::Primordial { op },
            Self::Mvfs => Self::Mvfs,
            Self::Mev { site } => Self::Mev {
                site: mev(f, *site),
            },
            Self::MevNull { site, new_side } => Self::MevNull {
                site: mev(f, *site),
                new_side: *new_side,
            },
            Self::Mef { site } => Self::Mef {
                site: match *site {
                    Ef::Chords { he1, he2 } => Ef::Chords {
                        he1: f.half_edge(he1),
                        he2: f.half_edge(he2),
                    },
                    Ef::Lone { r#loop } => Ef::Lone {
                        r#loop: f.loop_(r#loop),
                    },
                },
            },
            Self::Kemr { he1, he2 } => Self::Kemr {
                he1: f.half_edge(*he1),
                he2: f.half_edge(*he2),
            },
            Self::Mekr { site } => Self::Mekr {
                site: match *site {
                    Ek::Cycles { target, ring } => Ek::Cycles {
                        target: f.half_edge(target),
                        ring: f.half_edge(ring),
                    },
                    Ek::EmptyRing { target, ring } => Ek::EmptyRing {
                        target: f.half_edge(target),
                        ring: f.loop_(ring),
                    },
                    Ek::EmptyTarget { target, ring } => Ek::EmptyTarget {
                        target: f.loop_(target),
                        ring: f.half_edge(ring),
                    },
                    Ek::BothEmpty { target, ring } => Ek::BothEmpty {
                        target: f.loop_(target),
                        ring: f.loop_(ring),
                    },
                },
            },
            Self::Mfkrh { ring } => Self::Mfkrh {
                ring: f.loop_(*ring),
            },
            Self::SplitEdge { edge } => Self::SplitEdge {
                edge: f.edge(*edge),
            },
            Self::Movefac { shell } => Self::Movefac {
                shell: f.shell(*shell),
            },
            Self::MoveShells { solid } => Self::MoveShells {
                solid: f.solid(*solid),
            },
        }
    }
}

/// A split lineage that never reaches a root: chasing `SplitEdge`
/// birth records (or their copies) parent to parent revisited an edge.
/// A lineage is a chain of strictly older edges, so this is a corrupt
/// provenance record — a kernel bug surfaced typed, never a silently
/// chosen root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitLineageCycle {
    /// The edge whose lineage cycles.
    pub edge: crate::entity::EdgeKey,
}

impl core::fmt::Display for SplitLineageCycle {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "split lineage of edge {} cycles: its SplitEdge records never reach a root",
            self.edge
        )
    }
}

impl std::error::Error for SplitLineageCycle {}

/// **The split lineage walk**: `edge`, then the edge `parent` says it
/// was split from, and so on, until `stop` holds of a key or `parent`
/// names none. That key is the root. `stop` is asked of every key the
/// walk reaches, `edge` first, the root included, so a caller that
/// wants the chain collects it there.
///
/// `parent` is where the records are read: one body's
/// ([`Body::split_root`]), or a body's falling back to a naming table's
/// copies of the records a kill dropped (`Provenance::SplitEdge` says
/// why a copy is as sound as the records).
///
/// A walk that comes back to a key it has passed refuses, whatever
/// `parent` reads: Brent's cycle detection keeps one earlier key and
/// compares each step against it, so the walk needs no bound and no
/// memory of the chain. On a lineage that cycles, `stop` may be asked
/// of a key more than once before the walk refuses, so a `stop` that
/// answers by keys it saw on earlier walks (a memo) must answer false
/// to a key it has already been asked on this one, or it can end a
/// cycling walk at that key instead of letting it refuse.
///
/// # Errors
///
/// [`SplitLineageCycle`], carrying `edge`, where the lineage cycles.
///
/// [`Body::split_root`]: crate::Body::split_root
pub fn split_lineage_root(
    edge: crate::entity::EdgeKey,
    mut parent: impl FnMut(crate::entity::EdgeKey) -> Option<crate::entity::EdgeKey>,
    mut stop: impl FnMut(crate::entity::EdgeKey) -> bool,
) -> Result<crate::entity::EdgeKey, SplitLineageCycle> {
    let (mut at, mut mark) = (edge, edge);
    let (mut lap, mut since_mark) = (1_usize, 0_usize);
    loop {
        if stop(at) {
            return Ok(at);
        }
        let Some(up) = parent(at) else {
            return Ok(at);
        };
        if up == mark {
            return Err(SplitLineageCycle { edge });
        }
        since_mark += 1;
        if since_mark == lap {
            (mark, lap, since_mark) = (up, lap.saturating_mul(2), 0);
        }
        at = up;
    }
}

impl<T: geom_core::Real> crate::Body<T> {
    /// The edge `edge` was split from: its `SplitEdge` birth record's
    /// parent, `None` for an edge with any other record or none.
    #[must_use]
    pub fn split_parent(&self, edge: crate::entity::EdgeKey) -> Option<crate::entity::EdgeKey> {
        match self.edge_provenance_of(edge) {
            Some(Provenance::SplitEdge { edge: parent }) => Some(*parent),
            _ => None,
        }
    }

    /// The root of `edge`'s split lineage in this body
    /// ([`split_lineage_root`] over [`Self::split_parent`]): its
    /// `SplitEdge` birth records chased parent to parent until `stop`
    /// says the caller's identity boundary is reached (a name table's
    /// first named key, for the names lane) or the edge carries no split
    /// record — that edge is the root. `split_edge` keeps the parent's
    /// key for the first child and records the parent on the second, so
    /// every piece of one original edge reaches one root, and a body's
    /// loop flattening mints each edge's carrier identity from it.
    ///
    /// # Errors
    ///
    /// [`SplitLineageCycle`] on a cycling lineage.
    pub fn split_root(
        &self,
        edge: crate::entity::EdgeKey,
        stop: impl FnMut(crate::entity::EdgeKey) -> bool,
    ) -> Result<crate::entity::EdgeKey, SplitLineageCycle> {
        split_lineage_root(edge, |k| self.split_parent(k), stop)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod forwarding_rows {
    use std::collections::BTreeMap;

    use slotmap::SlotMap;

    use super::{ForwardKeys, Provenance};
    use crate::entity::{EdgeKey, HalfEdgeKey, LoopKey, ShellKey, SolidKey};
    use crate::euler::{MefSite, MevSite};
    use crate::euler_ring::MekrSite;
    use crate::null::NewVertexSide;

    /// A payload key, tagged by kind.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum K {
        He(HalfEdgeKey),
        L(LoopKey),
        E(EdgeKey),
        S(ShellKey),
        So(SolidKey),
    }

    /// Every payload key of `p`, in field order — derived here, apart
    /// from [`Provenance::forwarded`], so a slot swapped inside one of
    /// its arms reads back in the wrong position.
    fn payload(p: &Provenance) -> Vec<K> {
        let mev = |s: &MevSite| match *s {
            MevSite::Fan { he1, he2 } => vec![K::He(he1), K::He(he2)],
            MevSite::Lone { r#loop } => vec![K::L(r#loop)],
        };
        match p {
            Provenance::Primordial { .. } | Provenance::Mvfs => vec![],
            Provenance::Mev { site } | Provenance::MevNull { site, .. } => mev(site),
            Provenance::Mef { site } => match *site {
                MefSite::Chords { he1, he2 } => vec![K::He(he1), K::He(he2)],
                MefSite::Lone { r#loop } => vec![K::L(r#loop)],
            },
            Provenance::Kemr { he1, he2 } => vec![K::He(*he1), K::He(*he2)],
            Provenance::Mekr { site } => match *site {
                MekrSite::Cycles { target, ring } => vec![K::He(target), K::He(ring)],
                MekrSite::EmptyRing { target, ring } => vec![K::He(target), K::L(ring)],
                MekrSite::EmptyTarget { target, ring } => vec![K::L(target), K::He(ring)],
                MekrSite::BothEmpty { target, ring } => vec![K::L(target), K::L(ring)],
            },
            Provenance::Mfkrh { ring } => vec![K::L(*ring)],
            Provenance::SplitEdge { edge } => vec![K::E(*edge)],
            Provenance::Movefac { shell } => vec![K::S(*shell)],
            Provenance::MoveShells { solid } => vec![K::So(*solid)],
        }
    }

    /// Forwards through an injective table, or leaves every key where
    /// it is when the table is empty.
    struct Table(BTreeMap<K, K>);

    impl Table {
        fn get(&self, k: K) -> K {
            if self.0.is_empty() { k } else { self.0[&k] }
        }
    }

    impl ForwardKeys for Table {
        fn half_edge(&mut self, k: HalfEdgeKey) -> HalfEdgeKey {
            let K::He(d) = self.get(K::He(k)) else {
                panic!("the table keeps kinds")
            };
            d
        }
        fn loop_(&mut self, k: LoopKey) -> LoopKey {
            let K::L(d) = self.get(K::L(k)) else {
                panic!("the table keeps kinds")
            };
            d
        }
        fn edge(&mut self, k: EdgeKey) -> EdgeKey {
            let K::E(d) = self.get(K::E(k)) else {
                panic!("the table keeps kinds")
            };
            d
        }
        fn shell(&mut self, k: ShellKey) -> ShellKey {
            let K::S(d) = self.get(K::S(k)) else {
                panic!("the table keeps kinds")
            };
            d
        }
        fn solid(&mut self, k: SolidKey) -> SolidKey {
            let K::So(d) = self.get(K::So(k)) else {
                panic!("the table keeps kinds")
            };
            d
        }
    }

    fn keys<Key: slotmap::Key>(n: usize) -> Vec<Key> {
        let mut arena = SlotMap::<Key, ()>::with_key();
        (0..n).map(|_| arena.insert(())).collect()
    }

    /// **Every arm of [`Provenance::forwarded`] rewrites each payload
    /// key in its own slot and keeps everything else.** One record per
    /// variant and per site shape, with two distinct keys wherever a
    /// payload holds two of one kind: forwarded through an injective
    /// table, each slot holds the image of what it held; forwarded
    /// through the identity, the record comes back equal (the non-key
    /// fields, `op` and `new_side`, survive).
    #[test]
    fn every_arm_forwards_each_key_in_its_own_slot() {
        let he: Vec<HalfEdgeKey> = keys(4);
        let l: Vec<LoopKey> = keys(4);
        let e: Vec<EdgeKey> = keys(2);
        let s: Vec<ShellKey> = keys(2);
        let so: Vec<SolidKey> = keys(2);
        let mut table = Table(BTreeMap::from([
            (K::He(he[0]), K::He(he[2])),
            (K::He(he[1]), K::He(he[3])),
            (K::L(l[0]), K::L(l[2])),
            (K::L(l[1]), K::L(l[3])),
            (K::E(e[0]), K::E(e[1])),
            (K::S(s[0]), K::S(s[1])),
            (K::So(so[0]), K::So(so[1])),
        ]));
        let (h0, h1, l0, l1) = (he[0], he[1], l[0], l[1]);
        let fan = MevSite::Fan { he1: h0, he2: h1 };
        let lone = MevSite::Lone { r#loop: l0 };
        let records = [
            Provenance::Primordial { op: "row" },
            Provenance::Mvfs,
            Provenance::Mev { site: fan },
            Provenance::Mev { site: lone },
            Provenance::MevNull {
                site: fan,
                new_side: NewVertexSide::Above,
            },
            Provenance::MevNull {
                site: lone,
                new_side: NewVertexSide::Below,
            },
            Provenance::Mef {
                site: MefSite::Chords { he1: h0, he2: h1 },
            },
            Provenance::Mef {
                site: MefSite::Lone { r#loop: l0 },
            },
            Provenance::Kemr { he1: h0, he2: h1 },
            Provenance::Mekr {
                site: MekrSite::Cycles {
                    target: h0,
                    ring: h1,
                },
            },
            Provenance::Mekr {
                site: MekrSite::EmptyRing {
                    target: h0,
                    ring: l0,
                },
            },
            Provenance::Mekr {
                site: MekrSite::EmptyTarget {
                    target: l0,
                    ring: h0,
                },
            },
            Provenance::Mekr {
                site: MekrSite::BothEmpty {
                    target: l0,
                    ring: l1,
                },
            },
            Provenance::Mfkrh { ring: l0 },
            Provenance::SplitEdge { edge: e[0] },
            Provenance::Movefac { shell: s[0] },
            Provenance::MoveShells { solid: so[0] },
        ];
        for p in &records {
            let want: Vec<K> = payload(p).into_iter().map(|k| table.get(k)).collect();
            assert_eq!(
                payload(&p.forwarded(&mut table)),
                want,
                "{p:?}: each slot holds its own key's image"
            );
            assert_eq!(
                &p.forwarded(&mut Table(BTreeMap::new())),
                p,
                "{p:?}: the identity forwarding changes nothing"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod lineage_walk_rows {
    use std::collections::BTreeMap;

    use slotmap::SlotMap;

    use super::{SplitLineageCycle, split_lineage_root};
    use crate::entity::EdgeKey;

    fn edges(n: usize) -> Vec<EdgeKey> {
        let mut arena = SlotMap::<EdgeKey, ()>::with_key();
        (0..n).map(|_| arena.insert(())).collect()
    }

    /// The walk over `hops` (child → parent) from `start`, with the keys
    /// `stop` was asked of, in order.
    fn walk(
        hops: &BTreeMap<EdgeKey, EdgeKey>,
        start: EdgeKey,
        stop_at: Option<EdgeKey>,
    ) -> (Result<EdgeKey, SplitLineageCycle>, Vec<EdgeKey>) {
        let mut asked = Vec::new();
        let root = split_lineage_root(
            start,
            |k| hops.get(&k).copied(),
            |k| {
                asked.push(k);
                stop_at == Some(k)
            },
        );
        (root, asked)
    }

    /// **An acyclic lineage ends at its root, and `stop` sees each key
    /// once, in walk order.** A chain of every length from 1 to 70 hops
    /// (past several of Brent's laps, whose marks move at powers of
    /// two), walked to its end and stopped one short of it.
    #[test]
    fn a_chain_reaches_its_root_and_stop_sees_it_in_order() {
        let e = edges(71);
        for len in 1..e.len() {
            let hops: BTreeMap<_, _> = (0..len).map(|i| (e[i + 1], e[i])).collect();
            let (root, asked) = walk(&hops, e[len], None);
            assert_eq!(root, Ok(e[0]), "{len} hops: the chain's end");
            let chain: Vec<_> = e[..=len].iter().rev().copied().collect();
            assert_eq!(
                asked, chain,
                "{len} hops: stop sees the chain once, start first"
            );
            let (root, asked) = walk(&hops, e[len], Some(e[1]));
            assert_eq!(root, Ok(e[1]), "{len} hops: stop ends the walk at its key");
            assert_eq!(asked, chain[..len], "{len} hops: nothing past the stop");
        }
        assert_eq!(
            walk(&BTreeMap::new(), e[0], None),
            (Ok(e[0]), vec![e[0]]),
            "a key with no parent is its own root"
        );
    }

    /// **A lineage that comes back to a key refuses, carrying the start,
    /// wherever the cycle sits.** Cycles of every length from 1 (a key
    /// its own parent) to 40, entered after a tail of every length from 0
    /// to 40, so the cycle is met both at the start and past it. Brent's
    /// walk refuses within `2 (tail + cycle + 1) + cycle` reads of a
    /// parent, so a walk that has read `4 (tail + cycle) + 8` without
    /// refusing would never stop, and the row panics there instead of
    /// hanging.
    #[test]
    fn a_cycle_refuses_wherever_it_sits() {
        let e = edges(81);
        for cycle in 1..=40 {
            for tail in 0..=40 {
                // e[0] → … → e[tail] → … → e[tail + cycle - 1] → e[tail].
                let mut hops: BTreeMap<_, _> =
                    (0..tail + cycle - 1).map(|i| (e[i], e[i + 1])).collect();
                hops.insert(e[tail + cycle - 1], e[tail]);
                let (cap, mut reads) = (4 * (tail + cycle) + 8, 0_usize);
                let root = split_lineage_root(
                    e[0],
                    |k| {
                        reads += 1;
                        assert!(
                            reads <= cap,
                            "a cycle of {cycle} after a tail of {tail}: \
                             {reads} parent reads and no refusal"
                        );
                        hops.get(&k).copied()
                    },
                    |_| false,
                );
                assert_eq!(
                    root,
                    Err(SplitLineageCycle { edge: e[0] }),
                    "a cycle of {cycle} after a tail of {tail}"
                );
            }
        }
    }
}
