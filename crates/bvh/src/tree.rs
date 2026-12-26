//! The deterministic tree: arena-order build, fixed split rule with
//! total tie-breaks (documented at [`Bvh::build`], D9-cited), no hash
//! iteration, no parallel build in v1, fixed leaf constant
//! [`LEAF_SIZE`]. Queries prune only (crate docs: the conservative-
//! superset contract); [`Bvh::overlapping`] returns candidates in
//! ascending input order, [`Bvh::ray`] in ascending conservative
//! entry parameter with index tie-breaks (each method's docs).

use crate::aabb::{Aabb, Axis};
use crate::ray::{Beam, Ray, RayCandidate};
use geom_core::k_stats::{QuerySite, SearchSite};

/// The fixed leaf-size constant (C10: named, fixed, not tuned): a
/// range of at most this many items becomes a leaf.
pub const LEAF_SIZE: usize = 8;

/// One node, preorder-stored: a node's left child (when internal) is
/// the next node in the arena; the right child's index is explicit.
#[derive(Clone, Debug)]
enum Node {
    /// A leaf: `items[start .. start + count]` (indices into the
    /// build-time permutation, which holds input indices).
    Leaf {
        /// Start of the leaf's range in the item permutation.
        start: usize,
        /// Number of items in the leaf.
        count: usize,
        /// Hull of the leaf's item boxes.
        aabb: Aabb,
    },
    /// An internal node; left child is at `self + 1` (preorder).
    Inner {
        /// Arena index of the right child.
        right: usize,
        /// Hull of the subtree's item boxes.
        aabb: Aabb,
    },
}

impl Node {
    /// The hull of the subtree's item boxes.
    fn hull(&self) -> &Aabb {
        match self {
            Self::Leaf { aabb, .. } | Self::Inner { aabb, .. } => aabb,
        }
    }
}

/// A deterministic AABB tree over `n` items, addressed by their input
/// (arena) index `0..n`. Payloads live caller-side in parallel arrays
/// (crate docs: the SSI-cell seam).
#[derive(Clone, Debug)]
pub struct Bvh {
    nodes: Vec<Node>,
    /// The build permutation: input indices, leaf ranges contiguous.
    items: Vec<usize>,
    /// The item boxes, in input order (leaf hits re-test against the
    /// exact per-item box, not just the leaf hull).
    boxes: Vec<Aabb>,
}

/// A proximity query's pad: a negative or NaN one makes every item a
/// candidate ([`Bvh::within`]).
fn fail_safe(pad: f64) -> f64 {
    if pad.is_nan() || pad < 0.0 {
        f64::INFINITY
    } else {
        pad
    }
}

impl Bvh {
    /// Builds the tree from item boxes **in input (arena) order** —
    /// the input index is the identity queries hand back.
    ///
    /// # The split rule (fixed, total — D9)
    ///
    /// At each internal node, over the range's item **centroids**
    /// ([`Aabb::centroid`]):
    ///
    /// 1. Split axis = the axis of largest centroid-bounds extent;
    ///    ties (compared with `f64::total_cmp`, strictly-greater to
    ///    switch) keep the **lower axis index** (X < Y < Z).
    /// 2. Rank the range by `(centroid on that axis under
    ///    `total_cmp`, then input index ascending)` — a strict total
    ///    order for every input including NaN (poison ranks by IEEE
    ///    total order; determinism never depends on box validity).
    /// 3. Split at the median position `len / 2` (floor): the range is
    ///    PARTITIONED about that rank, not sorted by it. Both halves
    ///    are non-empty for `len ≥ 2`, so recursion strictly shrinks
    ///    and terminates structurally.
    ///
    /// **What the partition fixes and what it leaves free.** Which
    /// items land on each side of the median is determined by the
    /// total order above, so the tree — its shape, every leaf's
    /// membership, every node hull — is a function of the input boxes
    /// alone, which is the D9 claim. The ORDER within a leaf is not
    /// fixed by that rule and is not read: [`Bvh::overlapping`] answers
    /// in ascending input order and [`Bvh::ray`] in ascending entry
    /// parameter with an input-index tie-break, both sorted from the
    /// candidates rather than taken in traversal order.
    ///
    /// A range of at most [`LEAF_SIZE`] items is a leaf. Node hulls
    /// fold left-to-right over the range in the order it arrives in,
    /// before this level reorders anything (fixed association order,
    /// D9). No parallelism, no hashing.
    pub fn build(boxes: &[Aabb]) -> Self {
        let mut items: Vec<usize> = (0..boxes.len()).collect();
        let mut nodes = Vec::new();
        if !boxes.is_empty() {
            build_range(boxes, &mut nodes, &mut items, 0);
        }
        Self {
            nodes,
            items,
            boxes: boxes.to_vec(),
        }
    }

