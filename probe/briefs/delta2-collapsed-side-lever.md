# Second delta read: a collapsed side reads its lever (PR 9698), after its second fix pass

You read PR 9698 (`boxfinish/collapsed-side-lever`) at `e33037882c`. The second fix pass is in. Read the delta to the frozen head **`d7676ab601c177110ac9523ad69c5533fa9dc6e3`**; hosted `gate ok` and closure are green on it.

Read the PR's body first, then its comments. The fix list it answered is `probe/briefs/fix2-collapsed-side-lever.md` on `boxfinish/briefs` @ `53ff2e96ac`. It is the adjudicated union of both delta reads; read it to see what was asked. `docs/prompts/reviewer-style-lane.md` still binds you.

## What the implementer reports

1. **The cap.** `TILE_READS` counts only quarter reads past the first tiling. The 8/9/12-cell rows read `Positive`, and each flip is named. The two many-cell rows are folded into one.
2. **The `f64` ulp.** The open-channel test compares a box, as the chains are held, against the domain held by the same step, rounded outward (`Tiling::held_domain`). The far-side row holds seven domains, all reading `Positive`. The past-the-domain row is still green. Residue, stated in the body: a rational piece on the far side can still read an ulp past.
3. **Spent and Fold.**
   - A new `ChartSideUnread::Spent` marks the budget's end.
   - `Fold` now needs evidence: two tiles sharing an edge whose centre normals point opposite ways, one reading no element, with budget left. A pair read once the budget is spent is `Spent`.
   - The corner row is green, and a C0 crease (the spiked tube) is not a fold.
   - The elbow rows' 12 reads now end `Spent`. Their pinched walls turn flat back along u = 0.5, with normals (−0.08, 0, −1) against (0.14, 0, 0.99), at 64/64 reads.
   - Short of the last rung, no side is read while a zero-element tile can still be quartered (`Tiling::unresolved`).
4. **A fold beside a collapsed side.**
   - `x = (u − c)², y = uv` reads no side for c from 0.1 to 0.6. At c = 0.02 and 0.05 it still reads `Positive`, as does review 1's fan.
   - Filed P2: `work/boxfinish/a-fold-the-tiles-do-not-resolve-reads-a-side.md`. The fan row stays `#[ignore]`d, citing it. Claim 3 is narrowed.
   - The bow-tie row and the c = 0.3 row now assert "no side (`Fold` or `Spent`)". Both end `Spent`.
5. **The cap row** asserts `Spent` by name, with no wall clock.
6. **Structure.**
   - Both collapsed-side notions are gone, and `on_collapse` with them.
   - `read_tile` returns `Option<Tile>`.
   - `Tile::over` gives a stated tile a finite rect.
   - The cover's shifts are bounded by `COPIES`.
7. **Corpus** at opt-level 1, old path beside new, all green, and no read changed sign:
   - the sweep fast set: 43 former `NoLever` all read `Positive`, and 4 of 8 `Undecided` decide;
   - the pinned slice: 171 former `NoLever` → 159 read a side, 12 end `Spent`;
   - step-import: 68 → all `Positive`.

   Cost: the former-`NoLever` median goes from 0.09 to 5.6 ms. Three rows move to the slow set.
8. **Not re-run this pass:** the mutant table (it is the first pass's), and ε 1e-6.

## Claims to falsify

1. **No face `main` decides is now exempt or flipped**, through the cap, the far-side domain test or `Spent`. Try many-cell charts, off-zero domains on both channels, rational far-side pieces, and charts that need more than 64 quarter reads.
2. **`Fold`'s evidence test** (opposite centre normals across a shared edge, one tile with no element) is right in both directions. No honest wall reads `Fold`: try element zeros at a point, a corner, along a line, and C0 creases. A sign change the budget can reach reads `Fold` or `Spent`, never a side.
3. **`Tiling::unresolved` cannot make a decidable honest face read `Spent` where it read a side at `e33037882c`.** Say which faces moved, if any.
4. **`held_domain` is sound at `Interval`** as well as at `f64`: no box past an open channel's domain reads as inside it.
5. **The new and changed rows pin the new terms.** Run the mutants you need on `Spent`, `Fold`'s evidence, `held_domain` and the cap's count. The mutant table was not re-run this pass.
6. **Nothing either previous read found is undone**, at the run's ε and at 1e-6.

## How to work and the report

As in your earlier reads: the frozen head, your own target dir, and executed evidence where you can. Push any rows to the same review branch you used, on this head.

The report gives:
- a verdict on the ladder;
- findings by severity, each marked DEMONSTRATED or BY-INSPECTION;
- what you executed;
- the rows you pushed.

Send it to the orchestrator `session_013QoYWYDafoXFXBkoDoWM5w` with the claude-code-remote `send_message` tool. Name no model in it.
