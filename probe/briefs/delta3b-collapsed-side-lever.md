You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`).

# Confirming read: a collapsed side reads its lever (PR 9698), its third fix pass and its merge of main

You review PR 9698 (`boxfinish/collapsed-side-lever`) at the FROZEN HEAD **`04203a1f663704b62fcb966ed15976eddb66bd36`**: check that commit out and review it, whatever the branch does later. Hosted `gate ok` and closure are green on it.

This is a CONFIRMING read of the delta from **`d7676ab601`** to that head, not a fresh review of the whole PR. Two earlier rounds of review found and fixed most of what there was to find. The questions are: was the last MAJOR fixed at its cause; does the merge of main read soundly; and did either undo anything. You are new to this PR, so read enough of it to judge the delta, then spend your time on the delta.

## The PR in brief

Check 6 is the per-face sense gate: it reads which side of each face its material lies on and refuses a face whose sense is inverted. On `main`, its spline reading (`topo::spline_trim::chart_side`) metered the loops' signed chart area by one lever, the least arm over the loops' window. On a wall with a **collapsed side** (an apex, where a whole edge of the chart maps to one point), that arm is zero, so the face read `NoLever` and was exempt: a flipped wall passed.

This PR meters the side over a **tiling** of the chart instead:
- each tile reads its own metric width, and each piece of the boundary is bounded at the speeds of the tiles it meets;
- tiles with no positive element are quartered, up to a budget (`TILE_READS`);
- the reading ends `Spent` when the budget runs out, and `Fold` when two tiles across an edge have opposed normals.

## What the delta holds

1. **Third fix pass** (head `46e4be7f88`; the fix list is `probe/briefs/fix3-collapsed-side-lever.md` on `boxfinish/briefs` @ `aa2a05bb5f`).
   - *The MAJOR, fixed.* `Tiling::speeds_over` tested a boundary piece's box against the domain in coordinates held about the chart's start, then moved it back into chart coordinates to find its tiles. Where the domain's far end is small next to its span, that move put the far end one rounding step past the last tile, so far-side pieces met no tile and the face read no side. Now the box is matched against tiles held about the same origin, by the one function (`held_out`) that holds the domain.
   - The implementer re-ran with seeded generators of its own, because the reviewers' generators are not in their rows: 250/250 domes and 150/150 two-channel domains read `Positive`.
   - *Filed, not fixed:*
     - P2 `work/boxfinish/a-rational-far-side-piece-reads-past-an-open-channels-domain.md`: 191/400 weighted far sides read no side, and 0/400 at weight 1.
     - P2 `work/boxfinish/the-fold-evidence-is-a-point-sampled-normal-pair.md`: an honest tent or cone into a collapsed side spends the budget.

     `main` read both cases `NoLever`, so neither is a loss.
   - *Rows:* the two `unresolved` rows are folded into one. New rows: `the_first_tiling_is_not_charged_against_the_budget`, `a_fold_read_with_the_budget_spent_is_spent` and `tiles_meeting_at_a_corner_alone_are_no_folds_pair`. A 26-mutant table is in the body.
2. **Merge of main** (head `04203a1f66`). RESTFRONT's PR 9729 (read its body) added a **strip form** to `chart_side`, for walls whose loops wind a closed channel of the chart: a seamless tube between two rims.
   - 9729 metered the strip form with the old lever.
   - In the merge, both forms (Green's and the strip form) are metered through this PR's tiling by one function, `chart_winding_by`. The old lever is gone.
   - `AreaTerms` carries per-channel runs.
   - 9729's stated-chain rows run on an isometric tile over their window.
   - New row: `a_wound_band_beside_a_collapsed_side_reads_its_side_through_the_tiles`, a decagonal pyramid closed in `u` with its apex at `v = 0`.
   - The PR body's section "Merge of main: PR 9729's strip form read through the tiling" is the author's account.

Read the PR's body (the `[ev]` note at its top is answered; ignore it), then its comments. The body is the author's account and this brief is the dispatcher's: both are hypotheses to check against the tree.

## Read first
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and carries `sure` / `likely` / `unsure` on every finding.
- `memories/review-and-dependency-policy.md`.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/README.md` on check 6 and the spline reading.
- The diff `d7676ab601..04203a1f66` (`git diff d7676ab601 04203a1f66 -- crates/`). Also read `chart_side`, `Tiling` and `chart_winding_by` whole at the head.

## Claims to falsify

1. **The far-side fix holds.** Generate domains of your own:
   - far from zero on the far side only, or on the near side only;
   - ending exactly at zero;
   - a negative span;
   - a very short span far from zero (e.g. `[1e6, 1e6 + 1e-3]`);
   - two-decimal domains in `[−10, 10]` on both channels.

   On each, an honest dome or two-channel chart must read its side as `main` does, and a flipped copy must be refused. Any face `main` reads with a side that now reads no side, or any flipped face that goes unnamed, is a MAJOR.
2. **Holding the tiles about the origin moved nothing else.** No box reads inside an open channel's domain when it lies past it. No near-side read changes sign or loses its side. The corner row, the cap rows and `Spent` still hold.
3. **The strip form, read through the tiling, is sound.**
   - 9729's tube rows (both scalars) and its stated-chain rows must read as they did on `main`: honest `Positive`, flipped refused, thin `Thin`, undecided `Undecided`.
   - Try a wound band beside a collapsed side (the new row), then your own: a band whose floor dips toward the apex, and a closed channel whose period is not 1.
   - A strip-form reading that flips sign, or reads a side the tiling cannot bound, is a MAJOR.
   - Check that no part of the old lever survives on any path.
4. **The two filed rows say what is true**, with your measured numbers.
5. **The rows can fail.** Run two or three mutants of your own choosing. Include the old defect put back (the box moved back to chart coordinates) and the strip sum skipped.

## How to work
- Your checkout may be shallow: run `git fetch --unshallow origin` before any `git merge-base`.
- Use your own target directory outside the checkout: `CARGO_TARGET_DIR=/home/user/review-csl-target`. Set `CARGO_INCREMENTAL=0`. CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1`.
- Use your own scratch directory (`/home/user/review-csl-scratch`), never the shared session scratchpad.
- Launch any job that outlives a 600 s call `setsid`-detached, and poll it in the foreground. Never end a turn with a job or a wait pending.
- Mind memory and disk: build ONE job at a time (`-j1` for the large crates), and run tests with `--test-threads 4`. Delete target directories you no longer need.
- GitHub: `gh api` REST only (`gh pr …` porcelain is refused here), for reading.
- Execute: probes, mutants, generators. A claim you only read is reported as read.
- NO Co-Authored-By trailer in anything you commit. Do not name yourself, your model, any model or any lane, anywhere. No email addresses or personal identifiers.
- Push any rows you add to the branch named in your dispatch message, on this head. Name each row with what it is red under.

## The report
- First, within ten minutes of reading this: one line to the orchestrator with your estimate of the time to the report.
- Then ONE message with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed; `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤100 lines:
  - the verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
  - MAJOR / MINOR / NOTE findings, each marked DEMONSTRATED or BY-INSPECTION, with its `file` and name;
  - a `## Style` section, per the style lane, on the delta only;
  - what you executed;
  - the rows you pushed.
- Then hold for a delta read.