    /// **The `T: Bounds` construction door**: one point cloud per item,
    /// each item's box the bracket hull of its cloud padded outward by
    /// `pad` metres.
    ///
    /// The same tree by the same rule — the door reads brackets through
    /// [`Aabb::from_points`] and hands the boxes to [`Bvh::build`], so
    /// the split rule, the arena order and every query are untouched.
    /// What it adds is that the SCALAR may be the certified one: at
    /// `T = Interval` every real configuration the brackets stand for
    /// lies inside the item box, so a query's candidate set is
    /// conservative over a whole parameter box rather than at one point
    /// of it. At `T = f64` a bracket is a point and this is the
    /// vertex-extent constructor it always was.
    ///
    /// An item with NO points is the poison box: it overlaps everything
    /// and is never pruned, which is the honest answer for an item whose
    /// extent nothing described. A negative or NaN `pad` poisons too,
    /// through [`Aabb::padded`]'s own rule.
    ///
    /// Deterministic (D9): the item order is the iterator's order, and
    /// that is the input index every query answers in.
    // sole-bounds: payload — the `T: Bounds` construction door: it reads brackets only through
    // `Aabb::from_points` above, so the endpoints land in an f64 `Aabb` and stop
    pub fn build_bounded<T: geom_core::Bounds, P, I>(items: I, pad: f64) -> Self
    where
        P: IntoIterator<Item = geom_core::Point3<T>>,
        I: IntoIterator<Item = P>,
    {
        let boxes: Vec<Aabb> = items
            .into_iter()
            .map(|pts| Aabb::from_points(pts).map_or_else(Aabb::poison, |b: Aabb| b.padded(pad)))
            .collect();
        Self::build(&boxes)
    }

    /// The number of items the tree was built over.
    pub fn len(&self) -> usize {
        self.boxes.len()
    }

    /// Whether the tree is empty.
    pub fn is_empty(&self) -> bool {
        self.boxes.is_empty()
    }

    /// All input indices whose item box overlaps `query`, in
    /// **ascending input order** (a subsequence of the arena order —
    /// the D9-relevant contract; tree shape never leaks into the
    /// result). Conservative by [`Aabb::overlaps`]: poison boxes are
    /// always candidates.
    ///
    /// `site` is the caller's: the candidates are marked under it
    /// ([`geom_core::k_stats::mark_candidates`]), so a reader of a
    /// verdict log can tell which query handed them on. Every query
    /// below takes one alike.
    pub fn overlapping(&self, site: QuerySite, query: &Aabb) -> Vec<usize> {
        let out = self.hits(query);
        geom_core::k_stats::mark_candidates(site, out.iter().copied());
        out
    }

    /// [`Self::overlapping`] for a **search**: a caller that asks of each
    /// candidate whether it stands, and reads each through
    /// [`geom_core::k_stats::read_candidate`] under the same `site`. The
    /// query marks that it ran ([`geom_core::k_stats::mark_search`]) and no
    /// candidate: which ones it hands on depends on the boxes' widths, and
    /// the record's list is the ones not found clear.
    pub fn searched(&self, site: SearchSite, query: &Aabb) -> Vec<usize> {
        geom_core::k_stats::mark_search(site);
        self.hits(query)
    }

