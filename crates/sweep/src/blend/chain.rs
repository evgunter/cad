//! **The chain model**: the links a blend request resolves to
//! ([`Link`]), the chains ([`Chain`], [`ChainClosure`]) and the
//! junctions between consecutive links ([`Junction`]); the walk that
//! groups links into maximal chains by counting link ends at each
//! vertex, grows each run both ways through the two-link vertices,
//! records each junction with its arriving and leaving link and closes
//! or ends the chain ([`walk_chains`]); and the split of a walked chain at the junctions
//! predicate 4 read as turns ([`break_at_turns`]). The walk and the
//! split are topological: they read keys and incidence and take no
//! geometric decision. The predicates that judge a link or a chain are
//! [`super::battery`]'s.

use geom_brep::Convexity;
use geom_core::{Lever, Real};
use topo::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};

use super::ClassifiedMargin;
use super::arms::{BandRecord, Banded, BlendArm, EdgeBlend, TrimRecord};

/// One resolved link of a chain: its edge, its two supports (with
/// their outward normals already folded through the stored sense
/// bits), the analytic arm it takes, and the blend that arm derives.
///
/// **The band is a type parameter, so no entity exists before the
/// battery passes.** The battery holds `Link<T, ArmRecord<T>>`, the arm's
/// numbers ([`super::arms::ArmRecord`]); the verdict holds the default, `Link<T>`,
/// whose band the one post-battery mint stated ([`super::arms::Regulated::mint`]).
#[derive(Clone, Debug)]
pub struct Link<T: Real, B = EdgeBlend<T>> {
    /// The edge being blended.
    pub edge: EdgeKey,
    /// The face on the `he_plus` side.
    pub face_a: FaceKey,
    /// The face on the `he_minus` side.
    pub face_b: FaceKey,
    /// The `he_plus` half-edge — the traversal whose direction the
    /// convexity margin is signed against.
    pub he_plus: HalfEdgeKey,
    /// The edge's start vertex (`he_plus`'s start).
    pub start: VertexKey,
    /// The edge's end vertex.
    pub end: VertexKey,
    /// Which analytic arm the support pair takes.
    pub arm: BlendArm,
    /// The blend the arm derives — its band, and the two trimlines with
    /// their EXACT setbacks: as numbers in the battery, as entities in
    /// the verdict.
    pub blend: B,
    /// The link's convexity verdict.
    pub convexity: Convexity,
    /// The margin that verdict was decided from, kept whole: the sign
    /// the edge's wedge fold decided at its first station
    /// (`dihedral_sign`) on a crease, and on a knife link, whose
    /// faces meet smoothly, the end its convexity came from
    /// (`material_cusp_side`).
    /// The chain's sign-consistency check refuses on a link whose
    /// verdict disagrees with the chain's, and the number that refusal
    /// owes its reader is THIS one — the reading the classifier
    /// actually judged — not a fresh quantity sampled at the refusal.
    pub convexity_margin: ClassifiedMargin,
    /// The folded lever arm used by this link's angular predicates.
    pub arm_len: Lever<T>,
    /// A curved arm's coaxiality, decided from values: the two supports
    /// read as sharing the axis ([`topo::Relation::Coaxial`]) or the
    /// ruling ([`topo::Relation::CoRuled`]) the band is minted on, the
    /// margin `fillet3_support_coaxiality` decided Zero. `None` on a
    /// planar row, which decides none.
    pub support_axis: Option<topo::Coincidence>,
}

impl<T: Real> Link<T> {
    /// **This link's trim on its support `face`** — the trimline there
    /// and the setback to it; `None` when `face` is neither support.
    pub(crate) fn trim_on(&self, face: FaceKey) -> Option<&super::arms::Trim<T>> {
        self.stands_on(face)
            .then(|| self.blend.trims(self.face_a == face).0)
    }
}

impl<T: Real, B: Banded<T>> Link<T, B> {
    /// **This link's trim on its support `face`, as numbers** — the
    /// one reading of [`Link::trim_on`] the battery has.
    pub(crate) fn trim_record(&self, face: FaceKey) -> Option<&TrimRecord<T>> {
        self.stands_on(face)
            .then(|| Banded::trims(&self.blend, self.face_a == face).0)
    }

    /// The link's band as numbers.
    pub(crate) fn band(&self) -> BandRecord<T> {
        Banded::band(&self.blend)
    }
}

