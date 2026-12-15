# Lane: mirrored-cross — cut_cylinder's mirrored curve_face cross between the lanes

Read first:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md`;
- `briefs/common.md`;
- the row `work/heldrecords/a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes.md` (P1), in full;
- PR 9322's body and ledger row F55 in `docs/predicate-dimension-audit.md` (with F48 and F54, the precedents for a lane-only route kept off the verdict log);
- #9203's diff (`scalar/one-foot-on-a-carrier`, merge `7e6ff5b634`; first parent `78165e506`).

**Task**: the row's Owed. Find the cause of the four mirrored verdicts at `cut_cylinder` row 2, indices 3180–3183, and fix it where it lies, so that `editor-core` `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents` holds on its pin `["cup"]` again.

1. **Trace first, keyed to the log.** The row's obstacle is the corpus memo's repeated evaluations. Key every reader's output to the verdict log's index (a test-build `k_stats` hook, or evaluate the one document alone with the memo off), so that you know which query and edge the witness's 3180 comes from in each lane.
2. **Bisect within #9203.** The block is absent at `78165e506` and present after the merge. Narrow it to the hunk that brings it in: `topo/src/region.rs`, `geom/src/curves/on_carrier.rs` (`held`, `settle`), `topo/src/replace_face.rs`, `topo/src/validate.rs`, or another.
3. **Settle among the row's three hypotheses**, or name a fourth: (1) the walk reads another query or edge first; (2) the same cross read with its end rule mirrored; (3) a lane-dependent pick (`held`'s `smaller(end.gap, best.gap)`, or `settle`'s `curve_foot_nearer` choose tying on a straddle at Interval).
4. **Fix where the cause lies.**
   - If it is a lane-dependent pick or route, the precedent is a shared decision on the log and the lane-only route off it (F48/F54/F55). A new ledger row argues its escalations per site.
   - If it is a real geometric misreading in one lane (a point on the wrong side of a plane), that is a correctness bug; fix it and pin it on its own.
   - If the cause is a design question (what the walk or the parity contract should be), STOP and report it with the evidence; do not choose.
   - Since #9203 is SCALAR's work, say in the PR body what you changed in its code and why HELDRECORDS took it.
5. **Pins.** The parity row holds on `["cup"]` (or, if another document then stops it, re-pin to that one and file its row). Add a unit row at the cause, red with the fix reverted. Check `editor-core` `the_lanes_record_alike_at_the_nominal_interval::cut_cylinder` (PICKUP's row, PR 9309) and say what it does now.

**Measure.** Run a hosted `probe.yml` per-test diff, base main vs head, over geom, topo, sweep and editor-core at ε default and 1e-12, with the slow set on. Split sweep if it hits the 180-minute cap; sweep's 1e-12 slow set takes its fast set, as in PR 9322.
- Explain every moved Boolean verdict.
- built→refused must be none.

Branch: `heldrecords/mirrored-cross` off main.

Open a non-draft PR. Its body holds the trace (which reader, which index, both lanes), the bisect, the cause, the fix's argument and the measurement table.

The state-sync is the last commit: close the row and append a line to log.md. Wait for `gate ok` to go green (GREEN's known main-reds are acceptable; name them), then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message` in plain text, and stop.

Review tier: a single FULL review.

Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.

Scratch refs go to `heldrecords/mirrored-cross-{base,measure,probe}-*`.

No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.