    /// [`Self::overlapping`] for a tree whose items each stand for a group
    /// of the caller's own members, the item's box holding every member's:
    /// `members` names the ones of a hit group the caller hands on, in the
    /// caller's indices, and those are the candidates answered and marked.
    /// The groups are not. `members` may leave out only a member whose own
    /// box misses `query` ([`Aabb::overlaps`]), so that the answer is the
    /// superset the crate promises. Groups come in ascending input order,
    /// so the answer is ascending where the members of each group are and
    /// the groups are consecutive.
    pub fn overlapping_members<I: IntoIterator<Item = usize>>(
        &self,
        site: QuerySite,
        query: &Aabb,
        members: impl FnMut(usize) -> I,
    ) -> Vec<usize> {
        let out: Vec<usize> = self.hits(query).into_iter().flat_map(members).collect();
        geom_core::k_stats::mark_candidates(site, out.iter().copied());
        out
    }

    /// The indices whose item box overlaps `query`, ascending.
    fn hits(&self, query: &Aabb) -> Vec<usize> {
        let mut out = Vec::new();
        // Explicit stack, fixed order (right pushed first, left
        // visited first); order is irrelevant to the sorted result but
        // fixed anyway (D9 discipline).
        let mut stack = Vec::new();
        if !self.nodes.is_empty() {
            stack.push(0usize);
        }
        while let Some(idx) = stack.pop() {
            let Some(node) = self.nodes.get(idx) else {
                // Unreachable: child indices are minted by the build.
                continue;
            };
            match node {
                Node::Leaf { start, count, aabb } => {
                    if !aabb.overlaps(query) {
                        continue;
                    }
                    for &item in self.items.iter().skip(*start).take(*count) {
                        if self.boxes.get(item).is_some_and(|b| b.overlaps(query)) {
                            out.push(item);
                        }
                    }
                }
                Node::Inner { right, aabb } => {
                    if !aabb.overlaps(query) {
                        continue;
                    }
                    stack.push(*right);
                    stack.push(idx + 1);
                }
            }
        }
        // Each item lives in exactly one leaf, so this is a
        // permutation sort, never a dedup.
        out.sort_unstable();
        out
    }

    /// All input indices whose item box comes within `pad` metres of
    /// `query` — the proximity form of [`Bvh::overlapping`], for a
    /// caller asking what could be NEAR a box rather than what could
    /// touch it.
    ///
    /// Pruning is [`Aabb::separation_lo`], a certified LOWER bound on a
    /// Euclidean separation, so a subtree is dropped only when every
    /// item under it is provably further than `pad` — and dropping it
    /// is sound because a node hull contains its items' boxes, whose
    /// own separations are therefore no smaller. Nothing is decided:
    /// the answer is a candidate set, and a proximity consumer still
    /// classifies each survivor at its own funnel (the crate's
    /// decides-nothing contract).
    ///
    /// A negative or NaN `pad` makes every item a candidate — the
    /// fail-safe direction, matching [`Aabb::padded`]'s own poison rule
    /// rather than silently pruning the tree bare.
    ///
    /// Otherwise [`Bvh::overlapping`]'s contract verbatim: ascending
    /// input order, poison never pruned (a poison box separates from
    /// nothing).
    pub fn within(&self, site: QuerySite, query: &Aabb, pad: f64) -> Vec<usize> {
        let pad = fail_safe(pad);
        let mut out = Vec::new();
        // Same fixed traversal shape as `overlapping` (D9 discipline).
        let mut stack = Vec::new();
        if !self.nodes.is_empty() {
            stack.push(0usize);
        }
        while let Some(idx) = stack.pop() {
            let Some(node) = self.nodes.get(idx) else {
                // Unreachable: child indices are minted by the build.
                continue;
            };
            match node {
                Node::Leaf { start, count, aabb } => {
                    if aabb.separation_lo(query) > pad {
                        continue;
                    }
                    for &item in self.items.iter().skip(*start).take(*count) {
                        if self
                            .boxes
                            .get(item)
                            .is_some_and(|b| b.separation_lo(query) <= pad)
                        {
                            out.push(item);
                        }
                    }
                }
                Node::Inner { right, aabb } => {
                    if aabb.separation_lo(query) > pad {
                        continue;
                    }
                    stack.push(*right);
                    stack.push(idx + 1);
                }
            }
        }
        // Each item lives in exactly one leaf, so this is a permutation
        // sort, never a dedup.
        out.sort_unstable();
        geom_core::k_stats::mark_candidates(site, out.iter().copied());
        out
    }

