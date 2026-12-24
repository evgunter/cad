# A corner on a joined edge: designer report (joined-1)

## Recommendation

**An n-ary operator joins edges once, when its fold is over; a fold step's accumulation keeps every
vertex.** The naming then never needs to know where on a joined edge a point lies, because no later
member ever lands on a joined edge: when a later corner arrives, the vertex the join would have removed
is still a vertex, and the corner splits the edge on one side of it or the edge on the other. Which lost
region the corner touches is then read by identity, as it already is wherever no join intervened.
Confidence: `likely` on the design; `unsure` on one feasibility claim (S1, below).

The fork as filed (a kernel record of the removed vertex's place, a parameter read in the emitter, or
accept) asks how to recover a fact after it was erased. I recommend not erasing it. If the kernel cannot
fold over unjoined accumulations, my second choice is the smallest record (S2).
Terms. *Fold*: the n-ary door (`topo`, `boolean/nary.rs`) unions members one at a time; the body after
each step is the *accumulation*. *Join*: the output stage's removal of a valence-2 vertex whose two edges
lie on one carrier between the same two faces (`EdgeJoin {vertex, gone, kept}`); `kept` keeps its key and
becomes the longer edge. *Lost region* of a member face: the part no finished face holds. A *discard* is
one fragment of it that one step dropped; an *obstacle* is discards whose closures meet (N2). A *seam* is
a live edge along which a discard borders a kept piece.

## Premise check

1. **The brief's fact is right, and it has one cause.** Every channel in `borders.rs` that links discards
   (`bounds`, `touches`, `meets`, the lineage walk in `reached`) is exact while edges only split: a piece
   of an edge lies within it. The one event after which "descends from an edge a discard borders end to
   end" stops meaning "lies within it" is a join followed by a later split of the joined edge. The three
   symptoms in the two rows (the near half's under-link, the chain channel's over-link, `Discard::meets`'
   over-link) are all that event, as the 2026-12-21 re-measurement also concludes. `sure`.
2. **That sequence exists in one place: inside a fold.** A pair boolean, a split, a shell and a blend each
   join in their own output stage, and nothing of the same operation runs after. Across operations it
   cannot arise: an outer operation's parents are the inner body's finished faces, and no lost-region
   record crosses. So the problem is not "a join loses a point"; it is "a fold step finishes its
   accumulation, and the operator's later steps and its own records still refer to what the finish
   erased". `sure` on the reading, `likely` that no other door repeats it.
3. **So the question sits one level below where it was asked.** "Where does the record of the vertex's
   place live" is a recorded value where nothing should need recording. `borders.rs` holds five
   compensators for the mid-fold join: `Discard::whole` beside `seams`, the eager extension of earlier
   seams through `joined_edge`, the dropping of joined edges from `whole`, `stretch_through_joins`, and
   `joined_from`. The first row's "one fact spelled twice" is two of them.
4. **Accept is wrong, not merely incomplete.** N2 says lost regions meeting at a point are one obstacle,
   so the near corner is part of the divider and the far one is not. The two finished bodies differ (the
   corner stands elsewhere), so the names must differ, and alike in every order.

## Ratified text

- DESIGN, *Maximal faces and maximal edges*: "every door that finishes a body ends with a join of its
  joinable vertices". The sentence stands: the n-ary operator is the door, and its accumulation is not a
  finished body. What changes is `nary.rs`'s description of a step as a finished pair boolean. I found
  no ratified clause saying an accumulation is at rest (grep of `docs/DESIGN.md` and
  `crates/topo/README.md` only). `likely`.
- DESIGN `[operations.operators]`: "Within one operator, member order is not precedence", each glued
  class "is decided once, over all the members, before any fold step", and "an order that refuses where
  another builds is a kernel defect". The recommendation follows from it: a fold step's join is fold
  history that changes the complex the next member meets.
- Fork log row 171 (PR 5153; Ev: "the recommendation for 1 makes sense") took the closure rule on the
  ground that a name must not read a dead vertex's position, and built it by identity. S2 and S3 read
  such a position; S1 has none to read. A reason, not a ruling here. N2 itself needs no change.

## The answers as final states