impl<T: Real, B> Link<T, B> {
    /// **This link with its band `f` of the one it holds**: the battery's
    /// stages (a record, the record predicate 3 decided, the band the
    /// mint stated) as one link moving through them.
    pub(crate) fn try_map_blend<C, E>(
        self,
        f: impl FnOnce(B) -> Result<C, E>,
    ) -> Result<Link<T, C>, E> {
        Ok(Link {
            edge: self.edge,
            face_a: self.face_a,
            face_b: self.face_b,
            he_plus: self.he_plus,
            start: self.start,
            end: self.end,
            arm: self.arm,
            blend: f(self.blend)?,
            convexity: self.convexity,
            convexity_margin: self.convexity_margin,
            arm_len: self.arm_len,
            support_axis: self.support_axis,
        })
    }

    /// **This link's end across from `vertex`**: `end` when `vertex` is
    /// its start, `start` otherwise.
    pub(crate) fn far_end(&self, vertex: VertexKey) -> VertexKey {
        if self.start == vertex {
            self.end
        } else {
            self.start
        }
    }

    /// Whether `face` is one of this link's two supports.
    pub(crate) fn stands_on(&self, face: FaceKey) -> bool {
        self.face_a == face || self.face_b == face
    }

    /// **This link's two supports**, `face_a` then `face_b`.
    pub(crate) fn supports(&self) -> [FaceKey; 2] {
        [self.face_a, self.face_b]
    }

    /// **This link's support across from `face`**: the other of its two
    /// supports when `face` is one, `face_a` otherwise.
    pub(crate) fn across(&self, face: FaceKey) -> FaceKey {
        if self.face_a == face {
            self.face_b
        } else {
            self.face_a
        }
    }
}

/// How a chain terminates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainClosure {
    /// The chain closes on itself: predicate 4 is the G1 closure test
    /// at every junction, wrap-around included.
    Closed,
    /// The chain has two ends: predicate 4 is the termination
    /// classification, and predicate 6 judges each end's corner.
    Open {
        /// The first end.
        head: VertexKey,
        /// The last end.
        tail: VertexKey,
    },
}

/// A junction of a chain: the vertex at which two consecutive links
/// meet, with the two links that meet there. Predicate 4 decides each
/// one a turn, where the chain breaks, or tangent; the junction verdict
/// (`battery::SupportPairs`) reads a tangent one as one band over one
/// support pair, or as a band passing between links on different
/// supports, whose shape `blend::junction` reads and which the open
/// band admits as an `admit::HostJunction`.
///
/// The links are carried BY POSITION in [`Chain::links`]' order, read
/// off the walk that found them incident to the vertex — so the check
/// that judges the junction is handed the two carriers that actually
/// arrive there, and no reader reconstructs the pair from where the
/// junction sits in a list. On a closed chain the wrap-around junction
/// pairs the last link with the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Junction {
    /// The vertex the two links meet at.
    pub vertex: VertexKey,
    /// The link arriving at the vertex, as a position in walk order.
    /// Crate-private with [`Junction::arriving`] as its reader: the
    /// positions index [`Chain`]'s private links, so a consumer can
    /// read a junction's pair but not spell one the chain does not have.
    pub(crate) arriving: usize,
    /// The link leaving it: the position after `arriving` in walk
    /// order, or `0` for a closed chain's wrap-around. Read through
    /// [`Junction::leaving`], for the reason `arriving` is private.
    pub(crate) leaving: usize,
}

impl Junction {
    /// The link arriving at the vertex, as a position in
    /// [`Chain::links`]' order.
    #[must_use]
    pub fn arriving(&self) -> usize {
        self.arriving
    }

    /// The link leaving the vertex, as a position in
    /// [`Chain::links`]' order.
    #[must_use]
    pub fn leaving(&self) -> usize {
        self.leaving
    }
}

