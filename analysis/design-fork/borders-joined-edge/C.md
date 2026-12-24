# A union's names where a corner rests on a joined edge — report

## Recommendation

**Join edges when an operator finishes, and not at each fold step inside it.** A union folded over n members is one operation; its accumulation between steps is construction state. Today every step ends with the edge join, so each step erases a vertex that the next step's geometry, and the naming, still needs. If the fold keeps its cut vertices until the last step, a later corner on that line is decided by the kernel, in the ordinary way, against edges that each belong wholly to one side. The naming then needs no answer to "which half?", because no edge has halves.

**With it, replace the naming's backward lineage chase by one set per lost region, carried forward**: the cells (edges and vertices) of the accumulation in the region's closure. A step that splits a cell in the set puts both pieces in the set. Two lost regions are one obstacle exactly when their sets share a cell.

Confidence: *likely* on the whole. *Sure* that the defect begins at the mid-fold join (measured below). *Likely* that the kernel side is sound for every arrangement.

The rule for Ev: **the subdivision a fold works on only gets finer until the operator finishes; maximal edges is a property of the finished body.** It follows from DESIGN `[topology.conventions]` ("every door that *finishes* a body ends with a join") and NS5 of `names/README.md` (a name reads descent from the records and never reconstructs it).

## Premise check

1. **The missing fact is not absent from the kernel; the kernel deletes it.** The brief asks how the naming should learn what a point on a joined edge touches. The boolean step already classifies the corner against the accumulation's edges. It cannot say which half only because the previous step made the two halves one edge. The problem is one level down from the naming, in `nary::run_members`, where each step goes through `finish_output` and its `join_stage`.
2. **The rows' options 1 and 2 both rebuild that deleted vertex** (as a parameter, or a point) and then decide again, in a second place, where the corner lies against it.
3. **There is a second, separate flaw in the same reader.** An edge split keeps the parent's key on one of the two pieces, so "descends from edge e" also holds for a piece cut off *before* the region bordered e. That is `a-direct-operands-own-split-lineage-climbs-to-a-live-sibling-seam` (P2). It has no join in it, so no answer about joins alone fixes it. The forward-carried set does: it applies only splits made after the region was recorded.
4. **It is a design question**, since the coherent answers put the fact in different layers. It is not a question about N2: N2 already decides what the right table is.

## Measured

A scratch patch (not pushed) skipped `join_stage` and the at-rest joinable-vertex check inside the n-ary fold only, last step included. `borders.rs` was unchanged. The divider walls were read straight off the fold for every split face. "Main" is the same readout without the skip.

| shape (`stepped_plate_and`) | orders | main | fold not joined |
|---|---|---|---|
| divider beside the joined seam, 3 members | 6 | 2 tables (4 / 2) | **1**, the one the fixture calls right |
| 5 members, diamond on the near half | 120 | 2 tables (81 / 39) | **1**, diamond cited |
| 5 members, diamond on the far half | 120 | 2 tables (119 / 1) | **1**, diamond not cited |
| 5 members, corner exactly on the removed vertex | 120 | 80 build with 2 tables (41 / 39), 40 refuse | 80 build with **1** table, diamond cited; 40 refuse |

So one change turns both the over-link and the under-link right, with the present reader. That is the evidence that the join is the cause. The 40 refusals in the last row are the same count with and without the join, so they are a separate defect (end of this report); that row is order-free only among the orders that build.

What the probe does **not** show:
- *Published names.* An earlier, cruder run left finished bodies unjoined, and the emitter refused (`UnsupportedSeamVertex { NoEdgePair }`) at a vertex between two collinear edges. The step emitter, `name_boolean`, runs on every accumulation, so it must be able to name such a vertex there. This is work the design requires. The published table is read off the joined body and does not change in kind.
- The forward-carried set was not built. That it fixes the P2 is by reading.
- The wider union and topo suites were not run to completion under the skip, and no curved case was measured.

## The final state

