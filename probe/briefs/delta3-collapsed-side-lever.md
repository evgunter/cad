# Third delta read: a collapsed side reads its lever (PR 9698), after its third fix pass

You read PR 9698 (`boxfinish/collapsed-side-lever`) at `d7676ab601`. The third fix pass is in. Read the delta to the frozen head **`46e4be7f88d458684bbe19153179f2d6494479b6`**. Hosted `gate ok` and closure are green on it.

This is a CONFIRMING read: was the one MAJOR you both found fixed at its cause, and did the fix undo anything? It is not a fresh soundness hunt over the whole PR. Keep it short.

Read the PR's body first, then its comments. The fix list it answered is `probe/briefs/fix3-collapsed-side-lever.md` on `boxfinish/briefs` @ `aa2a05bb5f`. `docs/prompts/reviewer-style-lane.md` still binds you.

## What the implementer reports

1. **One box, one coordinate system.** `speeds_over` now matches the box against tiles in held coordinates. The tiles are held about the origin by the same function that holds the domain (`held_out`), and nothing rounds back into chart coordinates.
   - Both reviewers' domain rows are green.
   - `dome_on` writes its end knot as the stated number. The body says the earlier far-side row's domains were not what it claimed.
   - The implementer re-ran with seeded generators of its own of your shapes (two-decimal domains in [−10, 10]), because your generators are not in your rows. 250/250 domes read `Positive` with every flip named, and 150/150 two-channel domains read `Positive`.
2. **The rational far side is not closed.** 191/400 weighted far sides read no side, against 0/400 at weight 1. Filed P2 `work/boxfinish/a-rational-far-side-piece-reads-past-an-open-channels-domain.md`. The row stays `#[ignore]`d, citing it.
3. **Fold evidence as a class:** filed P2 `work/boxfinish/the-fold-evidence-is-a-point-sampled-normal-pair.md`. The tent and cone rows stay `#[ignore]`d, citing it. Claim 2 is narrowed in the body.
4. **Rows.**
   - The two `unresolved` rows are folded into one, keeping `no_side_is_read_past_a_tile_that_may_yet_be_quartered`.
   - New: `the_first_tiling_is_not_charged_against_the_budget`, `a_fold_read_with_the_budget_spent_is_spent`, `tiles_meeting_at_a_corner_alone_are_no_folds_pair`.
   - The mutant table, re-run at this head: all 26 mutants red, including the old defect put back (the box moved back to the tiles).
5. **Cost** is stated in the body. The cheaper stopping rule needs the signed element, so it is named in item 3's row and not taken here.
6. `Spent`'s doc lists what remains: no positive element, or a fold pair read with the budget spent.

## Claims to falsify

1. **The far-side fix holds on your own generator.** Re-run the shape you used last time (the domes, or the seeded two-channel domains) at this head. Then try:
   - domains far from zero on the far side only, or on the near side only;
   - a domain ending exactly at zero;
   - a negative span;
   - a very short span far from zero (e.g. `[1e6, 1e6 + 1e-3]`).
   Any face `main` reads with a side that now reads no side, or any flipped face that goes unnamed, is a MAJOR.
2. **Holding the tiles about the origin did not move anything else.** A tile's rect is now held, so a tile can meet a box that its chart-coordinate rect would not, or the other way. Check:
   - no box reads inside an open channel's domain when it lies past it;
   - no near-side read changed sign or lost its side;
   - the corner row, the cap rows and `Spent` still hold.
3. **The two filed rows say what is true**, with your measured numbers in them.
4. **The new rows can fail.** Spot-check the mutant table: run two or three mutants of your own choosing, the old defect among them.

## How to work and the report

As in your earlier reads: the frozen head, your own target directory, executed evidence where you can, and mind the disk. Push any rows to the same review branch you used, on this head.

The report gives:
- a verdict on the ladder;
- findings by severity, each marked DEMONSTRATED or BY-INSPECTION;
- what you executed;
- the rows you pushed.

Send it to the orchestrator `session_013QoYWYDafoXFXBkoDoWM5w` with the claude-code-remote `send_message` tool. Name no model in it.
