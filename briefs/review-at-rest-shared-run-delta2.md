# DELTA review: PR 9314 (`heldrecords/at-rest-table-reach`), frozen head `e7aba47244`, previous reviewed head `f8d70f1a41`

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- The PR body.
- `briefs/at-rest-shared-run-fix1.md` on this branch, including its closing ruling section (the window hull).
- `[ev]` PR 9384's body (corrected 2026-12-16) and its diff. The design is still unanswered by Ev: the sliver arm is three-arm for now and must be in one place.
- The previous review's probe branch `heldrecords/review-at-rest-shared-run-b7e41c` (c21fe7338), probes P1 to P4; reuse it.

Review `git diff f8d70f1a41...e7aba47244`, ignoring the main merges. Also check that `git diff origin/main...e7aba47244` holds nothing the delta does not explain.

The previous delta (at f8d70f1a41) found:
- MAJOR-1: support along ±t read a wrapping wall's far side, and the door glued a tangency (P1).
- MINOR-1: the debug_assert fired on legal input (P4).
- MINOR-2: a sphere window read off the wrong axis.
- MINOR-3: a torus with no window fell to the whole-tube row.
- MINOR-4: thin pins.
- MINOR-5: the meridian direction in Sliver.
- MINOR-6: a pair-wide pad.
- Notes and style.

The fix then hit built→refused on faces whose window the old reader could not read. I ruled the window to be the parameter hull of the face's own boundary loops (`cover::chart_hull`).

**Claims to falsify:**
1. **MAJOR-1.**
   - Each face reads its own run (`face_run` / `FaceRun`). A plane reads its support along ±t; a cylinder or cone its chart u window from the ruling, as arc r·Δu.
   - Re-run P1 at every wall: none may glue. Build further wrapping walls: seams anywhere, walls that leave and return, cones.
2. **The hull reader `cover::chart_hull`.**
   - It is the parameter hull of the face's own boundary steps' `chart_box` on the stored lift.
   - Is it a sound bound on the face's run: never shorter than the face's true run on either side? Shorter is unsound (Zero where the faces part).
   - Are unwrapping across the seam and a held pole (sphere) handled right? Try a cut piece with its seam inside it, a hull straddling the seam, and a face whose boundary pcurve bulges in u beyond its endpoints (does `chart_box` bound the whole step or only its ends?).
   - It needs no sense: is that true, or does a sense-less sheet read the wrong side?
3. **The quarter-turn cap.** "Each side's run is its arc r·Δ, up to the quarter turn past which the sheet turns back", and a whole-turn hull runs a quarter turn either way. The ruling said half a turn either way for a whole turn.
   - Is the quarter-turn cap sound as the sheet's run in the tangent plane?
   - Does it apply uniformly: cylinder, cone, torus, sphere, the line and the circle arm?
   - Can a face whose hull passes the quarter turn and comes back hold a run the cap hides?
   - Is it consistent with the README text in 9384?
4. **MINOR-1 to MINOR-6** as the lane lists them, each to be checked against the previous finding:
   - LocusOnly as an explicit first-order arm (P4, P2);
   - the axis check (P3; the upright cap read through its pole);
   - no row for any curved face, and an in-band whole turn is RunUnread;
   - Sliver is the run only;
   - one `chord_slack` source, and per-face pads.
5. **Pins.** Each new pin goes red under its natural mutation:
   - hull not read;
   - the quarter cap removed;
   - the whole-turn branch off;
   - the pad off;
   - support in place of the window.
   Check the 1e-6 fixes (the turned bore read from above by its window's slack; the h = 3e-5 rods by ε).
6. **Evidence.**
   - The lane reports no verdict moved and no built→refused (base 7f2e65dce2 → head 52b13b36cb, slow set, four slices, both ε), with round 8's four groups building again.
   - Check this on at least the slab rows, the ellipse rims, `sheets_part_on_slanted_rims`, `declaration_order_rows`, topo census and union_fold, and sweep `a_*` at both ε.
   - The gate's reds: GREEN's thin lemon (test kernel, 1e-12) and a slow-set job lost to runner shutdowns, re-run by the orchestrator. Confirm the lemon is red on main.
7. **Rows.** `heldrecords/the-glue-doors-table-levers-a-line-touch-with-no-length-of-overlap-at-the-span` is accurate; the honeone note is added.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-at-rest-shared-run-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, as plain text with no shell substitutions, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each with `file:line` and DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
