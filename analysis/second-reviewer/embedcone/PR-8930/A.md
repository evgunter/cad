## Review: PR 8930 (`embedcone/cell-floor`), frozen head `e356b9a8db`

**Verdict: APPROVE-WITH-FIXES.** I found no false certificate. Every row that moves is a refusal that became a verdict I could check independently, or one refusal that became another. The fixes owed are an unnamed 12× cost, one floor branch that no test reaches, and stale prose. None of them is MAJOR.

PR CI on `e356b9a8db` is green (CI 48696156582, closure 48696156349). I checked the run ids myself. My probes ran on hosted `probe.yml` with `sweep topo editor-core` and the slow set. The filter covered all of `topo`, the three edited `sweep` files, and editor-core's `clearance|probes|trim_3` modules.

| probe | run | what it is |
|---|---|---|
| base (head unchanged) | 48708763168 | 6 failures, the baseline |
| inst | 48708778842 | panics when the floor refuses only because the cut is uneven, or when a chain of splits passes 2·floor |
| zerospan | 48708795661 | asserts when a window axis with zero span reaches `below_floor` |
| loose | 48708808369 | admits one extra halving |
| peraxis | 48708824366 | the floor counted per axis |
| fallback | 48708839319 | `split_by` tries the other cell on `Floor` |
| oracle | 48706917587 | checks the apex is a shared vertex |

All branches were named `embedcone/cell-floor-rv-6a6f5d-*` and are deleted, along with my worktree and target dir. I read no other reviewer's branch, no `analysis/*`, no fork branch, and no PR comment.

`topo boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section` failed on 4 of my 6 runs (passed on base and inst), each time with a different random seed. That code is outside clearance and this review.

### Findings

**MINOR-1: a 12× wall-time growth the PR does not name (claim 9 falsified for one row). DEMONSTRATED, sure.**
- Rows: `topo revolved_notch_bodies::{at_f64,at_interval}::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose`.
- Main (48655491964): 34.4 s at f64 and 39.7 s at Interval. Head (base run 48708763168): 419.0 s and 468.2 s.
- This is a default-budget ask in the slow set. The PR's cost section names the cone face, the millionth sliver, `r1_other_half_angles` and the pierced ring, but not this row.
- `.config/nextest.toml:34-35` still records 25.3 s and 38.1 s.
- For comparison, the millionth sliver went from 6.7 s to 218 s on hosted runners. The hollows went from 30 s to 49 s.
- The non-slow set does not grow. I compared every test's time in the head's `test (kernel)` job against a contemporaneous near-main PR run (48700587176): nothing over 1.5 s grew more than 1.5×.

**MINOR-2: no test reaches `below_floor`'s zero-span branch (claim 7 falsified for this mutant). DEMONSTRATED, sure.**
- File and symbol: `crates/topo/src/clearance.rs`, `below_floor`, the `rhi > rlo` / `else 1.0` branch.
- The zerospan instrument asserted in that branch. Across all of topo (slow set included), the three sweep files and editor-core's clearance modules, it never fired: the run's failures are base's six plus the seed flake.
- So treating that axis as 0, as NaN or as 1 passes every pin. Main's `Cell::relative` counts the same axis as `0.0`.
- The other wrong floors are caught:
  - **loose** (one extra halving) goes red only on `sweep … a_budget_refusal_names_its_two_faces_and_ends_the_ask`, the depth-0 dial row.
  - **peraxis** goes red only on six `a_reflex_corner_on_a_cells_side` refusal pins (they turn into `Sliver` or `Pairs`).
  - The PR's new pins (cone top, millionth, hollows) pass under both. They guard "per-cell, not per-pair", not the floor's exact shape.

**MINOR-3: an uneven cut can refuse `Depth` on a cell nowhere near the floor (claim 5). BY-INSPECTION; mechanism sure, reach unsure.**
- Where: `halves` (`clearance.rs`), with `cut_at` → `injective::corner_cut`.
- `corner_cut` accepts a reflex corner as little as `few_ulps` (8ε) from the cell's side. `halves` then refuses `Floor` because the sliver half falls below 2⁻⁴⁰ of the window. That happens whatever the cell's own depth.
- In the touching branch this surfaces as `Uncertified{arm}`. Elsewhere it surfaces as `Budget(Depth)`, whose Display says "with a cell at 2^-40 of its window's area", which would be false here.
- Main accepted that cut (depth+1). No midpoint fallback exists for this case, though `cut_at` falls back to the midpoint when the corner is not strictly inside.
- The inst instrument (48708778842) never fired in the measured sets, so it is latent there. The same mechanism lets a chain of splits exceed the "at most `2d` long" stated in the `Budgets::max_cell_depth` doc. Its RV-CHAIN check also never fired.

**NOTE-4: the order Depth, Pairs, Resolution holds only when the cut lands inside the cell. BY-INSPECTION, sure about the code, unsure about reach.**
- Where: `halves` and `Walk::split`.
- `halves` checks `Grid` before `Floor`. A cell that is at the floor and whose cut is also off the grid therefore reports `Pairs` or `Resolution`, where main reported `Depth`.
- `Walk::split` now also builds `cut` (including `Cell::on` enclosures) before the pair-budget check.

**NOTE-5: "falls back to the other cell" really means "the larger cell". BY-INSPECTION, sure.**
- In `split_by`, on `Grid` the fallback is `halve(larger_b, None)`, which can be the same cell as the leaned one.

### Claims

