REVIEW R2 — PR 8408 `embed/near-run` @ 1c3d2264e3 vs main 3f4a1d915d. Probe branch `embed/near-run-review-d26f49` @ 77dafbc3f4 (env-switched mutants `NRR_MUT=<name>` + one floor probe row; no PR).

## Verdict: NOT-MERGEABLE-AS-IS
I found no soundness defect. Nothing I built or mutated clears a part that should refuse, and the asks' low ends hold as distances from below in every reading I checked or probed. It cannot merge as frozen for three reasons:
(a) the hosted run on the frozen head is red, and the PR body says "the gates are green on this head";
(b) a third ratified distance, "the rest of an edge", is unbuilt, and the only row naming it says DESIGN asks nothing of it;
(c) several rows this diff adds or edits describe the retired lever as current code.
All three fixes are mechanical or filing work. None needs a redesign.
## The hosted run (read by me)
- Run 49191041831, head 1c3d2264e3: **`gate ok` = failure.**
  - **lint, step "gates (scripts/gates)": red on the unit's own type.**
    - `scripts/payload-rung-sweep.py --check`: "NEW payload rung, on no curated list: StrangerPart at crates/topo/src/clearance.rs:1416 under EngineRefusal". It reproduces locally.
    - The steps after it (rustfmt, clippy, rustdoc) were skipped, so fmt/clippy/doc are unverified on the hosted run.
  - **test (kernel), step "test (default eps…)": every test passed (7714/7714, 12756/12756), but the fast-set time check failed.** These are the unit's:
    - `topo::all …the_fin_crown_is_embedded_at_the_gates_budgets`: 1.334 s alone, over the any-test 1 s bar.
    - `topo near_run_bodies::cap_rows::a_caps_point_past_the_band_from_the_disc_on_its_rim_is_found`: 2.173 s alone, over the added-row 0.25 s bar.
    - Nine more rows sit over 0.25 s because the diff edits their file. Eight are in `self_intersection_proves_injectivity.rs`, which the diff touches for one pattern (`a_closed_spine…` 0.849 s, `a_copy_pushed…` 0.398 s, `two_filleted_discs…` 0.315 s, and five more at 0.21–0.23 s). The ninth is `revolved_notch…the_turned_notch…crosses` at Interval, 0.282 s.
  - **slow set: failure from a runner shutdown (exit 143).** It is infra, not a row, but the slow set did not run.
  - test (app), corrupt input and the mesh meter are green.
- The earlier run 49155922231 shows `gate ok` = success with every job skipped. That green is not a pass.
- The PR body names no main row with a `work/` row for any of these reds. All of them are the unit's.
## MAJOR
M1. **Gates red on the frozen head.** DEMONSTRATED (hosted plus local repro). Class: code/test gap, and the body's claim is false.
- The payload-rung gate needs a `StrangerPart` disposition.
- The fin crown and the cap row need moving to the slow set or making cheaper.
  - The fin crown at opt 1 (my build) costs 0.07 s on both head and main.
  - The hosted 1.33 s is the opt-0 integration binary. I did not reproduce opt 0, so I cannot say what main costs there.
- The PR body's "the gates are green on this head" and "fin crown 1.4 s; main 0.15 s" do not describe what the gate measures.
M2. **A ratified ask is unbuilt, and no row schedules it.** BY-INSPECTION. Class: contract.
- On this head, `docs/DESIGN.md` `[topology.tiers]` (merged by PR 8521 on 12-06, restated by PR 8608) asks **three** distances.
- The third is: "The rest of an edge that meets what they share … followed from each of its ends … to where it first leaves the band of the other face … An edge that never leaves the band refuses."
- The head builds two of them (`part_distance::ask`). The PR body says "the two asks" and never names the third.
- The unit's row still cites only the PR 8452 ruling.
- The shallow-pinch row (P2, 11-30) is stale:
  - It says "`[topology.tiers]` asks nothing of it either", which is false on the head.
  - It names `geom_brep::Strangers` and `topo::wedge_reach::Keyed`, which are gone.
