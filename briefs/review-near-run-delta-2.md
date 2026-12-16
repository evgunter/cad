# Delta review 2: near-run (PR 8408), fix pass 2

You read PR 8408's fix pass at the frozen head `ec90ea2147` and reported NOT-MERGEABLE-AS-IS on one MAJOR you both demonstrated: the wholeness search let a count, and the chart, decide whether a face with a point past the band is cleared. Fix pass 2 ran off the adjudicated union of both delta reports (`briefs/fix-near-run-2.md` at `8068d95bfa`, letters A–J and what was not taken). This is its delta review.

The rules of your first brief still hold (`briefs/review-near-run.md`):
- work alone, and message no session but the orchestrator;
- never name your model;
- no trailer on a commit;
- no PR.

`docs/prompts/reviewer-style-lane.md` still binds.

**The frozen head is `e921a69dc6a8a9025b55ea2189a35800a18c2622`.** Check it out with `git fetch origin embed/near-run && git checkout --detach e921a69dc6`. Main `ce76702ed2` is merged into it (with PR 8359's census pins, at `4d1e39fbd9`).

Main has since moved about 300 commits, and the head conflicts with it in eight files, among them `clearance.rs`, `shell.rs` and the census. The author will merge main after you start. You will be told the merge's sha. Read its conflict resolutions as an addendum to this review, against both parents. They must change nothing this pass decided.

The author is still running the red rows on main's tree, the fast set, the near-run rows at the three ε, the sweep injectivity rows and the tour on this head. Their tables will land in the PR body. You will be told when.

Read the pass three ways:
- **the unit as it stands:** `git diff ce76702ed2...e921a69dc6`;
- **the unit as you last read it:** `git diff 00bf4c5b75...ec90ea2147`;
- **the pass's own commits:** `git log --first-parent ec90ea2147..e921a69dc6`. There are 24, from `b19a87c6f2` to `e921a69dc6`, and one merge (`4d1e39fbd9`). Read each of the lane's commits against its first parent.

The PR body (`gh api repos/evgunter/cad/pulls/8408 --jq .body`) is the author's account. Read it once, as a hypothesis.

Continue your probe branch, or start one with a `-delta2` suffix beside it, and say which.

## Claims to falsify

1. **Letters A–J and your last report, one table.** Mark each fixed, fixed in part (say what is left), not fixed, or not taken (does the reason hold). Run, not read: A, B, D and E.

2. **No count decides the wholeness verdict (letter A).** The author reports a cause table, then a new search:
   - the ordering key is the station's carrier floor;
   - off-face cells are ordered by how near they are to the boundary;
   - a certified bound from the foot prunes cells;
   - the stop at the band's scale is gone;
   - a point door decides cells the search leaves undecided.

   The author's scan: 17 charts at 0.5 to 3000 bands and three ε. Every cap 1.02 bands deep or deeper clears, and every cap 0.9 bands deep or shallower refuses as `WitnessCells`. Verdicts are the same at `WITNESS_CELLS` / 4. At most 305 cells are read before the witness. Your hole fixture is found in 0.01 s.
   - Re-run your own probes from the last round (R1: the seven charts and the hole fixture; R2: the 12-chart scan and the budget knob) on the head, at the three ε, both orders, the budget at /4, ×1 and ×16.
   - **Can any count still decide the verdict on a face with a point past the band**, at any chart, depth, pose or ε you can build? That is a MAJOR.
   - **Can the new order clear a face that should refuse?** Try:
     - a foot bound that is not certified at a singular chart point;
     - a point door that admits a station off the face;
     - a cap whose carrier floor is past the band while its boundary dips in.

     A clearance that should refuse is a MAJOR.
   - One fixture is reported unbuilt at ε 1e-6 near the pole. Is that the fixture's limit, or does it hide a verdict?

3. **The survivors of the author's mutant table.** Of 25, these survive. Judge each: equivalent (show why), cost-only (show that no verdict moves), or a missing row (name it and say what it should assert).
   - M5: the quarter-reach check dropped.
   - M7: the plane part left unread. The author says every plane body is read at placement first, so no row reaches this arm.
   - M12: a reading within the band taken as clear. The author added a row for it (`e921a69dc6`, a face wholly within the band of the other refuses naming it). Is M12 red on it, and does the row assert the part named?
   - M14: the stop at the band's scale restored.
   - M16: the on-face key dropped. The author says the foot bound prunes every cell over the solid part anyway, so the key saves cells and decides nothing. A row on cell count would make it red. Is cost-only the right call?
   - M18: the whole-carrier floor read first, dropped. The author calls it work-saving only.

   Run two mutants of your own aimed at claim 2.

   **The counters and probes.** Several commits add counters and probes (`b19a87c6f2`, `73ac3b7b15`, `d293fdcfc1`, `9a996e9a02`, `a40c16ae40`, and others). Is each one test-only, or does it leave a counter, an allocation or a branch in production code? If one stays in production code, is that worth its cost, and is it stated?

4. **The refusals by cause (letter C), and the hold (letter D).**
   - Is each stop typed and worded by what happened: witness found, every cell decided within the band, budget spent? `RunCuts` likewise.
   - Where the exhausted case names a part or the face, which DESIGN clause does the author read it from? Does the clause say so?
   - Is `budget_not_held` red on the `#[cfg(test)]` stand-in, with no switch in production code?

5. **The endpoint reads (letter F).** The author routed some sites through the one home and kept bracket ends at `off_level` and `off_flat`, with the reason at each site. F allows that.
   - Is each stated reason true of the value read there?
   - Do the two doc sentences in `carrier.rs` and at `lo` say one thing now?
   - NearRun's `Trv` lows and highs: certified, or reasoned at the site?

6. **The sweep fold row now also accepts a `Sliver{near}` refusal before the walk.** The fold body is a defect body, and main refuses it at the pair budget.
   - Is accepting the earlier refusal sound? It must not let a crossing body through: does the walk's crossing still outrank it?
   - Does the row still assert what its name says?

7. **The rows (letters B, E, G, I).**
   - B: does the on-face guard row turn red under `on` forced true?
   - E: the `each_run` fixture with `trim_low` 2.0, and the premise asserted where it is used.
   - G: the controls row asserts each pose below 1e-9; `stood_down` is gone or only a note; the named-part rows assert the intended part's key and side.
   - I: each text item.

8. **The re-runs and the fast set (letters H and J).**
   - The author compared 11 topo reds and 40 sweep reds against main. Spot-check two of each: is each red main's?
   - The clear tongue pair runs about 10× main and moved to the slow set. One part per pair spends the time; the other 13 clear on the carrier floor. Is the cost real, its reason true, and the move the right one rather than a fix?
   - The fast-set bars refused the author's machine (factor 0.675 under the floor 0.75). The author re-timed under a driver with the floor eased to 0.6. Read the bars on your machine the way the hosted job reads them.
   - Main's five parity rows: are they back in the per-PR gate?

9. **Gates.**
   - `scripts/gates/` whole (`GATE_BASE=ce76702ed2`), including `payload-rung-sweep.py --check`;
   - rustfmt;
   - `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
   - the doc gate;
   - the endpoint census (`--run-ignored all --ignore-default-filter`). Main's pins lag main's tree. The author reports every file matching the tool, `clearance.rs` 58/15 included, except `injective.rs`, which reads 421 against main's pin of 417. That is main's drift; the head adds nothing there. Check both claims;
   - the fast-set bars (`scripts/check-fast-set-times.py`);
   - `check-slow-set-names`.

   The hosted run on `e921a69dc6` is the orchestrator's to read.

## Emphasis for the style lane

- The new search: does its doc say what orders it and why that order meets the rule, without the PR body?
- The refusals by cause: does each read as its cause at the call site?
- The bracket reads kept at `off_level` and `off_flat`: is the reason at each site a reason, not a hope?
- Rows restated after the pass: does any row now assert less than its name says?

## Runs

Unique signal only.
- Use one `CARGO_TARGET_DIR` outside the checkout.
- Build at the gate profile with `CARGO_BUILD_JOBS=3`, one heavy build at a time.
- Detach long jobs with `setsid` and poll them in the foreground.
- Never end a turn with background work still active.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 120 lines, then end your turn. Never name your model. It must carry:
- a verdict on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
- MAJOR / MINOR / NOTE findings with each claim answered, each MAJOR marked DEMONSTRATED or BY-INSPECTION with its defect class;
- claim 1 as a table;
- a `## Style` section in the style lane's form;
- the rubric;
- what you executed, against what you only read;
- wall-clock time and tokens, if your harness reports them.
