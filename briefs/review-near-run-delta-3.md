# Delta read 3: near-run (PR 8408), fix pass 3

You both read the merge `2910fc0200` (main `cf50f8350f` into fix pass 2) and reported APPROVE-WITH-FIXES. Fix pass 3 ran off the adjudicated union of your delta-2 reports and addenda:
- `briefs/fix-near-run-3.md` at `d0e5fcf56a`, items 1–9;
- items 10–13, sent by message (below).

This is a **short read**: did each item land as asked, and did the pass break anything it touched? It is not a fresh review of the unit.

The rules of your first brief still hold (`briefs/review-near-run.md`):
- work alone, and message no session but the orchestrator;
- never name your model;
- no trailer on a commit;
- no PR.

`docs/prompts/reviewer-style-lane.md` still binds.

**The frozen head is `9e7425bc19de5d3957303ddc18a025fc4af75e9b`.** Check it out with `git fetch origin embed/near-run && git checkout --detach 9e7425bc19`.

Main has moved about 220 commits since `cf50f8350f`, and the head conflicts with it in `crates/topo/src/injective.rs`. Main's changes there come from EMBEDCHART's run junction, the `FaceSense` type and the census markers. The author merges main after you start, and you will be told the merge's sha. Read its resolutions as an addendum against both parents. They must change nothing this pass decided.

Read the pass:
- **the pass's commits:** `git log --first-parent 2910fc0200..9e7425bc19`. There are 13, from `c2f49a52b0` to `9e7425bc19`. Read each one against its parent.
- **the pass whole:** `git diff 2910fc0200 9e7425bc19`.

The PR body (`gh api repos/evgunter/cad/pulls/8408 --jq .body`) is the author's account: `file:line` for each item at this head, the mutant table, the gates and the re-runs. Read it once, as a hypothesis. The PR has no comments.

Continue your probe branch with a `-delta3` suffix, and say which.

## The items, and what to check

1. **The within-band row names the face.** It uses distinct `FaceKey`s, is asked both ways, and asserts `a`/`b`, `Face(first)`, `of: First` and `length ≤ band` (`part_distance.rs:1803`). Is M12 red on it at both M12 sites: the author's (`ask`'s wholeness arm, `:1311`) and R1's (`ask`'s part loop, `:1339`)?
2. **The hold, pinned both ways.**
   - The crossing row asserts `P` and `T` below 1e-10 with no print-only skip.
   - The new row `a_refusal_the_asks_hold_is_never_lifted_by_the_walk` (`revolved_notch_bodies/rows.rs:621`) is said to be red under M26, the hold dropped at the verdict (`clearance.rs:2680`). Run it.
   - The author says `budget_not_held` still refuses on the control's side, so that mutant pins only the crossing row. Is that true, and is it stated?
   - Are `cap_scan_causes`, the tongue cost probe and `part_stats` gone?
3. **`catch_unwind` wraps the build only** (`near_run_bodies/mod.rs:85`). Can a panic in the search now reach a row as anything but a panic? The near-pole chart's 20 panics are all at `test_support_fixtures.rs:466`: confirm they are the fixture's.
4. **What keeps a count from deciding, said in the doc** (`part_distance.rs:925`). It names the bound, and every on-face cell read before any off-face cell.
   - Does the doc match your own mutants? R2 `key_dropped` refuses at 1.1–1.2 bands on 11 charts, R1 `foot_low` on 10, R1 `foot_unchecked` on none of the charts but red on the cap and hole rows, and R1 M16 costs cells only (228 → 282).
   - **The cells bars** (`near_run_bodies/mod.rs`, `cells_at_1_1`) are per chart and per ε on pole, tilt and tilted1 at 1.1 bands. Each bar is the head's count plus half the gap to the unordered search, wherever that gap is 10 or more; only tilt at 1e-6 (a gap of 8) is unbarred. The 900 bar stays, against gridding. The row asserts the count is deterministic.
     - Run M16 and R1's M16 (M27): are both red on `cap_rows::a_cap_past_the_band_clears_and_one_within_it_refuses_on_three_charts`?
     - Is the determinism claim true? Run the row twice, or argue from the code.
     - Does `e == eps` match the run's ε exactly at all three, so that a bar is not silently skipped?
