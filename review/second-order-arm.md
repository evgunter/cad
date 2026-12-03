# Review A: PR 8142, second-order-arm, frozen head `04fefe7f45`

**Verdict: APPROVE-WITH-FIXES.** The arm's readings are sound Taylor arguments, and the moved
fact is right for every reader this PR adds. Two fixes are owed:
- composing with 8153 as ruled reds every witness (MAJOR-1), and the PR body's merge claim is wrong;
- the arm's own soundness guards have no row that can go red (MINOR-1).

**Probes** are on `embedcorner/review-second-order-arm-a`: env-switched mutants (`REVIEW_MUT`)
in `injective.rs`/`validate.rs`, the row `wedge_end_doors::review_probe_moved_ties_match_a_fresh_read`,
and logs in `review/second-order-arm-probes/`.

**Focused set** (`run.sh`, green at baseline): topo `second_order_rows` and `margin_reach_rows`;
33 sweep rows (`wedge_end_doors::*`, the kiss, `a_tied_vertex_is_kept_as_a_fact::*`, the
bore-rim lenses, `tang_circle_cylinder::*`).

## Claims

1. **Taylor's argument: HOLDS** (derivation and inspection).
   - The zero lies on ψ, checked at each shape (`is_zero(on_side)`).
   - `Psi::second` matches `rate`'s gradient, with the right Hessian per carrier, and the
     `/|Φ_w|²` interval is a valid lower bound in metres.
   - Edge rate ≤ ε/L₄ (check 4's farther-face lever), sagitta just past Kε at L ≤ L₄: the dip
     past ψ is ≤ ε/(4K), crossing within L/K, so in band.
   - A true re-meeting inside R makes the enclosure straddle zero, so the pair splits.
     Circle/line contacts cannot re-meet, so no body was built. Caveat: NOTE-1.
2. **Lever is tier 3's run: HOLDS (edge), UNPINNED (vertex).**
   - Edge uses `extent_of` (lesser face run); vertex uses `tie.arm`.
   - Mutant `bigrun` (sagitta ×10⁶, lever 1000× long) reds only the two unit rows.
   - Mutant `vbigrun` (same on the vertex arm) reds **nothing**.
3. **Horn code gone: HOLDS.**
   - No `HORN_PIECES` or `b_O″` reading in `crates/topo/src` (`03e5df4c5`).
   - A kept horn on a plane face (the cusp line's cap; the plate top at 5v1/11v1) is read by
     main's first-order readings: its own plane is a carrier the others leave at a crease
     (`departure`'s carrier arm), plus the plane through the shared vertex (`one_shared_vertex`).
   - The strut walls go to the edge arm.
   - `interim`'s refusals land on pairs (1v1,2v3) and (1v1,5v1) holding the horn face, so these
     pairs need a smaller cell (likely).
4. **Pitfalls 3/4: HOLDS** (inspection).
   - An undecided or unbounded κ fails `definite_as` and the pair splits.
   - No in-band refusal from a cell; `Err(())` refuses only where no face has a carrier.
   - See S-3 for `extent: None`.
5. **Direction is the fact's: HOLDS.**
   - Witnesses pass in all four poses, the mirror included.
   - Mutant `toward` reds the tangent hole.
   - Mutant `notoward` (`|bend|`) reds nothing, as expected: either strict sign of Δ″ parts the
     sides, so `toward` is a consistency guard, not a soundness one.
   - Face order is symmetric (`find_map`'s ±, `sx == flip(sy)`, both separators tried).
   - The parting is ⊥ the ray by construction; a near-zero parting is refused by tier 3.
   - **Moved fact under rigid motion and mirror: HOLDS for this arm, DEMONSTRATED** by the probe
     row (moved tie vs a fresh tier 3 read of the image, all three ops).
     - Turned: edges, ray, across and parting agree.
     - Mirrored: the fresh read has the edges swapped and across/parting negated, i.e. the same
       fact "edges[1] past edges[0]". The arm reads only edges, ray, unit parting and arm.
     - **`sides` goes stale** (MINOR-2).
   - Mutant `nomove` reds the tangent hole and the probe, so `ad8b53f60` is pinned.
6. **`tied_apart`: HOLDS by inspection, no bodies built.**
   - Three faces at v: only the pair is read.
   - A vertex plus an edge shared: `vertex_alone` is `None`.
   - Corner side's sine just past the band: at small cells both sides read "on ψ", `None`,
     split (fail-closed).
   - A line side: y″ = 0. Soundness rests on the sides' own jets (projection only under-reads)
     and on the arm's own slope check, not on ψ's direction.
7. **`kappa_rel` gap: HOLDS.** `injective` never reads `TiedVertex::across`, only `parting()`
   (`injective.rs:593`). Any projection under-reads the separation.
8. **Nothing certifies that should not: HOLDS on what ran; mostly UNPINNED.**
   - CI moves no negative.
   - `a_nested_aligned_touch` reads `Crosses` under every mutant (the witness search, not this arm).
   - `noalong`, `noonside`, `noslope`, `noopp` and `vbigrun` red **nothing**: tier 3 refuses
     the near misses first, so no negative reaches this arm (MINOR-1).
9. **Mutants reproduce: HOLDS** for `sign`, `refuse`, `toward` and unmoved facts. My
   long-lever mutants are in 2; the hull mutant is moot.
10. **Sign home: HOLDS.** No `tied_germ_turn` in the diff.
11. **Composition with 8153: FALSIFIED, DEMONSTRATED** (MAJOR-1). The shape
    `Uncertified{shared: Vertex(v), arm: SecondOrder}` matches; the placement does not.
12. **CI: HOLDS.** Kernel run 47207540569 is red only on cone-legs (×3 eps), `recourse_roster`
    (stops on `containment_test_gap`), and the two inherited slow-set rows with the PR's
    messages. Not re-run on main; the PR reports both on `14edcbed9`.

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

Exercised: Q1, Q2 (pattern grep, one hit), Q3, Q4, Q5, Q6, Q7. **Q8 not done in full**
(`injective.rs` is about 37k lines; I read the touched regions and `Psi`, and the
`TiedVertex`/`Tier3Facts` part of `rest_facts.rs`).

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
- **S-7** PR body, sibling section: the composition claim is false (MAJOR-1). **sure**.
- **S-8** `.config/nextest.toml:9-13`: timings in a comment justify slow-set entries, and
  nothing re-measures them. **unsure** (the file's convention).
- **S-9** Class, not instance: the refusal side is pinned only through `toward`, because every
  body that would make the arm refuse stops at tier 3. Look for the same gap in other E7 arms
  that lean on tier 3 refusing first. **likely**.