**S1 (recommended). The operator finishes once.** Each fold step merges but does not join; after the last
step the door runs the join (`join_edges`, which already returns its `EdgeJoin`s) and finishes the body.
`Borders` records every step against a complex in which every vertex that ever ended a bordered stretch
is still a vertex. The final joins are read as a map only: a finished edge is the edges it covers
(`join_covers`), each reaching its own discards, and a join links nothing. Two discards that meet at a
vertex the final join removes were linked by `meets` when the later one was recorded, the vertex alive.
- *Makes true*: every link between discards is a judgement the kernel made (a split says "this point is
  on this edge"); the emitter adds none. `whole` and `seams` become one list, and four of the five
  compensators go. An edge key means one edge for the whole fold; today `kept` names the short edge
  before its join and the long one after.
- *Also true, off the naming*: which vertices a later member meets no longer depends on whether an
  earlier step joined them away. Today a corner inside the band of the plate's corner `(1,1,1)` meets a
  vertex in the orders that fold it before `m` and a plain edge in the others; under S1, a vertex in all.
- *Leaves possible*: nothing of this class in a union. The pair boolean still joins inside its one step,
  and `reached` there links every discard along one joined edge, so two lost regions on one joined edge
  with a stretch of the parent's own boundary between them read as one obstacle. The same rule cures
  it: state a step's stretches in the complex before the join, link two discards only where they share a
  stretch end (the `EdgeJoin`'s `vertex`), and apply the join as a map. `likely`; its own row.
- *Feasibility, apart from the ranking*: each step's result today is `T::Finished`, at rest, and tier 3's
  check 11 refuses a joinable vertex. S1 needs an accumulation type that is at rest except for maximal
  edges, and fold steps that take it as operand A. A joinable vertex is an ordinary vertex of a valid
  complex, so I expect every stage of `boolean_op_given` to be indifferent to one; not checked. `unsure`.
- *Reversible*: yes. The per-step join is one stage call.

**S2. The join records the removed vertex's point; the emitter keeps each seam as a closed arc of its
carrier.** `EdgeJoin` gains the point (a point, not a parameter: a later join may re-parametrise). The
emitter asks, under the band, whether a later vertex or piece edge lies in the arc, with the cover
reading the flush-edge rule already uses (`joined_along`, `NameRead::OnMemberEdge`).
- *Makes true*: the three readers of `seams`, and `meets`, become one interval test; right in every order
  outside the band. It is the general form: it would serve any future door that splits after a join.
- *Leaves*: the mid-fold join and `kept`'s two meanings; and a judgement the kernel never made (a corner
  against a dead point), made in the emitter, refusing `Escalated` in the band only in the orders that
  joined first. So one order can refuse where another names.

**S3. The kernel carries the interval** (the row's option 1: a parameter on `EdgeJoin`, carried on by each
later split's lineage). Right answers, but it is a mark for a vertex the complex says is not there, kept
in step by hand through every operation that splits an edge. S2 needs only an immutable fact of one join.

**S4. Accept, or refuse.** Accepting publishes a wrong table by member order, against N2. Refusing where a
later vertex lands on a joined seam is loud, but identity cannot tell the halves (the 40 join-first
orders give one outcome wherever the corner is), so it refuses the far corner too, and only in
join-first orders. Not a coherent final state.

**S5. Read the lost region geometrically** (each discard's boundary as arcs linked by contact; or a boolean
of each member against the finished body). Order-free by construction, but it judges again what the
kernel decided, so two descriptions of one contact can disagree; the second form runs n more booleans,
all on the coincident-face path.

## Worked example (`stepped_plate_and`, the near half, order (m, t, plate, dia))

`m` covers `[0,1] x [1,1.5]` of the plate's lower top, and its wall is coplanar with the riser over `x`
in `[1,2]`. `t` is a bar at `x` in `[0.2,0.4]`. The diamond's corner rests on `y = 1` at `x = 0.75`.
- *Today*: the plate's step merges `m`'s wall with the riser and joins the seam piece `[0.4,1]` to the
  riser's foot `[1,2]` at `(1,1,1)`. The joined edge leaves `m`'s `whole`. The diamond's corner then
  splits `[0.4,2]`, no channel places it on `m`'s half, and the right piece does not cite the diamond,
  though 16 other orders do. With the corner at `x = 1.6` this order answers the same, right by accident.
- *S1*: `(1,1,1)` is alive when the diamond folds in. At `0.75` the corner splits `[0.4,1]`, a piece of
  `m`'s seam, so `meets` links the diamond's discard to `m`'s obstacle, which `t` makes a divider: cited.
  At `1.6` it splits the riser's foot, which no discard borders: not cited. The final join then makes
  `[0.75,1]` and `[1,1.6]` (or `[1,2]`) one finished edge, which reaches only what each part reaches.

## For the orchestrator

- **The question for Ev**: "Within one n-ary operator, is the body maximal in its edges only when the
  fold is over, so that no fold step removes a vertex a later member may land beside?" The rule behind
  it: an operator's steps are not doors, and a record is read in the complex it was written in. I think
  it needs Ev, since it changes what a fold step's body promises.
- **Does it generalise?** Ev will ask. The merge stage has the same shape: a mid-fold merge erases the
  edge between two member faces, and `nary.rs`'s `lift` then reads by area (`overlap_as`) which member
  faces a later piece holds, with in-band refusals its module doc says depend on member order. I did not
  examine deferring the merge and do not recommend it here: coincident faces already make holdings more
  than identity. Name it as the open neighbour.
- **Not checked**: I built and ran nothing. That no merge re-creates the lost fact on this path, and that
  fold steps tolerate a joinable vertex in operand A, are from reading. The fixtures of
  `emit_union_borders.rs` and the rows' two 5-member shapes (120 orders each) are the measure.
- **Off the question**: `borders-records-a-join-twice-and-reads-lineage-three-ways` carries unrelated
  style findings (`group_member_edges`' duplicate arms, the empty `KNOWN_REFUSING`, cross-chain cycle
  detection). Split them off so the row can close with the fork.

## Summary
1. Recommend S1: the n-ary door joins edges once, after its last fold step; steps keep every vertex.
2. Reason: "which side of the vertex" is lost only by a mid-fold join followed by a split; without that
   join every link between lost regions is an identity the kernel itself made.
3. It follows `[operations.operators]` (order is not precedence) and row 171's ground; N2 is unchanged.
4. Fallback S2: `EdgeJoin` records the removed vertex's point and seams become carrier arcs compared
   under the band. S3 (kernel-carried interval), S4 (accept or refuse) and S5 (geometric re-read) lose.
5. Open: fold steps over an accumulation not yet maximal in edges are unverified; the merge stage shows
   the same pattern and is left unexamined.
