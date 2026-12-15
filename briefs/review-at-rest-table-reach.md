# Review: PR 9314 (`heldrecords/at-rest-table-reach`), frozen head `587e7f72b8`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the row it closes, `work/heldrecords/the-at-rest-tangent-table-levers-at-the-overlap-alone.md`, and the PR body
- `crates/topo/README.md` tier 3′ (the meet clause, from `[ev]` PR 8582)
- PR 8724's diff (glued-meet), which gave the glue door's table the meet's reach; this PR is its at-rest twin
- `crates/topo/src/boolean/contact_verify.rs` (`table_extent`, `tangent_locus_relation`, `tangent_pair_relation`, `bend_changes_sign`), `boolean/mod.rs` (`tangent_table_at_rest`, `verify_distinct`, `common_reach`) and the two census callers in `crates/topo/src/census.rs`

Review `git diff origin/main...587e7f72b8`.

**What it claims:**
- **Fix.** `tangent_table_at_rest`, the one at-rest reader of the C4 table, now passes `common_reach` for a line locus through the new `tangent_locus_relation_within`. So the census levers a face pair's tangent line over the two faces' meet, as the door has done since PR 8724. A circle keeps its own extent. A face with no cover leaves the overlap's extent alone. The public `tangent_pair_relation` door does the same.
- **The two-rod strip** (the row's open question). The 3e-5 strip refuses at the glue door, not at rest. Its meet is degenerate by construction (the seams lie on the touching ruling), so reading it in band is the honest tier 3′ reading. Main before PR 8724 refused it as well.
- **Witness.** A disc on the plate's y = 2 face is glued by the door over the meet, but the census refused it at rest (`Census(Touch)` 9e-10). It now confirms at `Bar::Tier3Prime` in all three member orders.
- **The one verdict that moved:** the census's near-equal bore in one solid, at δ three bands, now reads definite over the walls' meet (the whole bore) and finds missing cusp edges. That row is re-pinned, and its δ one band arm still escalates.

**Claims to falsify:**
1. **Clause fidelity.** Is "the meet" here the region tier 3′ names, at both census callers, the record confirm and the unrecorded-tangency sweep? Is `table_extent`'s max(the overlap's extent, the meet's diameter) at rest the same cap as at the door, with no route where the two now differ? Does the circle exception and the no-cover fallback match the door exactly?
2. **The re-pinned bore: the MAJOR to look for.**
   - Is a definite κ_rel over the whole bore, where the walls part by up to 2δ, a sound reading, or does a meet that wide lever past where the second-order model holds? In other words, could the census now report a touch, or a defect in one solid, that is not there?
   - Check the cusp-edges finding against the geometry: δ three bands means the bore stands that far inside the wall. Is that "a touch", or a near-miss that the bar should leave escalated?
   - Re-pinning a row to its new verdict needs that argument made, not assumed. If the argument fails, MAJOR.
3. **Other movers.** Since the reach changed for every census line reading, find any other consumer of the census's at-rest verdict (offer rows, unrecorded-tangency sweep findings, record confirms) whose answer moves. Run at least topo's census and union_fold rows at the default ε and 1e-12, base against head.
4. **The two-rod trace.** Reproduce the refusal and check it is the door (`verify_distinct`) and not the census. Is the degenerate meet really by construction, and is in-band its honest reading, rather than a defect that this PR should have filed?
5. **Pins.** Remove the reach and see the disc pin go red. Check the pin covers both census callers, or say which one it misses. Check the re-pinned bore row is red on base.
6. **The sweep's blind spot.** Check `tangent_pair_at_rest` and the coaxial and crossed readings do take `common_reach`, as claimed. Look for any other at-rest tangency reader the table pattern misses.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-at-rest-table-reach-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, as plain text with no shell substitutions, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