    /// Every CROSS pair `(i, j)` — `i` an item of `self`, `j` an item of
    /// `other` — whose boxes come within `pad` metres, in ascending
    /// `(i, j)` order.
    ///
    /// The pairs, and the marks, of asking `other` for what is
    /// [`Bvh::within`] `pad` of each item of `self` in turn; both trees
    /// are descended together ([`Self::searched_pairs`]' walk).
    pub fn pairs_within(&self, site: QuerySite, other: &Self, pad: f64) -> Vec<(usize, usize)> {
        let pad = fail_safe(pad);
        let out = self.pairs_where(other, |a, b| a.separation_lo(b) <= pad, |_, _| true);
        let mut rest = out.as_slice();
        for i in 0..self.boxes.len() {
            let (own, after) = rest.split_at(rest.partition_point(|&(x, _)| x == i));
            geom_core::k_stats::mark_candidates(site, own.iter().map(|&(_, j)| j));
            rest = after;
        }
        out
    }

    /// **Every cross pair `(i, j)` that `keep` takes, `i` an item of `self`
    /// and `j` one of `other`, whose boxes overlap** ([`Aabb::overlaps`]),
    /// in ascending `(i, j)` order. Both trees are descended together, so
    /// a subtree of either that meets nothing of the other is left whole,
    /// and the cost is that of what meets. A poison box pairs with every
    /// box.
    ///
    /// `keep` is the caller's own rule of which pairs it reads at all. It is
    /// a **search** ([`Self::searched`]): the caller reads each pair through
    /// [`geom_core::k_stats::read_candidate`] under the same `site`, and
    /// the query marks that it ran and no pair.
    pub fn searched_pairs(
        &self,
        site: SearchSite,
        other: &Self,
        keep: impl Fn(usize, usize) -> bool,
    ) -> Vec<(usize, usize)> {
        geom_core::k_stats::mark_search(site);
        self.pairs_where(other, Aabb::overlaps, keep)
    }