/// One resolved chain.
///
/// **A chain has a first link.** [`walk_chains`] mints one from a seed
/// link and only ever grows it, so "no links" is not a state this type
/// can hold — which is why [`Chain::first`] hands one back without an
/// `Option`, and why nothing downstream carries an empty-chain
/// refusal. The two link fields are private for exactly that reason: a
/// public `Vec` would re-admit the state the walk cannot produce.
#[derive(Clone, Debug)]
pub struct Chain<T: Real, B = EdgeBlend<T>> {
    /// The chain's first link, in walk order.
    first: Link<T, B>,
    /// The links after [`Chain::first`], in walk order.
    rest: Vec<Link<T, B>>,
    /// The vertices at which consecutive links meet — the junctions
    /// predicate 4 judges — each with the two links that meet there.
    /// One per adjacent pair, plus the wrap-around on a closed chain,
    /// in walk order: `junctions[i]` sits between links `i` and
    /// `i + 1`. The check reads each junction's OWN pair and not this
    /// order; the order is kept so the record is the same chain from
    /// any seed, which is what a row that names "the first junction"
    /// of an open chain reads (`junctions[0]`) whichever link seeded
    /// the walk. The closed-chain pairing rows compare sets and read
    /// no order.
    pub junctions: Vec<Junction>,
    /// How it terminates.
    pub closure: ChainClosure,
}

impl<T: Real, B> Chain<T, B> {
    /// Assemble a chain from its first link and the rest.
    ///
    /// The signature is the invariant: there is no way to spell a chain
    /// with no links, here or anywhere else.
    #[must_use]
    pub(crate) fn new(
        first: Link<T, B>,
        rest: Vec<Link<T, B>>,
        junctions: Vec<Junction>,
        closure: ChainClosure,
    ) -> Self {
        Self {
            first,
            rest,
            junctions,
            closure,
        }
    }

    /// The chain's first link in walk order — always present.
    pub fn first(&self) -> &Link<T, B> {
        &self.first
    }

    /// The links after [`Chain::first`], in walk order.
    pub fn rest(&self) -> &[Link<T, B>] {
        &self.rest
    }

    /// **The same chain, each link's band mapped by `f`** in walk order:
    /// the post-battery mint's walk over a chain.
    pub(crate) fn try_map<C, E>(
        self,
        mut f: impl FnMut(Link<T, B>) -> Result<Link<T, C>, E>,
    ) -> Result<Chain<T, C>, E> {
        let first = f(self.first)?;
        let rest = self.rest.into_iter().map(f).collect::<Result<_, _>>()?;
        Ok(Chain {
            first,
            rest,
            junctions: self.junctions,
            closure: self.closure,
        })
    }

    /// Every link, in walk order. Never empty.
    pub fn links(&self) -> impl Iterator<Item = &Link<T, B>> + Clone {
        core::iter::once(&self.first).chain(self.rest.iter())
    }

    /// How many links the chain has — at least one.
    ///
    /// Not `len`, so that no `is_empty` is owed: a constant `false`
    /// would be an accessor whose only effect is to suggest the
    /// question is open.
    pub fn link_count(&self) -> usize {
        1 + self.rest.len()
    }
}