- EMBEDCORNER's 12-12 22:50Z log entry expects 8408 to carry this ask and parks a P1 on it.
- Either the unit builds it, or a row with the ratified clause as its subject and a band that inherits its waiters is filed.
M3. **Rows filed or edited by this diff assert code that is not on the head.** DEMONSTRATED by grep: `Strangers`, `near_from_edge`, `SPLINE_HALVINGS`, `geom_brep::Run` and the cited demos guard all have zero hits. Class: doc/claim.
- `a-curved-edge-that-is-no-circle-…` (**P1**, open) describes `Strangers::near_from_edge`, 64-piece spline counts and a tour guard. None of that exists. The near run now cuts adaptively and reads an ellipse through its gauge.
- `a-failed-lever-reading-…` (P2), `a-pair-only-the-carrier-arm-…` (P3), `no-body-row-holds-the-rate-…` (P2) and `the-angle-between-two-faces-at-a-vertex-shared-alone-…` (P2) are all lever rows. DESIGN no longer levers.
- `honeone/the-wedge-reach…` gains a 2026-11-30 bullet that reads "the question's lever is now the near run … `geom_brep::Run` … `Strangers::near_from_edge`".
- The unit row's last section (the one in force) says wholeness reads "a three-halving grid". The code runs a best-first search to the band.
- `the-placement-readings-reach-term-…` and `an-undecided-cells-station-…` say their mutants survive "every row". On the head:
  - `reach_inf` goes red on `part_distance::rows::each_run_of_a_part_is_placed_on_its_own`.
  - My variant of the undecided-station mutant goes red on `a_face_wholly_within_the_band…` (definition below).
## MINOR
m1. **The wholeness refusal and placement's cap are typed as a budget that was not spent.** Class: API/contract, and refusal text is not cause.
- `a_point_clear_of` returns false when no cell above the band is left. `ask` then refuses `Budget { RunCuts { 4096 } }`.
- The Display text says "the run to the nearest part … was cut 4096 times, its budget, and the margin it enters is still undecided".
  - For wholeness there is no part, no run and no margin. Often the budget was not reached.
  - `CellBudget::RunCuts`'s doc ("the margin it enters") is lever vocabulary too.
- `PLACEMENT_PIECES` reached falls back to the cell reading. Its refusal then names `RunCuts`.
- The cap and split-top rows pin this misnamed refusal as their expected value.
m2. **A distance found under ε is refused as "wholly inside … the ambiguity band".** Class: doc/claim.
- `distance_to_face` returns `InBand` for any high end not past the band, a found 0 included. `Sliver{near}`'s Display then claims it is inside the band.
- Ruling B (hold, then walk) keeps the verdict right wherever the walk proves the crossing. The text is still wrong.

m3. **Only a named sliver is held for the walk; `Budget{RunCuts}` from the asks is not.** BY-INSPECTION. Class: code.
- At `clearance.rs` ~2389 the pair is refused and `continue`s, so the walk never runs on that pair.
- A self-crossing pair whose part reading is `Undecided` would read `Budget` and not `Crosses`.
- No row reaches this.

m4. **The fast gate pins no body-level named refusal of this unit.** Class: test gap.
- All ten `near_run_bodies` row pairs moved to the slow set, and the revolved in-band row is slow.
- `Sliver{near: Some}` is pinned fast only through the `each_run…` fixture (`by_placement` alone).
- Wholeness is pinned fast through `cap_rows` (now over its bar) and the split top.
- My `budget_none` mutant turns only the wholeness/cap rows red. No body row pins an ask's `Undecided` refusal.

m5. **The control-pose rule is broken.** Class: test gap.
- `the_controls_are_embedded_whole` builds 3 of the 5 poses.
- At ε < 1e-9 it `continue`s past two of them and `return`s before the revolved notch. That is two poses and both revolved controls skipped, not asserted.
- The program's rule is "a control pose is asserted, never skipped".

m6. **The endpoint census cannot see this unit's endpoint reads.** BY-INSPECTION. Class: test gap.
- The census counts `.lo()`/`.hi()` sites. `part_distance.rs` and `cover/carrier.rs` read ends through local `lo`/`hi`/`lo_signed`/`magnitude` over `structure_bracket()`. `extent.rs` reads them through `key_lo`/`key_hi`.
- `structure_bracket` asks `is_poison` only, which the census header says is not the certification question.
- Raw ladders: `part_distance.rs:61-63` (`magnitude`), `:135-137` (`off_flat`), `carrier.rs:31-33`, and NearRun's prune and `least` (`extent.rs` NearRun, `key_lo(p.low) < key_hi(high)`).
- Only `off_carrier_along` (`:491`) asks `is_certified`.
- Every value these read is free of uncertified quotients as far as I traced, so I know of no wrong value. The census pin (64/21) passes on the head: I ran it and the counts match. It is blind here by construction.

