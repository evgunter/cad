# Review r2 of PR #9355 at frozen head `67e1d0259b`

## Verdict: APPROVE-WITH-FIXES

I could not break soundness. Every adversarial case I ran against the unmutated head refused or was correct. The fixes are about pins: nine soundness-bearing or site-bearing checks survive deletion together with all rows green, and the module docs do not name the new reading.

## Claims

1. **Soundness: holds.** DEMONSTRATED, run 49491284603 (probe rows on the frozen head; all four ended at their deliberate final report panic, so every soundness assert before it passed).
   - **Overlapping faces:** 7 sweeps of 76,800 cell pairs each (lune `[0.3,1.9]` against lune `[1.0,2.5]` and its rest, each face against an identical copy, the true pair), b's cell shifted by −τ, 0, +τ, polar rows included. No pair read `true` had a sample point placed In both faces.
   - **Shared edge not a meridian:** the tilted lune (tilt 0.4) swept the same way, no violation; the whole-window pair refuses.
   - **Turn copies:** the meridian pair at `u = 0.3` and `1.9` with b's cell −1, 0, 1, 2 turns on is read. A twin overlap a turn on refuses. An unshared meridian or a joint ±1 or ±2 turns from the cells refuses.
   - **Poles:** the north pole pair is read; two vertices at the north pole refuse; a pole held by one face only refuses, north and south.
   - **Other:** an unshared meridian `4e-15` from the shared one refuses; a joint on a degenerate common latitude refuses.
   - **Part of a meridian, fold past the pole:** BY INSPECTION (joints and `spans`; `on_canonical_sheet` over the cells' latitudes).
2. **One sphere as values: holds.** A carrier with `u_ref` rotated 0.1, one with the axis flipped, and one with `u_ref = (1, 1e-300, 0)` all refuse; a restated identical frame reads (control). DEMONSTRATED, same run. `Frame::v_ref` is derived as `axis × u_ref` (`crates/geom/src/frame.rs:131`), so origin, axis, `u_ref` and radius fix the chart. BY INSPECTION.
3. **Slack and the column check: hold.** BY INSPECTION.
   - A cluster is at most `chart_slack` wide (about `1.1e-14` rad) and holds only spanning shared meridians.
   - A station is used only when the door answers `Out`; a chart-against-space discrepancy inside the band reads `OnEdge` and refuses.
   - Cells meeting along a side at `u = 1.0` with the meridian 1 ulp to `3e-14` away refuse when nothing is placed off. DEMONSTRATED, same run.
4. **The gate cannot mask a crossing: holds.** BY INSPECTION.
   - Only `Outcome::Split` is replaced; `Certified`, `Refuse` and `Cusp` pass through (`clearance.rs:2650-2668`).
   - The reader is called only under `self.injective`, which implies one body and no motion (`clearance.rs:1881`), so edge keys cannot collide across bodies.
   - On the distance path the conceded branches are unreachable: a shared meridian or pole in both cells makes `Near` non-empty, which routes the pair to the touching path.
5. **Pins: partly vacuous.** See findings 1 and 2.
   - The walk row does exercise the reader: with the touching-site call disabled it goes red with `splits: 1, certified: 0`. DEMONSTRATED, run 49491435151.
   - The eight claimed mutants: BY INSPECTION each flips its named assertion. I did not rerun them.
6. **Census: holds.** Green on the frozen head, run 49496175400 (needs `slow=true`; run 49491307615 selected no test). By hand: +2 in `one_sphere_value`'s `bits`, +10 in injective (`boxed` 4, south/north 4, `copy` 2), each beside its `is_certified()`.
7. **Docs and body: one overstatement, some stale prose.** No DESIGN.md or README change. See finding 3 and the style section.

## Findings

1. **MINOR. Nine checks survive deletion together.** DEMONSTRATED, run 49491410719: all 11 `one_sphere_rows` and `pole_part_rows` green with all of these applied at once.
   - (a) The north pole clause of step 2 (`injective.rs`, `|| (north <= ra.1.1 && north <= rb.1.1 && !pole_shared(true))`). Only the south is pinned.
   - (b) `one_sphere_value`'s origin, axis and `u_ref` comparisons (`clearance.rs:3320-3323`). Only the radius is pinned, so claim 2 rests on unpinned code.
   - (c) The second `one_sphere_value(ox, oy)` call (`clearance.rs:3286`).
   - (d) The `capped` gate (`clearance.rs:3279`).
   - (e) The cell turn ladder beyond `k = 0`.
   - (f) The mark copies beyond `j = 0`.
   - (g) `!inside`, the station strictly inside an open column.
   - (h) The `sv` range check.
   - (i) The distance-path call site (`clearance.rs:2797`); see finding 2.
   - Items a, b, d, e, f are soundness-bearing: deleting any of them certifies a real overlap. The head is correct on a, b, e, f (run 49491284603); the rows that showed it were on my probe branch, now deleted.
2. **MINOR. The distance-path site has no row.** `clearance.rs:2797`. Removing the call leaves every row green (run 49491410719). The only evidence it does anything is the witness table, a measurement on a probe branch. Claim 4's "placement is right" is by inspection only.
3. **MINOR. The mutant and slow-set evidence predates the final head.** The body says each mutant "turned its named row red" while the positive row was red in all eight from the harness defect. The mutant runs were on a head near `711d4dbc5e`; I did not rerun them. The body discloses the slow sets; it should say the same of the mutants.
4. **NOTE. A meridian mark's latitude is its joints' hull, not its row's boxes'.** `sphere_frontier`, closed-form arm (`v: hull_v`). The 64 boxes' `v` are computed and dropped. Step 4's filter skips a mark whose `v` misses the cells' common latitudes, so a row that overshoots its joints would go unseen. I can only build that with an edge under `1e-14` long and a degenerate common latitude. BY INSPECTION.
5. **NOTE. The walk row runs in a state production cannot reach.** `clearance.rs:12541`. The lune sheet does not pass tier 3, so the row hands each window `Facts::default()`. It pins the call site, not the departure's behaviour on real facts.
6. **NOTE. Near a pole the reading still declines.** This is the row's stated "Owed" and is disclosed. A plane-described meridian's boxes near the pole would also read as `Row` and refuse; that is sound.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not exercised: `injective.rs` is about 56,800 lines; I read the new sections and what they call, not the file end to end.

- **Q1, sure.** `sphere_frontier` (`injective.rs:3990-4067`) is a near copy of `pole_boxes` (`3931-3962`): the same `boxed`, `free`, span check and `pieces_of` loop. They already differ: `pole_boxes` refuses an Iso-U meridian, `sphere_frontier` reads it off its joints. Its doc says "`None` … as `pole_boxes` refuses it", which is not true for that row.
- **Q1, sure.** The preamble of `one_sphere_meets_on_shared` (poles, latitude hull, `on_canonical_sheet`, twins, `south`/`north`) is `sphere_pole_slivers`' (`3841-3880`) again, about 20 lines. `copy` restates what `apart` does there.
- **Q1, sure.** The `off` closure is written twice in `Bound::pair` (`clearance.rs:2655-2662` and `2783-2789`).
- **Q1, sure.** The `walked` helper in `one_sphere_rows` (`clearance.rs:12519-12588`) copies the `Sweep`/`Bound`/`Walk` literal from `the_two_lunes_pair_at_the_budget_is_discharged_unsplit` (`12096-12152`). That literal now exists four times in the file's tests.
- **Q4/Q5, sure.** `clearance.rs` module docs ("A verdict is loose in two places…", lines 58-62, 100-116) and the comment at `2766-2779` list the readings of the distance path and do not name `one_sphere`. I think the doc rotted, not the code.
- **Q4/Q5, likely.** `injective.rs` module docs, "The ε concessions", count "seven places" and say which readings rest on the joint bound, naming `sphere_pole_slivers` (`160-163`). The new reading adds the cluster width and the shared-pole sliver and cites "the module's ε concessions" without being listed there.
- **Q2, likely.** The proof in the doc comment (about 75 lines) is longer than the function. Step 5 leans on "by P", which nothing enforces; that is inherited from `sphere_pole_slivers`.
- **Q3, sure.** As findings 1 and 2. The class is "a check that mirrors a pinned twin is unpinned". I would also look at `sphere_pole_slivers`' north half and its turn ladder.
- **Q6, likely.** The row's "Owed" (place a column by the chart) is recorded in the open row itself and has no unit or issue of its own. The witness speed-ups (59 → 38 s, 130 → 13 s; splits halved) rest on a probe-branch measurement with no guard.
- **Q7, unsure.** I would have had the gate compare `Frame`s through one equality on the type, not three accessor comparisons in `clearance.rs`. I would also not have threaded `ox` into the reader, which only asks whether it is a sphere.
- **Q7, unsure.** `one_sphere_value(ox, oy)` is dead under `injective` (one body means no `placed`). Either it is redundant or `one_sphere` is meant for a caller that does not exist yet.

## Runs

| Run | What | Result |
|---|---|---|
| 49491284603 | adversarial rows on the frozen head | 4 expected-red reports, every soundness assert passed |
| 49491410719 | nine mutants at once | all 11 rows green |
| 49491435151 | touching-site call disabled | walk row red |
| 49496175400 | census on the frozen head, `slow=true` | green |
| 49491307615 | census without `slow` | no test selected; void |

No foreign comments on the PR (0 comments); head unchanged at `67e1d0259b`. All four probe branches are deleted and the workspace is removed.

Usage: about 100 minutes wall, roughly 40 of them waiting on the hosted queue. Tokens not known.