    /// **Every cross pair `(i, j)` that `keep` takes and whose boxes
    /// `near` takes**, in ascending `(i, j)` order: the one walk of two
    /// trees. A pair of subtrees is left whole where `near` refuses their
    /// hulls, so `near` must take two boxes wherever it takes a box inside
    /// each.
    fn pairs_where(
        &self,
        other: &Self,
        near: impl Fn(&Aabb, &Aabb) -> bool,
        keep: impl Fn(usize, usize) -> bool,
    ) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut stack = Vec::new();
        if !self.nodes.is_empty() && !other.nodes.is_empty() {
            stack.push((0usize, 0usize));
        }
        while let Some((x, y)) = stack.pop() {
            let (Some(a), Some(b)) = (self.nodes.get(x), other.nodes.get(y)) else {
                // Unreachable: child indices are minted by the build.
                continue;
            };
            if !near(a.hull(), b.hull()) {
                continue;
            }
            match (a, b) {
                (Node::Inner { right: r, .. }, Node::Inner { right: s, .. }) => {
                    stack.extend([(*r, *s), (*r, y + 1), (x + 1, *s), (x + 1, y + 1)]);
                }
                (Node::Inner { right, .. }, Node::Leaf { .. }) => {
                    stack.extend([(*right, y), (x + 1, y)]);
                }
                (Node::Leaf { .. }, Node::Inner { right, .. }) => {
                    stack.extend([(x, *right), (x, y + 1)]);
                }
                (Node::Leaf { .. }, Node::Leaf { .. }) => {
                    for (i, p) in self.held(a) {
                        out.extend(
                            other
                                .held(b)
                                .filter(|&(j, q)| near(p, q) && keep(i, j))
                                .map(|(j, _)| (i, j)),
                        );
                    }
                }
            }
        }
        // Each item lives in exactly one leaf, so no pair comes twice.
        out.sort_unstable();
        out
    }

    /// The items of the leaf `node` with their boxes, none of an inner
    /// node's.
    fn held(&self, node: &Node) -> impl Iterator<Item = (usize, &Aabb)> {
        let (start, count) = match node {
            Node::Leaf { start, count, .. } => (*start, *count),
            Node::Inner { .. } => (0, 0),
        };
        self.items
            .iter()
            .skip(start)
            .take(count)
            .filter_map(|&i| Some((i, self.boxes.get(i)?)))
    }

    /// The hull of every item's box: poison where one is, `None` of no
    /// item.
    pub fn hull(&self) -> Option<&Aabb> {
        self.nodes.first().map(Node::hull)
    }

    /// All input indices whose item box the ray may intersect over
    /// `t ∈ [0, ∞)` — the viewport-picking query (crate docs).
    ///
    /// Conservative by [`Ray::slab_enter`]: a returned candidate may
    /// be a miss (the consumer re-tests exactly), but a leaf whose box
    /// the ray truly intersects is never dropped — poison boxes and
    /// poison rays are always candidates. Node hulls only prune, and
    /// deliberately more weakly than items are tested (the internal
    /// hull test widens each endpoint 8 ULPs where the per-item test
    /// widens 4 — `ray.rs`, `HULL_WIDEN_STEPS`): per axis the hull's
    /// slab contains the item's, the zero-direction arm compares
    /// exactly, the endpoint arithmetic is monotone in the bounds
    /// within each of its two formulas, and the extra hull widening
    /// dominates the ≤ ~2-ULP disagreement the overflow-recompute
    /// seam can introduce between the formulas — so a hull prune
    /// never drops an item its own slab test would accept, and the
    /// result is a function of the item boxes only, independent of
    /// tree shape.
    ///
    /// **Candidate order (documented contract)**: ascending
    /// [`RayCandidate::t_enter`] under `f64::total_cmp`, ties broken
    /// by ascending input index. `t_enter` is never NaN (the slab fold
    /// starts at `0.0` and only ever takes non-NaN bounds), so
    /// `total_cmp` agrees with the naive order and is used purely to
    /// keep the sort total by construction. Same query, same tree ⇒
    /// bit-identical output (the crate's determinism posture).
    pub fn ray(&self, site: QuerySite, ray: &Ray) -> Vec<RayCandidate> {
        let mut out = self.reached(&ray.beam());
        out.sort_unstable_by(|a, b| a.t_enter.total_cmp(&b.t_enter).then(a.item.cmp(&b.item)));
        geom_core::k_stats::mark_candidates(site, out.iter().map(|c| c.item));
        out
    }

    /// All input indices whose item box some member of `beam` may reach,
    /// in **ascending input order** ([`Bvh::overlapping`]'s contract):
    /// [`Bvh::ray`]'s prune for a ray held by its brackets, for a caller
    /// that reads its candidates in arena order. A poison box is always a
    /// candidate, and a poison beam reaches every box.
    pub fn along(&self, site: QuerySite, beam: &Beam) -> Vec<usize> {
        let mut out: Vec<usize> = self.reached(beam).into_iter().map(|c| c.item).collect();
        out.sort_unstable();
        geom_core::k_stats::mark_candidates(site, out.iter().copied());
        out
    }

    /// Every item whose box some member of `beam` may reach, in no order.
    fn reached(&self, beam: &Beam) -> Vec<RayCandidate> {
        let mut out = Vec::new();
        // Same fixed traversal shape as `overlapping`; order is
        // irrelevant to the sorted result but fixed anyway (D9
        // discipline).
        let mut stack = Vec::new();
        if !self.nodes.is_empty() {
            stack.push(0usize);
        }
        while let Some(idx) = stack.pop() {
            let Some(node) = self.nodes.get(idx) else {
                // Unreachable: child indices are minted by the build.
                continue;
            };
            match node {
                Node::Leaf { start, count, aabb } => {
                    if !beam.slab_enter_hull(aabb) {
                        continue;
                    }
                    for &item in self.items.iter().skip(*start).take(*count) {
                        if let Some(t_enter) = self.boxes.get(item).and_then(|b| beam.slab_enter(b))
                        {
                            out.push(RayCandidate { item, t_enter });
                        }
                    }
                }
                Node::Inner { right, aabb } => {
                    if !beam.slab_enter_hull(aabb) {
                        continue;
                    }
                    stack.push(*right);
                    stack.push(idx + 1);
                }
            }
        }
        out
    }
}

