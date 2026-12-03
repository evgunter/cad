# Review A: PR 8142, second-order-arm, frozen head `04fefe7f45`

**Verdict: APPROVE-WITH-FIXES.** The arm's readings are sound Taylor arguments, and the moved
fact is right for every reader this PR adds. Two fixes are owed:
- composing with 8153 as ruled reds every witness (MAJOR-1), and the PR body's merge claim is wrong;
- the arm's own soundness guards have no row that can go red (MINOR-1).

**Probes** (this branch): `REVIEW_MUT` mutants in `injective.rs`/`validate.rs`, row
`wedge_end_doors::review_probe_moved_ties_match_a_fresh_read`, logs and `run.sh` in
`review/second-order-arm-probes/`. Focused set, green at baseline: topo `second_order_rows`,
`margin_reach_rows`; 33 sweep rows (`wedge_end_doors::*`, kiss, tied-vertex, lenses, TANG).

## Claims

1. **Taylor: HOLDS** (derivation). Zero on ψ checked per shape (`is_zero(on_side)`); `Psi::second`
   matches `rate`'s gradient and each carrier's Hessian; `/|Φ_w|²` is a valid metre bound. Edge
   rate ≤ ε/L₄ (check 4's farther-face lever), sagitta just past Kε at L ≤ L₄: dip past ψ
   ≤ ε/(4K) within L/K, in band. A true re-meeting in R straddles, so it splits (circle/line
   contacts cannot re-meet; no body built). Caveat NOTE-1.
2. **Lever is tier 3's run: HOLDS (edge), UNPINNED (vertex).** `extent_of` / `tie.arm`. Mutant
   `bigrun` (lever 1000× long) reds only the two unit rows; `vbigrun` (vertex) reds **nothing**.
3. **Horn code gone: HOLDS.** No `HORN_PIECES`/`b_O″` (`03e5df4c5`). A kept horn on a plane face
   (cusp-line cap; plate top at 5v1/11v1) is read by main's first-order readings: its plane is a
   carrier the others leave at a crease, plus `one_shared_vertex`; strut walls go to the edge
   arm. `interim`'s refusals hit pairs holding the horn face, so they need smaller cells (likely).
4. **Pitfalls 3/4: HOLDS** (inspection). Undecided/unbounded κ fails `definite_as`, so it splits;
   `Err(())` refuses only with no carrier. See S-3 for `extent: None`.
5. **Direction is the fact's: HOLDS.** All four poses pass, mirror included. `toward` reds the
   tangent hole; `notoward` (`|bend|`) reds nothing, as expected (either strict sign of Δ″
   parts the sides: consistency, not soundness). Face order symmetric; parting ⊥ ray by
   construction; near-zero parting refused by tier 3.
   **Moved fact under rigid motion and mirror: HOLDS for this arm, DEMONSTRATED** (probe row vs a
   fresh tier 3 read, all three ops). Turned: all agree. Mirrored: fresh has edges swapped and
   across/parting negated, the same fact. The arm reads only edges, ray, unit parting and arm.
   **`sides` goes stale** (MINOR-2). `nomove` reds the tangent hole and the probe.
6. **`tied_apart`: HOLDS by inspection, no bodies built.** Three faces: only the pair is read.
   Vertex plus edge: `vertex_alone` is `None`. Sine just past band: small cells read both sides
   "on ψ", `None`, split (fail-closed). Line side: y″ = 0. Soundness rests on the sides' own
   jets and the arm's own slope check, not on ψ's direction.
7. **`kappa_rel` gap: HOLDS.** Only `parting()` is read, never `across` (`injective.rs:593`);
   any projection under-reads the separation.
8. **Nothing certifies wrongly: HOLDS on what ran; mostly UNPINNED.** CI moves no negative;
   `a_nested_aligned_touch` reads `Crosses` under every mutant (witness search, not this arm).
   `noalong`/`noonside`/`noslope`/`noopp`/`vbigrun` red **nothing**: tier 3 refuses near misses
   first, so no negative reaches the arm (MINOR-1).
9. **Mutants reproduce: HOLDS** (`sign`, `refuse`, `toward`, unmoved facts; hull moot). 10. **Sign home: HOLDS** (no `tied_germ_turn`).
11. **Composition with 8153: FALSIFIED, DEMONSTRATED** (MAJOR-1). The shape
    `Uncertified{shared: Vertex(v), arm: SecondOrder}` matches; the placement does not.
12. **CI: HOLDS.** Run 47207540569 kernel: cone-legs ×3 eps, `recourse_roster`
    (`containment_test_gap`), the two inherited slow-set rows. Not re-run on main.

## Findings

**MAJOR-1 (DEMONSTRATED): 8153's interim refusal, placed as ruled, reds all three witnesses.**
- **Probe:** mutant `interim` ports 8153's `departure` wrapper onto this head: where this
  head's `departure` would split and a near vertex holds a kept tie, it refuses
  `SecondOrder` at the vertex.
- **What reds:**
  - the kiss;
  - `a_box_over_the_cusp_line…` (`cusp ∪` refused at Vertex(6v1), faces 1v1/5v1);
  - `a_plane_tangent_to_a_hole…` (`plate ∪ cutter` refused at Vertex(11v1), faces 1v1/2v3).
- **Why:** any pair near a tied vertex that this arm or a corner reading certifies only after a
  split is refused at depth 0, End-edge cells at the strut's horn ends included.
- **Body's claim is wrong:** it says the refusal is kept "only where `tied_apart` does not
  certify". The second to land must narrow the rule, or the ruling be revisited
  (`mut-interim.log`).

**MINOR-1 (DEMONSTRATED): five soundness guards survive their mutants on the focused set.**
- `injective.rs:1326`: zero on ψ (`noonside`).
- `:1399`: every zero along the edge (`noalong`).
- `:1475`: opposite sides (`noopp`).
- `:1476`: equal slopes (`noslope`).
- `:1479`: the vertex lever (`vbigrun`).

The PR dropped the horn reading because "a guard no row can red is a finding"; these meet the
same bar. Unit rows over hand-built `Presented` pieces, as `second_order_rows` does for
`curves_off`, would pin them.

**MINOR-2 (DEMONSTRATED, latent): under a reflection, `Tier3Facts::moved` (`rest_facts.rs:242`)
keeps `sides`, which then arrive at v.**
- `mirror` reverts the body (each half-edge's start becomes its end); `moved` keeps the keys.
- The probe prints `sides-leave-v [false, false]` for all 4 mirrored ties.
- Check 9's `ray_pair` matches `tie.sides() == [x, y]` (`validate.rs:9601`), so on a mirrored
  image it would read `Unread`. Nothing reads a moved body that way today.

**NOTE-1 (BY-INSPECTION, unsure reachable): the edge arm reads no first-order rate of its own.**
- It takes the rate from check 4's End verdict, read at stations only (`work/select/a-wedge-end-is-legal-by-its-stations-not-certified-along-the-edge.md`, open).
- A rate of a few ε/L between stations, opposite to κ, would cross ψ while the arm certifies.
- Reach needs two analytic faces (NURBS-adjacent edges get no class), so it is implausible.
- This PR is the first to certify `Embedded` from that verdict, and the issue does not name it.
  The vertex arm checks its own slopes.

## Style

Exercised Q1–Q7 (Q2 by pattern grep: one hit). **Q8 not in full**: `injective.rs` is ~37k
lines; read its touched regions, `Psi`, and `rest_facts.rs`'s tie part.

- **S-1** `injective.rs:535`, `:597`: `Tie.across` is the unit whole parting;
  `TiedVertex::across` is the horn's in-plane direction. One name, two meanings, right where
  that difference was a known gap. **sure**.
- **S-2** `injective.rs:597`: the unit parting spelled again. `read_tie` already has
  `square.direction_and_length()` and stores it as `across` for a non-horn tie: a second home
  for "the tie's direction". **likely**.
- **S-3** `injective.rs:1356`: `extent: None` gives `Ok(false)`, which `departure` splits to
  depth. No depth gives a run, so this is the depth-40 walk the interim lane exists to avoid;
  it belongs with `Err`. **likely**.
- **S-4** `injective.rs:1379`: `Result<bool, ()>` is a tri-state as a unit error, its meaning
  only in prose. **unsure** (taste).
- **S-5** `injective.rs:1512`: `tied_side` takes whichever corner side lies on ψ, never checking
  it is the tie's edge. Sound (the heights are the side's own), but `toward`/`tie.arm` are then
  read against an edge the fact does not name. **unsure**.
- **S-6** `rest_facts.rs:21-22`, `:239-240`: "every other fact is a length, a class or a key,
  the same on the image". False for `sides` under a mirror (MINOR-2). Q4 code-drift: check 9
  relies on it. **sure**.
- **S-7** PR body, sibling section: composition claim false (MAJOR-1). **sure**.
- **S-8** `.config/nextest.toml:9-13`: comment timings justify slow-set entries, never
  re-measured. **unsure** (the file's convention).
- **S-9** Class, not instance: the refusal side is pinned only through `toward`, because every
  body that would make the arm refuse stops at tier 3. Look for the same gap in other E7 arms
  that lean on tier 3 refusing first. **likely**.