**Kernel.**
- A step of an n-ary operator closes struts, merges faces and describes edges as now, but does not join edges. Faces still merge at each step: a boolean refuses neighbouring coplanar operand faces (`NonMaximalFaces`), and a merge deletes a vertex only with a loose seam edge.
- After the last step the operator joins once, runs the full at-rest gate and returns the finished body, with the joins as one list (`EdgeJoin`) apart from the steps' records. The pair boolean is the one-step case of the same path.
- The accumulation gets **its own type**: it has passed every at-rest check except "no joinable vertex", and only the join turns it into a finished body. No public door returns or takes it, so an unjoined body cannot leak. `T::Finished` keeps its meaning. The at-rest validator already treats the joinable-vertex and mergeable-face checks as separable from the rest (`validate::kept_via`), so the type states a boundary that exists.
- Members are finished bodies, so a nested union is joined before an outer one reads it, as today.

**Naming (`Obstacles`).**
- Each lost region holds one set of live cells, plus the edges that died with it, which is what joins two fragments of one face across a dead chord. Each step maps the set forward by that step's own splits, fusions and copies.
- Gone: `whole`, `seams`, `touches`, `meets`, `joined_from`, `split_from`, `up_lineage` and `stretch_through_joins`' use here, i.e. the five partial spellings that `borders-records-a-join-twice-and-reads-lineage-three-ways` lists.
- Obstacles are linked on the unjoined accumulation. A finished edge then meets the obstacles of each edge it covers (`topo::join_covers`), **without linking them to each other**. Today `reached` links every region that one joined edge reaches. That is wrong where a joined edge covers seam, foreign wall, seam: the two regions share no point. (By reading; it can also occur in a pair boolean. No fixture.)

**Worked example.** Plate with a riser at y = 1 for x in [1, 2]. Member `m` covers the top beyond y = 1 for x ≤ 1, its wall flush with the riser. The top's edge there is `m`'s seam [0, 1] and the riser's foot [1, 2]. A diamond's corner lands at x = 0.75.
- *Today*, order plate, `m`, diamond: `m`'s step makes one edge [0, 2]. The diamond splits it at 0.75, and the record cannot say whether `m`'s region touches 0.75, so the diamond goes uncited.
- *Proposed*: the diamond splits the edge [0, 1], which is in `m`'s set. The new vertex joins the set, the two regions share it, and they are one divider. At x = 1.6 the diamond splits [1, 2], in no set, and is not cited. At x = 1 it meets the live vertex, an end of `m`'s seam, and is cited.

**Why order-free.** The closure of a lost region is a set of points and does not depend on order. If the subdivision is only refined, a cell is wholly inside the closure or its interior is outside it, so membership is exact at every step. The finished body is still unique: maximal edges over a face partition is a canonical form (PR 3881), so joining once gives what joining n times gives.

**What it leaves possible.** A later corner within the undecided band of a kept cut vertex refuses, where joined it might build. That is right, since whether the two regions touch is then undecided. Orders that make the two points the other way round already compare them.

**Reversible?** Yes. No stored format or name grammar changes.

## Ratified text

- `docs/DESIGN.md` `[topology.conventions]`, "every door that can leave a mergeable pair ends with a merge … every door that finishes a body ends with a join": the proposal follows it. Add one sentence: *a fold step inside an operator finishes nothing; its accumulation is joined when the operator is done.* Provenance: maximal edges is PR 3881 (Ev: "sounds great!", after asking for "a rule that's provably correct, even if it would require restructuring"). Its check was put at rest, with construction state exempt, by PR 4251 (Ev: "1 makes sense"). Neither asked for a join between fold steps; it came with reusing the pair boolean as the step. PR 3881's argument is about the operation's *output*.
- `names/README.md` N2: no change of meaning. One clarifying clause: the closure is read on the subdivision the cuts made, before edges are joined.
- NS1 says a union's name reads the pairwise verdicts "and never a fold step's". Read literally, `Borders` already breaks this, as `Holdings` would. The sense that `nary.rs` states for holdings is that a step's reading is allowed where it is the geometric truth, and so the same in every order. Worth saying so in NS1; propose it separately.

## Alternatives