5. **"1.1", not "1.02".** The author says the "1.02" claim was only in the body. Check the code and docs. Check R2's fresh charts as reported: fresh3, 7, 11 and 16 refuse at 1e-9; fresh6 refuses at 1e-6 through 1.05; fresh15 refuses at 1e-12.
6. **The fold row renamed** `…_at_its_seam_the_pair_budget_or_a_part_in_the_band_and_never_holds`. Does it assert what the new name says?
7. **One test hook.** The counters are one `Tally`: test-only counts, and empty inline calls otherwise. `a_point_clear_of` should be left with no `cfg` and no added production cost. Check the release build, by reading or by `cargo asm`/size if cheap.
8. **Small items.**
   - `low_end` and `high_end` are `pub(crate)`.
   - The `off_level` reason is marked as cost.
   - The clause citation says the `Sliver` naming is this unit's shape.
   - The spline other face is filed P2: `work/embed/the-wholeness-search-against-a-spline-face-has-no-order-and-no-bound.md`.
9. **The PR body.** Is each item's account true at this head?
10. **The slit faces alone keep main's assertions** (`7a94c00b12`, `ddbe9584ba`). Main's slit-ring row (EMBEDWALK, PR 9445) is renamed in this unit `a_slit_ring_is_refused_by_the_caps_edge_across_its_slit`. Is its subject kept, asked of the two slit faces alone, and does the whole ring's row hold each pose to its own reading at K·ε? The author says that built at f64 the slit's bracket lies wholly in the band, and everywhere else it straddles K·ε. Is that a true reading, or a row fitted to its output?
11. **The share-nothing module doc** says what each row asks (`7a94c00b12`).
12. **Main's `BracketBudget`/`BandGap` keep a body pin** by reading the pairs that share nothing, asked alone (`81a447fb10`, `e8d73a75b3`):
    - the dip's base wall and right wall read `BandGap` built and mirrored, and `BracketBudget` turned;
    - the notch's `P`/`stepR` reads `BracketBudget` exactly where main's `at_budget` table says.

    The whole-body pins name what they find. The notch names an edge of `S` within the band of `P`. This corrects the author's earlier report of a part of `T`'s rim; is the correction right? The dip names a cap edge along one side of the gap in the band of the wall across it, with mirrored swapping the sides.
    - Does each pin now fail if main's in-walk bracket regresses? Run one mutant on the bracket (e.g. `BandGap` never raised) and name the rows red under it.
13. **The fast-set bar, fixed at its cause.**
    - The whole slit ring joins the slow set with its line: 29.8 s against main's 0.21 s, because its three K·ε readings run their part reading to `RUN_CUTS` (4–8 s each). Is that cost the unit's design, or a defect the slow set hides? A defect is a MAJOR.
    - The second hold row (1.2–1.4 s) joins the slow set too.
    - The author's box failed the bars script (factor 0.61 < 0.75), and the author re-timed rows alone. Read the bars on your machine the way the hosted job reads them.

**Mutants.** The author reports red: M12, M13, M16, M17, M23 (19 rows), M24 (12), M25 (2), M26 (19), M27–M30. M5, M7, M14 and M18 survive, as judged in round 2. Spot-check two of the red, your choice, and any one you doubt.

**Re-runs** the author reports:
- topo lib at 1e-9: 7 red. Six of them are main's. The seventh is `cone_fuzz` on seed `0xbd80f3d7a03afad2`, which main fails on the same seed.
- geom-brep near-run rows: 11/11.
- sweep injectivity: 171/171.
- the near-run rows at 1e-6 and 1e-12: 54/54 each.

Spot-check the `cone_fuzz` seed on main.

## Gates

- `scripts/gates/` whole (`GATE_BASE=cf50f8350f`), including `payload-rung-sweep.py --check`;
- rustfmt;
- `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
- the doc gate;
- the endpoint census (`--run-ignored all --ignore-default-filter`), reported as clearance 61/19, passing;
- the fast-set bars (`scripts/check-fast-set-times.py`);
- `check-slow-set-names`.

The hosted run is the orchestrator's to read, on the merge.

## Runs

Unique signal only.
- Use one `CARGO_TARGET_DIR` outside the checkout.
- Build at the gate profile with `CARGO_BUILD_JOBS=3`, one heavy build at a time.
- Detach long jobs with `setsid` and poll them in the foreground.
- Never end a turn with background work still active.

Aim for about two hours.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 80 lines, then end your turn. Never name your model. It must carry:
- a verdict on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
- items 1–13 as one table: landed, landed in part (say what is left), or not landed;
- MAJOR / MINOR / NOTE findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a short `## Style` section;
- what you executed, against what you only read;
- wall-clock time and tokens, if your harness reports them.
