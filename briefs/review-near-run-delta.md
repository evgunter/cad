# Delta review: near-run (PR 8408), the fix pass

You reviewed PR 8408 at the frozen head `1c3d2264e3`. The fix pass ran off the adjudicated union of both reviews (`briefs/fix-near-run.md` at `2ba83b0c89`, items 1–11 and what was not taken). This is its delta review.

The rules of your first brief still hold (`briefs/review-near-run.md`):
- work alone, and message no session but the orchestrator;
- never name your model;
- no trailer on a commit;
- no PR.

`docs/prompts/reviewer-style-lane.md` still binds.

**The frozen head is `ec90ea2147259059cc2d54c7cbd9b9bdc84f9939`.** Check it out with `git fetch origin embed/near-run && git checkout --detach ec90ea2147`. The base is main `00bf4c5b75`, merged at `8eec106852`. The pass merged main three times before that (`759ea67a52`, `481d0b77e5` and `632985c35e`, the last reaching `933ef3af2c`).

Main moved about a thousand commits under the pass, so read the fix pass as the unit's diff before against after:
- **the unit as it stands:** `git diff 00bf4c5b75...ec90ea2147`;
- **the unit as you reviewed it:** `git diff 3f4a1d915d...1c3d2264e3`;
- **the pass's own commits:** `git log --first-parent 1c3d2264e3..ec90ea2147`. There are thirteen of the lane's own, from `c9f410b89e` to `6a9e37c9b1`, plus the merges and a format commit. Read each lane commit's diff against its first parent.

The PR body (`gh api repos/evgunter/cad/pulls/8408 --jq .body`) is the author's account. Read it once, as a hypothesis.
- Its closing runs were made on `6a9e37c9b1`, merged with main `933ef3af2c`.
- The author is re-running the gates, the slow-set selection, topo and geom-brep at 1e-9, sweep at 1e-9, and the tour on `ec90ea2147` while you read. If any of those changes the head, you will be told.

Continue your probe branch, or start one with a `-delta` suffix beside it, and say which.

## Claims to falsify

