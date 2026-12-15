# DELTA review: PR 9314 (`heldrecords/at-rest-table-reach`), frozen head `f8d70f1a41`, previous reviewed head `d281d2192d`

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- The PR body, which is rewritten.
- The build brief `briefs/at-rest-shared-run.md` on this branch.
- `[ev]` PR 9384's body and diff in full: the tier 3′ census paragraph in `crates/topo/README.md`. That is the design this PR builds. Ev has not yet chosen between the three-arm form (the sliver run refuses, as the diff states) and the two-arm form (under the band, it is not read). The sliver arm must be in one place.
- The previous delta's probe branch `heldrecords/review-at-rest-table-reach-delta-*`, which you may reuse.

The previous delta found MAJOR-1: the C4 table levered the second order at the meet's along-locus diameter or the box reach. The fork weighed it and settled on the shared run.

Review `git diff d281d2192d...f8d70f1a41`, ignoring the main merges. Also check that `git diff origin/main...f8d70f1a41` holds nothing the delta does not explain.

**Claims to falsify:**
1. **The reading matches 9384's text.**
   - On each side of the locus: the lesser of the two faces' runs across it, in the common tangent plane. The arm is the greater side. The n row never enters.
   - Line: each face cover's support along ±(dir × n).
   - Coaxial circle: the meridian window of a torus or sphere face, else the axial or radial row; otherwise `RunUnread`, with no stand-in.
   - Is anything wider standing in for an unreadable run?
   - Are the box and `cover_reach_about` gone, and is no reader left on the old lever? Grep for `box_reach`, `cover_reach`, `table_extent`, `across`, `diameter`.
2. **The lane's deviation.** It reads the meridian window wherever a face has one, not only for an oblique meridian. Its reason: a torus patch's radial row is its whole tube, so an exact kiss can never read Zero.
   - Is reading the window on axial or radial meridians sound?
   - Is it narrower or wider than the row there, in each case?
   - Can it read a run smaller than the face's true run (unsound: it would certify a parting that isn't there)?
3. **The pad.** The lane pads by π·band.zero wherever it reads a window, saying a torus window widens by the chord slack π·a/r rad, which is π·a along the meridian. A whole-turn window runs half a turn either way.
   - Re-derive the pad. Is π·a an honest bound on the cover's allowance along the meridian, and not merely a number that made one pin pass (`torus_touch_off_faces::a_touch_along_a_parallel_refuses_off_its_face`)?
   - Could the pad push a definite run into Zero, i.e. read LocusOnly where the faces truly part?
4. **The verdict.**
   - Zero → `LocusOnly`: private constructor, no so, no deferred reading or crescent, `folded_parallelism`.
   - Sliver → refused in band, at one site (`SecondArm::Sliver`).
   - Definite → the sagitta.
   - Is LocusOnly unforgeable outside the reading?
   - Is the debug_assert (Contact never reads LocusOnly) an assertion of a true invariant, or reachable on legal input?
5. **Callers.**
   - The door, the at-rest table and `tangent_pair_relation` must read one function, identically.
   - The lump and injective arms are touched only by a NOTE.
6. **Pins.** Each new pin must go red under its natural mutation:
   - side = max, not min;
   - the n row enters;
   - window not read;
   - pad 0;
   - sliver → build.
   Check the rods at 3e-5 staying with the lump row, and the stacked-tori pin being only at reading level. Is the end-to-end refusal at `circle_torus_sub_side` honestly another row's?
7. **Evidence.**
   - The lane reports no verdict moved and no built→refused (base 609bb72ba9 → head 5598389db7, slow set, default and 1e-12), and the box cap's 16 `a_*` and 11 1e-12 reds gone.
   - Check this on at least topo census, union_fold and sweep `a_*` at default and 1e-12.
   - `review_4781_r2_probes::r2_every_same_side_touch_pose` moved its refusal site at 1e-12 (KernelLimit → CurvedPierceUnsupported). Is that an honest move?
   - The gate's two reds: `offer_rows::every_withdrawn_tolerance_stays_withdrawn` and `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` at 1e-12. Are both red on main?
8. **Rows.** `heldrecords/the-rim-bend-reading-levers-its-sagitta-at-the-rims-length` should be accurate. Is `honeone/contact-verify-levers-a-tangency-at-the-locus-not-the-faces` really the surface-level door's row?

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
