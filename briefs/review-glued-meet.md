# Review: PR 8724 (`heldrecords/glued-meet`), frozen head `49d19ce75a`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the lane's brief, `briefs/glued-meet.md`, on `origin/heldrecords/briefs`
- `crates/topo/README.md`'s tier 3′ clause from Ev's PR 8582 (a face–face tangency is read over the two faces' meet, at the door and at rest alike)
- the row it closes, plus the PR body
- PR 8476, which built `common_reach` and `tangent_pair_at_rest`

The clause is ratified. Do not re-open it.

Review `git diff origin/main...49d19ce75a`.

**What it claims:**
- The door sites `verify_distinct` → `tangent_line` and `coaxial_circle_typed` → `coaxial_circle` now read over `common_reach`, which is now two-operand and errs typed (`unreadable_extent`).
- The `None` → `pair_extent` arms are gone.
- `GluedPairs::build` stores the meet for Tangent-class pairs; Rest, Continuation and Junction keep `pair_extent`.
- `glue.rs`'s given-circle guard re-reads over the meet.
- The four readers (`insert.rs` germ_dir, vtxfac `tangent_lump`, recl ×2) are honest over the meet.
- Pin: a rod leaning on one long plate.
  - It builds at ε/150 and ε/3.4.
  - It refuses Escalated at ε/2.4.
  - It is red on main at ε/150.
- Movers: one refused→built, `a_plane_nearly_through_a_torus_axis_cuts_it_at_any_face_size` (GREEN's open main red). Built→refused: none.

**Claims to falsify:**
1. **The meet is the right extent everywhere it is now used.**
   - Construct a tangency whose meet is much smaller than either face's run, for example a short rod on a long plate's edge, or two plates offset so they overlap only partly.
   - Check that the door decides the same tangency the at-rest reader decides (PR 8476), at the same lever.
   - Find any case where the door glues over the meet but the at-rest census refuses the result, or the reverse.
2. **The reader audit.** For each of the four readers, check whether there is a site the reader visits that lies outside the meet, for example a germ at a face corner beyond the other face's extent. If a reader is handed a site outside the meet, does it refuse loudly, or read a carrier outside its decided reach silently?
3. **The torus mover.** It went refused→built. Verify it independently:
   - check that the closed-form volume holds;
   - check that the meridian-pose verdict "axis lies in the plane" is the honest reading at that ε, not an artefact of a narrower lever.
   The bar is Tier3 because the cut holds no record. Say whether a record should exist there: is there a touch the result has? If so, that is a finding.
4. **The window.** The lane says main builds only below about ε/300 and the head builds through ε/3.2, with ε/3 a knife edge. Check that the pinned refusal at ε/2.4 is a typed, honest refusal, not a coincidence of the downstream cap-edge lever. Is the knife edge at ε/3 reported honestly, given that it builds at 1e-6 and refuses at 1e-9 and 1e-12?
5. **Removed arms.** The `None` → `pair_extent` arms are gone. Grep for any caller that relied on them, including tests, and for any `common_reach` error that is now swallowed.
6. **Evidence gaps.** The slow set at 1e-12 could not be measured for sweep [b-q] and [r-z]. Re-run a targeted subset locally, base vs head: the glue, tangent, coaxial and torus modules at 1e-12. Report built→refused.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-glued-meet-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