**B. The kernel records where the removed vertex lay, and later splits carry it (the rows' option 1).** Final state: a joined edge holds its ordered constituents with the points between them, and each split distributes the list. Coherent, and it gives the same tables. It loses because:
- the edge is then stored twice, once joined and once as the unjoined subdivision, kept in step by hand through splits, grafts, reversals and further joins;
- each split must decide the corner against the recorded point, a decision the boolean makes itself if the point is a vertex. `[one-way.readings]` allows one.

It wins only if operand edges must be maximal at every step. The strongest reason for that is that kernel arms reached only by unjoined operands lost their coverage when the at-rest check landed (`door-arms-only-a-hand-split-operand-reached`). This is the runner-up, and the fallback if some boolean arm cannot take such a vertex.

**C. The emitter compares points along the carrier (option 2).** Taken to its clean form: each lost region keeps its boundary as curve segments, and two regions meet when their boundaries do. No lineage at all, and order-free by definition. It loses because the naming would re-decide, with its own margins, contacts the boolean has decided, and the two could disagree; it also needs the geometry of dead edges on every carrier kind. In the narrow form it is B with the point reconstructed rather than recorded, against NS5.

**D. Derive obstacles from the finished body and the members alone.** `plane_pieces.rs` does this for a split's section faces, whose parent is a whole plane. A boolean's parent face is trimmed, and the pieces' own loops do not say which lost parts connect along the parent's trimmed-away boundary. That takes a second arrangement of the parent face, on every surface kind. Semantically the purest, but a second boolean.

**E. Read lost regions from the pairwise judgements.** Order-free by construction, but whether two members' lost regions touch *on this face* is a fact about three bodies that no pair holds.

**F. Change N2 so a point contact does not link (interior reading).** This removes the near-half case only. The over-link beside a joined seam has no point contact in it and stays. Ev ruled for closure on PR 5153.

**G. Accept and document (option 3).** Not coherent: N2 promises one table in every order and the code publishes two, silently.

**H. Stop the lineage walk at a live ancestor (the P2 row's suggestion), alone.** By that row's own measurement it swaps the over-link for the under-link: 40 of 120 orders wrong.

## Confidence

| Claim | |
|---|---|
| The mid-fold join is the cause of the order dependence in these shapes | sure (measured) |
| No answer confined to joins fixes the sibling-lineage P2 | sure (no join in it) |
| The finished body is unchanged by joining once | likely (PR 3881's uniqueness, proved there for planar faces) |
| The boolean takes joinable vertices in the accumulation in general | likely: `recl.rs` handles the "wide sector" such a vertex makes, and under the probe every order of the first three shapes built, and the fourth refused no more orders than main; curved carriers unmeasured |
| The forward-carried set replaces all the channels | likely (not built) |
| B gives the same tables as the recommendation | likely |

## For the orchestrator

- **Build order.** (1) The accumulation type and the single join. (2) The step emitter naming a vertex between collinear edges. (3) The forward-carried set. Pin the 3-, 4- and 5-member shapes in every order. If (1) meets an arm that cannot take the vertex, that arm is a kernel defect to file; B is the fallback only if it cannot be fixed.
- **Contact records.** A join carries records citing the removed vertex onto the edge. With one join at the end this happens once, over the accumulated records. `free_vertices` must then see every step's, not the last step's.
- **Off the question, found by the probe:** on main, with the 5-member shape's corner exactly on the removed vertex, 40 of 120 member orders refuse `FoldStep { VertexReadTwice }` (order m1, m2, `t`, diamond, plate is one) while 80 build. Leaving the fold unjoined does not change that count. DESIGN `[operations.operators]` calls that a kernel defect. Not filed; it belongs on BORDERS or ONEDOOR.
- **Error in the brief:** none of substance. "Nothing in the record says so" is right; the reason is that the record is destroyed.
- **Tracker drift:** `work/borders/plan.md` still lists `borders-records-a-join-twice…` as P3; the row is P1.
- Probe patch: uncommitted in `/root/.local/share/cad-work/dz-joined-3`. Readout: `b2.log` (main) and `u2.log` (fold not joined), beside this report.

## Summary

1. Join edges once, when the operator finishes; a fold step's accumulation is construction state, with a type of its own.
2. The naming keeps, per lost region, one set of live cells carried forward; two regions are one obstacle when their sets share a cell.
3. Measured: skipping the mid-fold join alone gives one table in every order where main gives two.
4. Runner-up: the kernel records the removed vertex on the joined edge. It stores the subdivision twice and decides the corner twice.
5. No name grammar or N2 meaning changes; DESIGN `[topology.conventions]` gains one sentence.
