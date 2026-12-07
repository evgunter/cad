# Lane: crossings-one-key — one home for "points an op knows are one share one key"

Read first:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md`;
- `briefs/common.md`;
- the row `work/heldrecords/crossings-at-one-point-take-one-key-three-ways-with-no-shared-home.md`;
- `crates/topo/README.md` tier 3′: "vertices an op knows or decides to be one point share one point key".

The clause is ratified, so the fact itself is not a design question. The row's Direction names the shape of the fix: a mint that lands on a point the op already holds lands on its key.

**Task**: do the row's Direction.
1. **First, settle the row's Unchecked point and write it up.** Do `slit.rs`'s two `split_edge_onto` copies, and its `mev_null` copies, reach `share_points` through a record, or do they stay on two keys at one point? Answer with a test or a probe that shows it on a real slit-lane row, not a reading of the code. If they stay on two keys, that is a tier 3′ defect: pin it red first, then fix it in this lane.
2. Give the fact one home. Suggested shape: `split_edge_onto` (or a sibling) takes the `PointKey` of a point the op already holds, and the new vertex lands on that key. Then:
   - `split_logged` and the slit lane stop minting keys they later fuse away;
   - `insert_crossings` stops calling `Body::share_point` after the fact.
   Each door then only states which point it knows is the same: by structure, by a record, or by a decided Zero. Whatever stays keyed by class in `share_points` (the seam correspondence, the VV records between different input vertices) stays there; say in the PR which and why.
3. Wherever records are still needed downstream (for example `push_vv`, which feeds `record_classes`), keep them truthful. If a record exists only so that `share_points` fuses a key you no longer mint, retire it and show that nothing else reads it.
4. Update `Body::share_point`'s doc, and the README text that names those callers, to match. A clause re-worded because the code moved is not a design change.

If step 2 turns out to need a choice the clause does not settle, for instance about which key wins when two held points meet, stop and report to me before you build it.

**Measure.** Run a hosted `probe.yml` per-test diff, base main vs head, over topo / sweep / editor-core at ε default, 1e-6 and 1e-12, with the slow set on. Split sweep if it hits the 180-minute cap.
- Explain every moved Boolean or split verdict.
- built→refused must be none, or each one explained as more honest and pinned.
- refused→built must each be shown valid, with tier 3′ and a volume or oracle.

Branch: `heldrecords/crossings-one-key` off main.

Open a non-draft PR. Its body holds the clause citation, the answer to the Unchecked point, the list of callers moved, and the measurement table.

The state-sync is the last commit: close the row and append a line to log.md. Wait for `gate ok` to go green, then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message`, and stop.

Review tier: a single FULL review (Opus). The reason: it changes how three doors key vertices.

Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.

Scratch refs go to `heldrecords/crossings-one-key-{base,measure}-*`.

No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

The `heldrecords/glued-meet`, `heldrecords/split-escalation-typed` and `heldrecords/exemption-out` lanes are live.
- glued-meet touches `GluedPairs::build` and the door sites.
- split-escalation-typed touches the split's escalation mapping.
- exemption-out touches `census.rs` `ee_collinear_lane`.
If you touch the same functions, merge main often and say so in your report.
