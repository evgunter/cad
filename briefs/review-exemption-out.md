# Review: PR 8721 (`heldrecords/exemption-out`), frozen head `5fed11d3965`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the lane's brief, `briefs/exemption-out.md`, on `origin/heldrecords/briefs`
- `crates/topo/README.md`, tier 3′
- the two rows it closes, plus the PR body

The ruling being applied is Ev's PR 5967, decision 3: the exemption retires. It is settled; do not re-open it.

Review `git diff origin/main...5fed11d3965`.

**What it claims:**
- `ee_collinear_lane` loses the `(Shared, Shared)` term. `Bound`'s Shared/Backed split is gone, and `ee_bound_backed` now returns bool.
- 4 notched-block rows read their halves' records; 6 exemption pins are inverted; the PR 4793 messages cite PR 5967.
- Movers: 4 rows went from built to refused, all of them test gaps that are now fixed. Door gaps: 0.

**Claims to falsify:**
1. **No door builds a shared-bounds overlap without its record.** The lane classified every mover as a test gap. Challenge that:
   - For each of the 4 movers, confirm the door's result really holds the record. The fix must read the body's own `records()`, not a hand-built record set.
   - Look for doors the measurement could not reach: sweep's 1e-12 slow set outside the 591-test filter (OOM), and editor-core paths that finish bodies whose records are dropped by a helper (the `halves_at_rest` class). Grep for helpers that finish or validate a body against `ContactRecords::default()` or an empty record set, and say whether any of them now hides a door gap or a test gap.
2. **The simplification.** Removing `Bound` and making `ee_bound_backed` return bool loses no reader. Does any path still need to tell "shared" apart from "backed" (a vertex kiss, or a single shared bound)? The one-shared-bound case must still refuse or pass exactly as before; verify it with a test.
3. **The inverted pins.**
   - Each pin goes red if the exemption came back. Re-add the term locally and see all 10 go red.
   - Each recorded variant passes.
   - `touch_union`'s "stripped records refuse exactly the union's EE pair" is exact, not loose (`contains`).
4. **The vertex-kiss messages that were kept.** Confirm the vertex sentence in the README still stands, and that those messages make no claim about edges.
5. **Evidence.** Re-run sweep's 1e-12 slow set over the modules the lane left out. Split it into small module filters to avoid the OOM, base vs head, and report built→refused.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-exemption-out-<6 hex>`, never to the PR branch.
- No model names, commit trailers included. No email or personal identifier anywhere.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