1. **Your first report, finding by finding, and the fix brief's items 1–11** (one table). Mark each fixed, fixed in part (say what is left), not fixed, or not taken (does the reason hold). Run, not read:
   - item 2 (the wholeness ask);
   - item 5 (an ask's budget refusal held for the walk);
   - item 9 (the endpoint reads).

2. **The wholeness ask finds a clear face within its budget, and the sample count decides nothing** (item 2). The search now climbs toward the face's farthest point by on-face stations. It halves across the side that is longer in model space, and drops Outside cells (`2dc1fefc1f`).
   - Re-run your cap table: 1.2 to 1000 bands, at the pole and across the seam, at ε 1e-9, 1e-6 and 1e-12, at both scalars where the fixture has both.
   - A cap whose points are past the band must read clear, and a cap within the band must refuse. Is that monotone in depth now?
   - The body says no sample count and no halving count is left to order or stop the search, and that the 7-point samples and `WITNESS_HALVINGS` are gone. Check that. The one count left is `WITNESS_CELLS` (= `RUN_CUTS`). **Can it decide a verdict on a face with a point past the band**, at any chart, depth or pose you can build? That would break the program's rule that a count chosen ahead of a decision may not decide one, and is a MAJOR.
   - **Try to make the new order fail:**
     - a face whose farthest point is near the band while a clearer point sits elsewhere;
     - a face whose longer model-space side is the wrong one to halve;
     - a chart whose stations crowd at a singular set.
   - Is the old-count mutant now red at 1e-6?
   - Did anyone build the cap as a body and read it on main and on the head? If not, can you?

3. **The new refusals** (items 4 and 5, `acb1b7a93b`).
   - `CellBudget::WitnessCells`, and the rewording of `RunCuts`, `Sliver{near}`, `NearPart` and the shell's sliver text: is each true of what was searched and what was found?
   - `RUN_CUTS` now states its fall-backs and its worst case. Check the arithmetic, and say how often each stop is reached on the unit's rows and the sweep's embedding rows.
   - An ask's budget refusal is now held for the walk, as a named sliver is.
     - **A body main certifies may not refuse on the head.**
     - **A crossing may not be certified:** the walk's certification must never override an ask's refusal.
     - Build the case that separates the two, and say which row and mutant pin the hold.

4. **What can now certify more.** Two changes are candidates.
   - **An unbounded distance reads past the band, so placement reads plane faces** (`13e89eeee3`). A part past the band from the face's whole carrier clears before the boundary is read.
   - **A value's ends are read off its bracket, a clamped enclosure included** (`36015a28a7`, `ff7cbfaf47`). The reason given at the site is that every value read is a distance whose true value lies in its operations' domains.

   For each: **try to make it clear a part that should refuse.** Examples:
   - a plane face whose carrier is far but whose boundary dips into the band;
   - a clamped enclosure whose clamp hides a value under ε.

   A clearance that should refuse is a MAJOR.

5. **The endpoint reads** (item 9, `48997a782e`): `geom::cover::{low_end, high_end, least_magnitude}`, one home, and NearRun keeping only certifying lows and highs.
   - Does every site item 9 named now ask, or say at the site why it needs no ask?
   - The census moves. Does each move go with a reader that came or went?
   - Did any read escape the census's textual count again?

6. **The third distance and the rows** (items 3, 8 and 10).
   - The new P1 unit row for "the rest of an edge": does it quote the clause with its DESIGN line, name its waiters (`no-run-gate`, and EMBEDCORNER's fillet-junction row) and the second shape, and carry no false claim?
   - Is the shallow-pinch row closed with what supersedes it?
   - The lever rows, the curved-edge row and the arc row were closed or re-measured. The undecided-station, reach-term and f64-cutter rows were banded. Is each true of the head and banded right?
   - `refuses_at_the_edge` and `names_a_part_in_band` pin the named part, its side and the shared cell. Do they?
   - The controls row "stands down loudly". Does it assert every pose it names at every ε it runs?

7. **The reshuffle and the small things** (item 11). `ca3541dea4` moves NearRun, Chord and piece_below into `extent::near_run` "with no design change". Does the moved code match the old line for line, apart from the stated edits?
   - Are the silent skips now loud?
   - Is `Chord::of_circle`'s half turn asserted?
   - Is `by_placement`'s one-disc premise asserted or varied?
   - Are the floors at `piece_of` stated?
   - Are the halvers one?
   - Are visibilities narrowed or their readers named?

8. **The gates and the fast set** (item 1).
   - Read `7f85b19840`'s restated costs and the slow-set moves: the turned notch, the split top, the cap rows, and the eight sweep rows of edited files. Is each entry's stated cost true on the head?
   - The fin crown and the closed spine: was the waste found and cut, or only moved? A row moved to the slow set needs its cost on both trees and its reason.
   - The body says the three 1e-12 `pair_section` rows run past 40 minutes on main as well as on the head. Is that so?

9. **The mutant table** on the head, re-run by definition. Include item 2's and item 5's mutants, and two of your own aimed at claims 2 and 4.
   - Each must be built and red by name, and the tree diffed clean after.
   - Each survivor is a finding, given with the row that should have caught it.
   - The body's widened survivors (M3–M7, M14 on the whole of topo; M21 on topo plus sweep injectivity) are said to show only main's reds. Spot-check one.

10. **Gates.**
    - `scripts/gates/` whole (`GATE_BASE=00bf4c5b75`), including `payload-rung-sweep.py --check`;
    - rustfmt;
    - `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
    - the doc gate;
    - the endpoint census (`--run-ignored all --ignore-default-filter`);
    - the fast-set bars (`scripts/check-fast-set-times.py`);
    - `check-slow-set-names`.

    The hosted run on `ec90ea2147` is the orchestrator's to read.

## Emphasis for the style lane

- `WitnessCells`, `RunCuts` and `Sliver`: does each refusal read as its cause at the call site, without the PR body?
- `low_end`, `high_end` and `least_magnitude`: is there one spelling, and does every site go through it?
- `extent::near_run` after the move: is it a module with one subject, and do its docs say what the code does?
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