m7. **`RUN_CUTS`'s doc says "counted per part and face … never a silent stop". Three stops in one reading are silent fall-throughs:**
- the boundary bracket at `RUN_CUTS/4`;
- the trim bracket at `RUN_CUTS/4`;
- placement at `PLACEMENT_PIECES`.

Each falls back to a sound reading. The worst-case wholeness cost is WITNESS_CELLS × (1.5·RUN_CUTS + 65536 placement reads); it is bounded but unstated.

## NOTE
- `Shared::cell(x)?` in `ask` returns `None` (no asks, no refusal) when no shared cell is named. It is unreachable while `!sh.is_empty()`, but it is a silent skip.
- `parts_beside` drops a null edge whose first end has no point (`continue`). `all_parts`/`trim_parts` `filter_map` away edges with no arc, which bypasses `RunPart::Unread`'s conservative zero.
  - Production `boundary_of` always sets `arc: Some` (`clearance.rs` ~5185), so both arms are dead outside fixtures.
  - `RunPart::Unread` is public with no production constructor.

## Claims
1. **Held.**
   - Seams, null edges, a lone vertex, vertex-only sharing and an all-meeting face all match the definition (`near_run.rs:82-109`).
   - Mutant `own_ends` (met = the first shared edge's own ends) goes red on 7 rows.
   - The shallow-pinch row's band is wrong; see M2. It is now a ratified clause, P2 is too low, and the row's text is stale.
   - A second shape the definition lets through: an unshared edge with **both** ends on shared vertices that bows into the band, such as a face pair sharing two vertices through different edges. It is the same rest-of-edge clause and has no row.
2. **Held.**
   - My probe `review_probe_floors_at_singular_sets_and_spindles` samples the surface densely: points and boxes on the cylinder axis, the sphere centre, the torus spine and axis, an apple and a lemon spindle, and boxes straddling each. Every floor stays at or under the sampled distance.
   - The probe goes red under `floor_x2`, as does the lane's row.
   - `one_nappe`, `no_deriv` and `grad_at_mid` are red on the lane's floor row.
   - A cone face reads `cone_lines`/`arc_off_cone_or_torus` floors and the cell reading only: no placement (no reach) and no plane part.
   - Periodic windows and `placed`: on the injective path windows are unposed, `by_placement` and `part_gap` refuse posed windows, and `charted = carrier_lifted(stored)` shares the stored parametrisation. Sound by inspection.
3. **Held.**
   - High ends come only from boundary points or Inside cells.
   - A wrong high end cannot clear. `Clear` needs min(live lows, high) past the band, and a pair pruned at low ≥ high was itself past the band. An error there can only refuse.
4. **Partly held.**
   - The band decisions are as stated, and every loop ends.
   - An under-ε find is named a sliver (m2).
   - The budget is not "per part and face" as its doc says (m7).
5. **Held by argument.**
   - The disc and union argument is right for L < reach: consecutive discs overlap at the foot. Reach is ∞ for a plane, the radius for a sphere or cylinder, and min(r, R−r) for a ring torus; a spindle or cone falls back.
   - "Wholly within L" is tested by mid distance plus the box's spread, not the middle alone.
   - A run ends on a split or a clear.
   - The station must lie within L. On the trim it reads OnEdge → `None`; on the singular set → `None`.
   - Seams: I agree with the ruling (DESIGN: a seam bounds nothing).
   - `one_station` is red only on the fixture row, which places by a fake point door. Head reads `InBand`; the mutant reads `Clear`, which is unsound. I built no real two-run body.
   - `reach_inf` is now red on that same fixture.
   - `l_band_dropped` survives. It is dead for soundness on every path: with reach/4 under the band, pieces between L and the band are split until uncuttable, giving `None` and the fallback. Only cost differs.
6. **Held for the direction; m1 for the label.**
   - One cleared part is a witness under the clause, and every part must clear anyway.
   - `wholeness_inverted` is red on 4 rows and `wholeness_skipped` on 3 (the cap rows and the split top). The PR says these were not re-run; they are now dead.
   - A narrow lune clear of its neighbour (`a_lune_on_a_cap_reads_at_its_width` rows): 0.47–1.19 s on the head against 0.43–1.13 s on main, alone. Verdicts are the same.
7. **Held by inspection** (the bracket is from below and never widens; the gauge's piece form is sound).
   - Doors: `coords`, `sigma`, `distance_below` and `gauge_at` each have one reader, NearRun.
   - Their docs cite a branch name ("`embed/near-run`'s piece form reads it"). That is history.
   - "an undecided station" survivor: my variant (undecided → Inside, which also skips the plane part) is red. The lane's narrower definition I did not build.
   - Gauge/arc rows: I did not read all three filed rows in depth.
8. **Held on my spot-checks.**
   - Six curved bodies pass on the head and their timings match main: rod seam 46/44 s against 45/45 s; lens, thin tube, thin bar, `review_curved`, `split_tangent_edge_curved` ×20, and the lune rows.
   - Five base reds fail on both trees at identical panic lines: the square wall arm, `every_withdrawn_tolerance…`, `the_public_surface_door…`, and two `shell_general_door` rows.
   - The newly refused bodies are hand-built, each named at 0.5 bands by construction.
   - Fast-gate loss: m4.
9. **Held, with caveats.**
   - Of the lane's 14 red mutants, my re-runs reproduce: boundary high dropped (6), band ×2 (8), band ×½ (7), held sliver dropped (10), in-band at once (7: the six crossing rows plus one more flap), old count (seam cap), plus `one_nappe`, `no_deriv` and `grad_at_mid`.
   - Two do not reproduce as stated:
     - **every run answers off**: on the head it is red only on the fixture row, NOT on `a_face_in_the_band_beyond_its_first_end…`, so no body row pins placement's Out.
     - **trim dropped**: my definition (Outside kept plus placement In) reds only the controls, not 14.
   - `part_unread` survived on my set. I did not run the fin crown under it.
   - My own mutants, red:
     - `own_ends` (7)
     - `outside_kept` (controls ×2)
     - `undecided_dropped` (4, the unsound direction)
     - `band_at_eps` (9)
     - `one_side` (4)
     - `budget_none` (3: wholeness/cap only)
     - `floor_x2` (2: unit rows only, no body row)
   - Q3: `refuses_at_the_edge` accepts any `Budget{..}` or Departure. A Pairs budget from the walk would hide an ask that did not fire. `held_dropped` still turns them red, because the walk then certifies.
10. **Held.**
    - `Strangers`, `PairRun` and the gate on `first_order` are gone from code. They remain in rows (M3).
    - Public with no reader outside `extent.rs` tests: `NearRunState`, `SpanBrackets`, `NEAR_RUN_START_HALVINGS` (re-exported, read nowhere else), and `RunPart::Unread`.
11. **Falsified in places.**
    - `NearRun`'s doc ("how far a face runs out from a shared cell to its nearest stranger"), `RunFrom`'s ("the shared cell … whether an edge's near run should be read from its span or its whole carrier is not settled") and `RunPart`'s ("that does not meet what the face shares") describe the lever. On the head, `from` is a part and the targets are the other face's whole boundary, shared cells included.
    - `CellBudget::RunCuts` doc and Display: m1.
    - The gauge docs cite a branch.
12. **Falsified:** M2, M3.
13. **Held with a nuance.**
    - The 7 samples only order the search. A count reaches a verdict only through WITNESS_CELLS exhaustion, a typed (mislabelled, m1) refusal.
    - Old count, run myself: red at 1e-9 and 1e-12, **survives at 1e-6**. The seam-cap row cannot tell the two counts apart at 1e-6.
    - The cap whose clear points lie in cells narrower than the old floor but wider than the band is the seam-cap row itself: the head clears and the old count refuses `Budget{RunCuts}`.
14. **Partly checked.** I could not find the 15-key list.
    - Every named row certifies on the head as on main: rod seam, lens, thin tube turned, thin bar turned, `review_curved`, and the `split_tangent_edge_curved` module.
    - I did not attribute which reading cleared each.
15. **Census passes**: 64/21 match. The unit's reads are invisible to it (m6).
16. `past_the_band` decides at `SELF_INTERSECTION_GAP`. Its constant's doc ("the separation enclosure itself, which a cell pair that does not touch in M must classify strictly positive") does not mention the part/whole asks it now also decides. That is the funnel-constant class: likely, minor.

## Style
Exercised: Q1, Q2 (light), Q3, Q4, Q5, Q6, Q8 (extent.rs structure and the NearRun/Chord block, not all 6490 lines).
- `part_distance.rs:59-68,191-210` / `geom/src/cover/carrier.rs:21-38`: `magnitude`, `lo_signed` and `hi` are defined twice, verbatim, across two crates; `lo`/`hi` are also spelled as `key_lo`/`key_hi` in extent.rs. sure.
- `part_distance.rs:75-157,464-551`: one concept, a piece's distance to the whole carrier from below, is spelled five ways: `carrier_floor`, `off_level`, `off_flat`, `off_carrier_along`, `arc_off_cone_or_torus`. `piece_of` maxes them together. They sit beside main's `carrier_distance`, `Locus::distance_below` and the census vertex/edge-against-face passes. likely.
- `extent.rs` (module doc: "the consumed extent … lever arm"): NearRun, Chord and piece_below (~800 lines of a curve-to-curve distance engine plus ~800 lines of tests) live in a module about lever extents, and the module doc does not mention them. likely.
- `extent.rs` `halved` vs `cut_halved`: two halvers, one through `cut_middle`. likely.
- `extent.rs` `with_near_run_start` thread-local test door: a knob kept to pin "a structure constant". Q7: unsure.
- `near_run_bodies/rows.rs:904` `probe_the_fixtures` `#[ignore = "a measurement that asserts nothing"]`: a probe left in the suite. sure.
- `part_distance.rs:1221` `let _ = lo_signed;` in a test: dead line. sure.
- `rows.rs:987` `read_pair_whole` is a pure alias of `read_pair`. sure.
- `by_placement` doc (`:293-330`): 40 lines defend 120 lines of code. The argument is right but lives only in prose; no row varies L or reach except the fixture. Q2: likely.
- `the_controls_are_embedded_whole` doc: "Not asserted, and the same on this unit's base", a skip justified in prose (m5). sure.
- Fix-mints-defect: `PLACEMENT_PIECES` and `RUN_CUTS/4` are new fixed counts that change which reading answers, and they surface under another constant's name (m1, m7). That is the class this unit exists to remove. likely.
- `shell.rs:882` "a separation sits wholly inside the ambiguity band" is a second Sliver text, not updated for `near`. unsure.

## Spec deviations
- Author-reported: main's gate is kept; (A) box bound unchanged; six survivors.
- Unreported:
  - the third ratified distance (M2);
  - wholeness refuses as `Budget` where DESIGN says a face refuses as within the band "only where every point of it is decided so" (m1);
  - control poses skipped (m5);
  - the gates are not green (M1).

## Rubric
- Idiom/structure: 3. Sound and careful, but duplicated helpers, five floor spellings, and NearRun homed in the lever-extent module.
- Test quality: 3. Strong fixture and mutant coverage (23 of 25 red), but no fast body pin of a named refusal, skipped control poses, and placement's Out pinned only by a fake door.
- Doc/comment honesty: 2. Lever-era docs on NearRun/RunFrom/RunPart/RunCuts, six stale rows (one P1), and a false "gates green".

## Executed vs read
- Executed:
  - head build (gate env, no opt-0 wrapper);
  - the unit's 36 rows on the head, all passing;
  - 25 env-switched mutants on a 25–34 row set (each mutant's definition is code at its `mutant("<name>")` site on my probe branch);
  - the floor probe;
  - census;
  - `payload-rung-sweep --check`;
  - old count at 1e-6/1e-9/1e-12;
  - a main worktree build;
  - single-thread timings of 6 rows on both trees;
  - 5 base reds on both trees;
  - the hosted run's jobs and step logs.
- Read only:
  - M2's consequences (no curved pinch body built);
  - m3;
  - the gauge/arc rows;
  - most of extent.rs outside NearRun.
- Head timings came from my probe build. Its `std::env::var` checks add µs-scale overhead.
- Wall clock: about 2 h 20 min (01:22–03:42Z). The harness showed me no token figure.