/// Walk the requested links into maximal chains.
///
/// The rule is structural and it is the one that makes predicates 4
/// and 6 disjoint. It counts link ENDS — a self-closed link has two,
/// both at its one vertex. At a vertex holding **exactly two**
/// requested link ends of two distinct links, the chain CONTINUES and
/// the vertex is a junction, judged by predicate 4 (G1). At a vertex
/// holding any other number — one (a free end) or three or more (a
/// corner) — the chain TERMINATES and the vertex is judged by
/// predicate 6 (corner configuration). A self-closed link's vertex
/// holds its own two ends, so the link walks alone: with nothing else
/// there its chain closes on itself, and beside anything else the
/// vertex is a corner.
///
/// That is why filleting all twelve edges of a box yields twelve
/// one-link OPEN chains terminating in eight trihedral corners
/// (three links meet at every box vertex), while filleting a pip rim
/// yields one CLOSED chain (two links meet at every rim vertex) —
/// with no geometric decision taken anywhere in the walk.
pub(crate) fn walk_chains<T: Real, B: Clone>(links: Vec<Link<T, B>>) -> Vec<Chain<T, B>> {
    let mut inc: Vec<(VertexKey, Vec<usize>)> = Vec::new();
    let bump = |v: VertexKey, i: usize, inc: &mut Vec<(VertexKey, Vec<usize>)>| match inc
        .iter_mut()
        .find(|(k, _)| *k == v)
    {
        Some((_, xs)) => xs.push(i),
        None => inc.push((v, vec![i])),
    };
    // Every link counts at both its ends, a self-closed link's one
    // vertex included (the header's rule).
    for (i, l) in links.iter().enumerate() {
        bump(l.start, i, &mut inc);
        bump(l.end, i, &mut inc);
    }
    let junction = |v: VertexKey, inc: &[(VertexKey, Vec<usize>)]| -> Option<Vec<usize>> {
        inc.iter()
            .find(|(k, _)| *k == v)
            .filter(|(_, xs)| xs.len() == 2)
            .map(|(_, xs)| xs.clone())
    };
    let ends = |i: usize| (links[i].start, links[i].end);
    let mut used = vec![false; links.len()];
    let mut chains: Vec<Chain<T, B>> = Vec::new();
    for seed in 0..links.len() {
        if used[seed] {
            continue;
        }
        used[seed] = true;
        let (mut head, mut tail) = ends(seed);
        // The run is held as its SEED plus the two directions it grew
        // in, rather than as one `Vec` that happens never to be empty.
        // Non-emptiness is then the shape — there is always a seed —
        // and "the walk produced no links" is a state this loop does
        // not spell.
        let mut before: Vec<usize> = Vec::new();
        let mut after: Vec<usize> = Vec::new();
        // The run's two end links, by input index: the link whose far
        // end is `head` and the one whose far end is `tail`.
        let (mut head_link, mut tail_link) = (seed, seed);
        // Every junction met, as `(vertex, arriving, leaving)` in INPUT
        // indices — the two links the walk found incident there, the
        // arriving one earlier in walk order. Remapped to chain
        // positions once the run's order is fixed, below.
        let mut joints: Vec<(VertexKey, usize, usize)> = Vec::new();
        let mut closed = head == tail;
        // Forward, then backward, through junction vertices only.
        for forward in [true, false] {
            loop {
                let at = if forward { tail } else { head };
                let Some(pair) = junction(at, &inc) else {
                    break;
                };
                let own = if forward { tail_link } else { head_link };
                let Some(&next) = pair.iter().find(|&&j| !used[j]) else {
                    // Both links at this junction are already in the
                    // run: the chain has closed on itself, and the
                    // junction is between the run's own end link and
                    // the other link at this vertex.
                    let grew = !before.is_empty() || !after.is_empty();
                    if pair.iter().all(|&j| used[j]) && grew {
                        closed = true;
                        // The junction holds exactly two links and one
                        // of them is the run's own end link; a pair
                        // that does not contain `own` is a walk that
                        // arrived here along a link the vertex does
                        // not carry, and that is loud rather than a
                        // pairing taken on the wrong link.
                        let other = match pair[..] {
                            [a, b] if a == own => b,
                            [a, b] if b == own => a,
                            _ => unreachable!(
                                "chain walk: the run arrived at this junction along its own \
                                 end link, so that link is one of the two incident here"
                            ),
                        };
                        joints.push(if forward {
                            (at, own, other)
                        } else {
                            (at, other, own)
                        });
                    }
                    break;
                };
                used[next] = true;
                let (a, b) = ends(next);
                let other = if a == at { b } else { a };
                if forward {
                    joints.push((at, own, next));
                    after.push(next);
                    tail = other;
                    tail_link = next;
                } else {
                    joints.push((at, next, own));
                    before.push(next);
                    head = other;
                    head_link = next;
                }
                if head == tail {
                    closed = true;
                    break;
                }
            }
        }
        let closure = if closed {
            ChainClosure::Closed
        } else {
            ChainClosure::Open { head, tail }
        };
        // Head-first order: the backward run reversed, then the seed,
        // then the forward run. Both arms are ordinary — a run that
        // never extended backwards heads at its own seed.
        before.reverse();
        let (first, rest) = match before.split_first() {
            Some((&far, between)) => {
                let mut rest: Vec<usize> = between.to_vec();
                rest.push(seed);
                rest.extend(after);
                (far, rest)
            }
            None => (seed, after),
        };
        // A junction's links as POSITIONS in the chain's walk order,
        // which is what the check indexes. Every link a junction names
        // was pushed into this run by the step that recorded it.
        let position = |i: usize| -> usize {
            if i == first {
                return 0;
            }
            match rest.iter().position(|&j| j == i) {
                Some(p) => p + 1,
                None => unreachable!(
                    "chain walk: a junction names a link the run it was recorded in \
                     does not carry"
                ),
            }
        };
        let mut junctions: Vec<Junction> = joints
            .into_iter()
            .map(|(vertex, arriving, leaving)| Junction {
                vertex,
                arriving: position(arriving),
                leaving: position(leaving),
            })
            .collect();
        // Walk order along the chain, so `junctions[i]` sits between
        // links `i` and `i + 1` — the wrap-around, recorded last by the
        // backward pass, sorts to the end by its arriving link. Nothing
        // in the battery reads the order (`Chain::junctions`' doc says
        // who does).
        junctions.sort_by_key(|j| j.arriving);
        chains.push(Chain::new(
            links[first].clone(),
            rest.into_iter().map(|i| links[i].clone()).collect(),
            junctions,
            closure,
        ));
    }
    chains
}

