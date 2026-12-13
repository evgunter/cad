---
id: a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget
kind: issue
title: A touching pair no halving can sign is typed stuck early, so an ask the depth floor no longer stops does not spend the pair budget before it refuses
status: open
opened: 2026-12-10
priority: P2
cost: M
---


## Finding

Filed by EMBEDCONE's cell-floor unit
(`a-cells-depth-floor-is-read-off-its-own-area-not-one-count-per-pair`,
PR 8930). With the walk's depth floor read per cell
(`crates/topo/src/clearance.rs`, `below_floor`), a touching pair that no
halving can sign is no longer stopped when both cells' halvings together
reach forty. It is split until a cell reaches `2^-40` of its window or the
whole query reaches the pair budget, and the second comes first: the ask
refuses `Budget(Pairs)` after 65,530 splits where it refused
`Uncertified` in a few thousand. The verdict class does not move (a
refusal either way); the cost and the refusal's name do.

**Witnesses** (hosted `probe.yml`, the gate-log harness, current main
against the unit's head; run ids in PR 8930's body):

- `mesh` `reach_probes::a_cone_face_met_on_its_axis_meshes_at_every_delta`:
  21 refused asks either way; 18 of them `Budget(Pairs)` after, where
  before 12 were `Uncertified { Departure }` at a vertex and 6
  `Budget(Depth)`; splits 295,656 → 1,189,176.
- `sweep` `self_intersection_proves_injectivity::a_cone_cut_a_millionth_past_a_graze_is_refused_at_its_apex_and_a_hundred_thousandth_is_embedded`:
  every `10⁻⁶` pose spends the pair budget (65,530 splits) where it
  refused at the apex in 1,404 to 1,840.
- `review_5956_r1_probes::r1_other_half_angles` and `r1_apex_down`: 4
  refusals each, now `Budget(Pairs)`.

**The class.** A pair whose reading names a part stuck at a shared cell,
which no smaller cell of either side can clear, should be typed at the
reading and refused there, not split to a budget. EMBEDWALK's
`a-sphere-sides-row-beside-a-stuck-part-is-not-typed-stuck-so-cylinder-sphere-refusals-still-reach-the-floor`
is one instance on a sphere's side; PR 8703's class (a side a row bounds,
unsigned against a partner stuck at its edge's end) is another. This row
is the cone–plane pairs beside an apex or a shared ruling that the floor
no longer stops.

**Asked first:** which of the witness pairs the reading can type as stuck
(both cells holding the shared vertex or ruling, the separator's rate
signed nowhere on a smaller cell), and whether that typing is the same
one the sphere row needs.

## 2026-12-10 — `split_by`'s floor ignores the partner

`split_by` refuses a pair at the floor when the cell it would halve is at
the floor, even if the partner is still large; it does not move the
halving to the partner. On both reviews' corpora, a mutant that does
fall back to the partner moved no verdict. A pair typed stuck early
would make the question moot; until then it is noted here.

## 2026-12-11 — the census's remaining `Pairs` are this class (embedcone/apex-funnel)

On main `80588231f1`, trace tree `embedcone/apex-funnel-t3-sw` (run
48828731325), default ε: each refusing ask of `r1_other_half_angles` (cone
`2v1` against planes `5v1`, `6v3`) and `r1_apex_down` (cone `3v1` against
`4v7`, `5v1`) splits one pair at `Departure` across the shared apex vertex
35,000 to 40,000 times, and splits it by distance 20,000 to 35,000 times.
The cells are of equal size, most splits have no refining side, and the
ask reads 16 `Local` exits in all. `mesh`'s `a_cone_face_met_on_its_axis…`
(run 48828737430) reads the same at a shared edge: about 41,000
`Departure` splits with no refining side and 24,000 distance splits per
ask. At ε 1e-6 the r1 rows refuse this way 56 and 38 times (run
48753470869). At 1e-12 they hold. Measurement table:
`the-apex-census-rows-…`, dated section of 2026-12-11.


## 2026-12-12: routed pairs stop at their own pair depth (EMBED's `embed/wedge-clears`)

On `embed/wedge-clears`, a pair of two faces that share an edge which
distance does not clear goes to the certificate. Such a pair now refuses
at its pair depth (forty halvings of the two cells together) with the
certificate's reading, while every other pair keeps the per-cell floor.
The sweep witness above, renamed
`…a_cone_cut_a_millionth_past_a_graze_is_refused_at_its_apex_and_a_hundred_thousandth_is_embedded`,
now reads `Uncertified { Departure }` between the cone and the plane in
every `10⁻⁶` pose, at about 15,000 to 21,000 splits (gate profile,
default ε), not `Budget(Pairs)` at 65,530. This row's class, a stuck
pair typed at the reading, is unchanged for pairs that are not routed.