/// Recursive build over `items[..]` (a contiguous range of the final
/// permutation starting at absolute offset `base`); returns the
/// arena index of the subtree's root. Depth is ≤ log₂(n) + 1 (the
/// median split halves exactly), so recursion is safe.
fn build_range(boxes: &[Aabb], nodes: &mut Vec<Node>, items: &mut [usize], base: usize) -> usize {
    let hull = items
        .iter()
        .filter_map(|&i| boxes.get(i))
        .fold(None::<Aabb>, |acc, b| {
            Some(match acc {
                None => *b,
                Some(a) => a.hull(b),
            })
        })
        .unwrap_or_else(Aabb::poison);

    if items.len() <= LEAF_SIZE {
        nodes.push(Node::Leaf {
            start: base,
            count: items.len(),
            aabb: hull,
        });
        return nodes.len() - 1;
    }

    // Split rule steps 1–3 (see `Bvh::build` docs).
    let axis = split_axis(boxes, items);
    let mid = items.len() / 2;
    // PARTITION at the median, never a full sort of the range. The
    // rule the tree is built on is "which items fall on each side of
    // the median under the total order", and a partition answers
    // exactly that: `select_nth_unstable_by` leaves `items[mid]` where
    // a sort would have put it and every item before it strictly
    // before under the SAME comparator, so both halves hold the same
    // items a sort produced — the order WITHIN a half is not the
    // order a sort left, and nothing reads it (the recursion
    // re-partitions each half, and both queries normalise their own
    // output order: `overlapping` ascending by input index, `ray` by
    // conservative entry with an index tie-break).
    //
    // The comparator is a strict total order (centroid under
    // `total_cmp`, then input index), so there are no ties for the
    // partition to resolve differently from a sort, and the tree is
    // the same tree — same shape, same leaf membership, same hulls.
    // The cost is what changes: a sort per level makes the build
    // O(n log²n), a partition makes it O(n log n). Measured on 4·10⁶
    // boxes: 20.5 s → 9.2 s — the regime where the log factor is
    // worth a second, whatever body a tessellation reaches it with.
    items.select_nth_unstable_by(mid, |&a, &b| {
        let ca = boxes.get(a).map_or(f64::NAN, |x| x.centroid(axis));
        let cb = boxes.get(b).map_or(f64::NAN, |x| x.centroid(axis));
        ca.total_cmp(&cb).then(a.cmp(&b))
    });

    let this = nodes.len();
    // Placeholder, patched below once the right child's index exists.
    nodes.push(Node::Inner {
        right: 0,
        aabb: hull,
    });
    let (left_items, right_items) = items.split_at_mut(mid);
    let left = build_range(boxes, nodes, left_items, base);
    debug_assert_eq!(left, this + 1, "preorder invariant: left child is next");
    let right = build_range(boxes, nodes, right_items, base + mid);
    if let Some(n) = nodes.get_mut(this) {
        *n = Node::Inner { right, aabb: hull };
    }
    this
}

/// Step 1 of the split rule: the axis of largest centroid-bounds
/// extent; strictly-greater (under `total_cmp`) to switch axes, so
/// ties keep the lower axis index.
fn split_axis(boxes: &[Aabb], items: &[usize]) -> Axis {
    let extent = |axis: Axis| -> f64 {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for &i in items {
            if let Some(b) = boxes.get(i) {
                let c = b.centroid(axis);
                if c.is_nan() {
                    return f64::NAN;
                }
                // Raw f64::min/max are sound HERE: the split-axis
                // choice affects tree SHAPE only, never membership
                // (queries re-test exact item boxes); NaN is already
                // handled above. aabb.rs's NaN-propagating folds are
                // for membership-bearing boxes.
                lo = lo.min(c);
                hi = hi.max(c);
            }
        }
        hi - lo
    };
    let (ex, ey, ez) = (extent(Axis::X), extent(Axis::Y), extent(Axis::Z));
    let mut axis = Axis::X;
    let mut best = ex;
    if ey.total_cmp(&best) == core::cmp::Ordering::Greater {
        axis = Axis::Y;
        best = ey;
    }
    if ez.total_cmp(&best) == core::cmp::Ordering::Greater {
        axis = Axis::Z;
    }
    axis
}