/// **Break a chain at its turns** — `turns` indexes
/// [`Chain::junctions`] — into the runs between them, each an OPEN
/// chain whose ends are the turn vertices (or the chain's own ends).
/// The junctions inside a run keep their pairing, re-indexed to the
/// run's own walk order. A closed chain with a turn opens there: its
/// runs are read starting after its first turn, so the wrap-around
/// junction, if it is not a turn, falls inside a run like any other.
pub(super) fn break_at_turns<T: Real, B>(chain: Chain<T, B>, turns: &[usize]) -> Vec<Chain<T, B>> {
    if turns.is_empty() {
        return vec![chain];
    }
    let n = chain.link_count();
    // Moved, not copied: every link lands in exactly one run, so a link
    // keeps what it holds (a regulated link its predicate 3 token).
    let Chain {
        first,
        rest,
        junctions: chain_junctions,
        closure,
    } = chain;
    let mut links: Vec<Option<Link<T, B>>> =
        core::iter::once(first).chain(rest).map(Some).collect();
    // Each turn ends the run its arriving link belongs to.
    let turn_at = |arriving: usize| -> Option<VertexKey> {
        turns
            .iter()
            .map(|&t| chain_junctions[t])
            .find(|j| j.arriving == arriving)
            .map(|j| j.vertex)
    };
    let (start, mut head) = match closure {
        ChainClosure::Open { head, .. } => (0, head),
        ChainClosure::Closed => {
            let first = chain_junctions[turns[0]];
            (first.leaving, first.vertex)
        }
    };
    let mut runs: Vec<(Vec<usize>, VertexKey, VertexKey)> = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    for step in 0..n {
        let i = (start + step) % n;
        run.push(i);
        if let Some(v) = turn_at(i) {
            runs.push((core::mem::take(&mut run), head, v));
            head = v;
        }
    }
    if let ChainClosure::Open { tail, .. } = closure {
        runs.push((run, head, tail));
    } else {
        // A closed chain's walk starts after a turn and so ends on one.
        // One turn is enough: a rim of straight links closes only by
        // turning at three junctions or more, but a teardrop's two
        // lines meet at one corner and are closed by an arc tangent to
        // both, so its one run starts and ends at that corner, where the
        // end names two of three edges, the turn
        // (`band_planar_cut_off::a_closed_rim_with_one_turn_breaks_there_into_one_open_mixed_chain`).
        debug_assert!(run.is_empty(), "a closed chain's runs end at turns");
    }
    runs.into_iter()
        .filter_map(|(run, head, tail)| {
            let (&first, rest) = run.split_first()?;
            let position = |i: usize| run.iter().position(|&k| k == i);
            let mut junctions: Vec<Junction> = chain_junctions
                .iter()
                .filter_map(|j| {
                    Some(Junction {
                        vertex: j.vertex,
                        arriving: position(j.arriving)?,
                        leaving: position(j.leaving)?,
                    })
                })
                .filter(|j| j.leaving == j.arriving + 1)
                .collect();
            junctions.sort_by_key(|j| j.arriving);
            // The runs partition the walk, so each link is taken once.
            let mut take = |i: usize| {
                links[i]
                    .take()
                    .unwrap_or_else(|| unreachable!("a turn's runs partition the chain's links"))
            };
            let first = take(first);
            let rest: Vec<Link<T, B>> = rest.iter().map(|&i| take(i)).collect();
            Some(Chain::new(
                first,
                rest,
                junctions,
                ChainClosure::Open { head, tail },
            ))
        })
        .collect()
}
