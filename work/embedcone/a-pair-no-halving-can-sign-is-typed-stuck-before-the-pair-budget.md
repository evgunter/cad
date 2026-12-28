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
- `sweep` `self_intersection_proves_injectivity::a_cone_cut_a_millionth_and_a_hundred_thousandth_past_a_graze_is_embedded`:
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

## 2026-12-13 — the cone cut a millionth past a graze certifies once no run gates a cell (EMBED no-run-gate)

Evidence only; the status is EMBEDCONE's. On `embed/no-run-gate` with main `7adcfa85a9` and near-run `7698d5dab5` merged, `a_cone_cut_a_millionth_and_a_hundred_thousandth_past_a_graze_is_embedded` reads `Embedded` at `δ = 10⁻⁶` in every pose, at f64 and the default ε. It takes 272 to 387 splits, with 70 to 120 cells certified and 3 pairs by kind. On main the walk spent the whole pair budget there. The row re-pins it `Embedded`, and its Interval twin still refuses at the apex window. This body no longer reaches the pair this issue types. The apex census rows above were not re-read.

## 2026-12-15 — the needle funnel at `1e-6` is a few bands across at its cut (EMBEDWALK, `embedwalk/funnel-rest`)

Measured on main `2bc8597ba0` with the gate-log harness and a census of
the touching splits (probe branches only, nothing committed).

**The refusals.** `mesh` `reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`
at ε `1e-6` refuses `Budget(Pairs)` on 10 of the 11 asks that finished
before the harness's 3,000 s cap (run 49704990225). Each pair is a cone
against the cut disc (`1v3`/`5v1` above the cut, `3v1`/`4v3` below). The
cut at `h = 10⁻³` is where the funnel's radius is `2·10⁻⁵`: two bands of
`10ε`. The cut disc is about four bands across, and the tip above it
narrows from there to its apex. Every pair of points across the disc or
the wall beside it is within a few bands. Whether such a body can be
certified at that ε at all is open. If it cannot, the refusal should be
typed in the band, not the pair budget. `the_unit_funnel_cut_near_its_apex_meshes_at_every_delta`
embeds all 127 of its asks at `1e-6` on this main.

**How the budget goes.** On main, 75% of the splits are the disc lean
(`Refine::disc`, past `LEAN`). They halve disc cells down to 10⁻⁴ bands
against a cone cell that spans the whole cone (10⁵ bands), and the
disc's reading still fails `Local` at every depth (run 49692673904).

Two other ways of splitting were probed; both still refuse every ask:
- Bounding the disc lean at the band (lean past `LEAN` only while the
  disc's cell is wider than the band) leaves both cells about a tenth of
  a band across, both presented with `refine` `None` (run 49696775641).
- Halving a long cell across its greatest reach (EMBEDWALK's
  `a-cone-cell-whose-speed-varies-eightfold-…` probe) also refuses
  every ask (run 49704862461).

So no split choice reaches these pairs. What would reach them is typing
them in the band, as the slab caps' row does for faces that share
nothing
(`work/embedwalk/a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk.md`).

**The floor fallback, re-measured.** The 2026-12-10 note above asked
whether `split_by` should halve the partner once a cell is at the floor.
It was probed on the `1e-12` needle cone cut `10⁵ ε` from its apex, with
long cells halved by reach. There it turns the part below the cut's
`Uncertified { Departure }` refusals at the floor into `Budget(Pairs)`
refusals, at about 310 s each (run 49710582244, against 49703053743). It
moves no verdict and costs more, so it was not built.

## 2026-12-24 — one witness is certified, not typed (embedgate)

The cone cut a millionth past a graze is embedded in every pose, in one split.
`injective::bows_off` signs the cone across the sliver's whole width, from one
shared ruling to the other. Its row is now
`a_cone_cut_a_millionth_and_a_hundred_thousandth_past_a_graze_is_embedded`.
The other witnesses here were not asked again.