1. **No verdict becomes less true: survived.**
   - Cone top against the box edge: the oracle found exactly one vertex at the apex in every op at 45° and 80°. Every face whose carrier passes through the apex is incident to it, so the cone tip touches the box only at shared topology. With convex cone-and-box geometry elsewhere, `Embedded` is true.
   - The millionth's 10⁻⁵ legs are a convex sliver (cone ∩ half-space).
   - The turned bracket and the posed legs follow by pose invariance from rows `Embedded` as built on main.
   - `r1_partial_windows`: every side comes from cutting an embedded solid, and its volume is checked against a closed form.
   - The crossings are true by construction: a ball centred on a rim vertex, a void touching the top, a rim 0.03 band over the plate.
2. **The floor bounds the walk: survived.**
   - On a dyadic window a 41st halving gives 2⁻⁴¹ < 2⁻⁴⁰·√½, so it is refused. On a non-dyadic window the √2 margin dwarfs rounding.
   - Max depth 0 refuses every split, and the loose mutant shows the dial-0 row catches an extra halving. Depth 6 now means 6 per cell; the PR says so and rewords the doc.
   - Caveats are MINOR-3 and NOTE-4.
3. **The depth-count probe restores every exhibit: survived.** Up to pair depth `d` the head's walk is main's split for split, because midpoint halvings cannot reach a cell floor before then. `probe_here` probes the same depth-`d` pairs main did, so every crossing main exhibited is reached. The inst run found no shallow uneven floors. No re-pin turns a `Crosses` or `Violated` into a refusal.
4. **Refusing the fallback on `Floor` costs no verdict: survived.** Under the fallback mutant only the four reflex-corner refusal pins move, and they move back to main's two-tori refusal. No ask gained `Embedded` or `Crosses` in the measured sets. The mesh rows were not run.
5. **The refusal named is honest: partly falsified, by inspection only (MINOR-3, NOTE-4).** No measured row misnames.
6. **Re-pins keep their guards: survived.** "A refusal ends the ask" is still guarded mid-walk in `self_intersection_proves_injectivity.rs`: the admission case (`splits>0 && refused==1 && abandoned>0`, about line 8714) and the sliver row (about line 8846). editor-core's `self_intersection_ends_at_its_first_refusal` guards it at depth 0. Pins were weakened in places; see Style.
7. **The mutants are meaningful: survived for the loose and per-axis floors, falsified for the zero-span axis (MINOR-2).** I did not run the "floor read on the parent" mutant: it admits the same one extra halving as the loose one, so by inspection the depth-0 row would catch it the same way.
8. **Reflex-corner rows: survived, traced one level.** The plane–torus `Departure` is a genuine per-cell floor: the inst instrument shows no uneven-cut floor there, and the fallback mutant shows the leaned or larger cell hits 2⁻⁴⁰ while its partner still has halvings. Halving the partner instead only moves the refusal back to the tori. It is a refusal-for-refusal swap.
9. **Cost: falsified for one slow row (MINOR-1).** Nothing in the non-slow set grows.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only partly: I read the touched regions of `clearance.rs` (the walk, `probe_here`, the split, `Cell`, the floor code), not the whole 10k-line file.

- **Q1** `clearance.rs` `below_floor`'s `share` closure against `Cell::relative`: it computes the same cell-to-window ratio again, but counts a zero-span axis as 1.0 where `Cell::relative` counts it as 0.0. It is undisclosed, and nothing reconciles the two. **sure**
- **Q1** `probe_here`'s `at_floor` tests `below_floor(cell, max-1)`, while `halves` tests `below_floor(child, max)`. They are two spellings of "at the floor" that agree only for midpoint cuts. **likely**
- **Q1/Q7** The pair's split count (`pair.depth == max_cell_depth`, `CUSP_DEPTH`) is now compared against a dial whose doc defines it as a per-cell area. One dial is read in two currencies. **likely**
- **Q2** The `Budgets::max_cell_depth` doc says a chain of splits is at most `2d` long. Nothing enforces it, and corner cuts can break it (MINOR-3). **likely**
- **Q2** The `Depth` Display says "a cell at 2^-d of its window's area", which `halves` does not guarantee. **likely**
- **Q3** `revolved_notch_bodies/rows.rs` `Reads::Pairs(f)` matches one named face, where the `Depth([a,b])` it replaced named both. A weaker pin. **likely**
- **Q4** The `Question` doc at `clearance.rs:~1739` still says `verify` is asked "at the root and at the depth floor". It omits the new probe at pair depth `max_cell_depth`. **sure**
- **Q4** `.config/nextest.toml:772-777` still says the hollow is "walked to the depth budget", with an 11.7 s timing under the renamed `…pair_budget…` row. Lines 34-35 are stale too (MINOR-1). **sure**
- **Q5** The test is still named `a_body_that_does_not_pass_is_told_one_finding_or_another_…`, but it now asserts that every placement is `crosses` only. **sure**
- **Q6** `LEAN`'s doc (`clearance.rs:~5726`) still says "1.5 reaches the depth floor there", which the PR measured false. The PR leaves it to EMBEDWALK, and I found no work item scheduling it in `work/embedwalk` or `work/embedcone`. **sure**
- **Q7** `split_by`'s `Floor` result does not consider the partner. Combined with `LEAN`, a pair can refuse with one cell at 2⁻⁴⁰ and the other near its root size. No verdict was lost in the measured sets, but it is not how I would bound a pair. **unsure**
- **Q6/Q7** The "It only ever ADDS answers" comment in `probe_here` ignores that a `BoxDependent` decline stops the upper side splitting. That changes nothing against main, because those sites were refusals there. **unsure**
