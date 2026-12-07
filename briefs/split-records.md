# Lane: split-records — the split records the touches it makes (three P1 rows)

Read first:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md`;
- `briefs/common.md`;
- `crates/topo/README.md` tier 3′.

The three rows, all P1 because they block `the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime` and the gate row:
- `work/heldrecords/a-splits-curved-pinch-along-a-closed-keel-records-no-edge-edge-pair.md` (M);
- `work/heldrecords/a-split-leaves-an-on-vertex-of-one-run-touching-its-section-face-unrecorded.md` (M);
- `work/heldrecords/the-figure-eight-plate-fixture-touches-itself-along-its-pinch-and-is-finished-with-no-record.md` (E).

Each row names its own Direction. The fact being applied is ratified: a finished body holds a record of every touch it has. So this is not a design question, with one exception: the on-vertex row cites `work/borders/a-split-records-an-on-vertex-only-where-it-leaves-two-runs.md` (`design: true`) for whether a one-run ON verdict is a coincidence at all.
- Do only the case the row calls plain: the one-run ON vertex lies inside the section face, so it is a touch on the result.
- Do not answer the borders question. If doing the plain case forces an answer to it, stop and report to me before building.

**Task**:
1. **The keel.** Record the two closed curved edges a side holds over an operand edge ON the plane, citing that edge's `SplitOn` row, as a slit's arcs are recorded. Read them from the join's `closed` halves on each loop. Pin `keeled_round` at the tip 0 and ±0.6 ε: the side's records pass `validate_pseudomanifold`. Then measure the `CensusUndecidable` that sits beside it, and pin it or file a row for it.
2. **The on-vertex.** Where `splitting::reduce`'s `on_vertices` loop takes the `runs.len() >= 2` arm and the vertex lies inside the side's section face:
   - emit the `SplitOn` row;
   - record a vertex-on-face contact on that side.
   Pin the pit's apex at ε 1e-6, with a `r2_pit_secants`-style fixture, and the union-pinch z ≤ 1 side.
3. **The figure-eight.** Finish the fixture with the records of its pinch (`Built::recording`), or build it through a door that records them. Pin that a census over its split sides passes at every ε.

For each pin, show it goes red with the fix reverted.

**Measure.** Run a hosted `probe.yml` per-test diff, base main vs head, over topo / sweep / editor-core at ε default, 1e-6 and 1e-12, with the slow set on. Split sweep if it hits the 180-minute cap.
- Explain every moved split verdict.
- built→refused must be none, or each one explained as more honest and pinned.
- refused→built must each be shown valid, with tier 3′ and a volume or oracle.

Branch: `heldrecords/split-records` off main.

Open a non-draft PR. Its body holds the clause citation, what each row needed, and the measurement table.

The state-sync is the last commit: close the three rows (or any you could not finish, left open with a dated note) and append a line to log.md. Wait for `gate ok` to go green, then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message`, and stop.

Review tier: a single FULL review (Opus). The reason: it changes which records the split writes.

Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.

Scratch refs go to `heldrecords/split-records-{base,measure}-*`.

No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Live lanes:
- `heldrecords/crossings-one-key` (PR 8734) touches point keys in `splitting/classify.rs` `insert_crossings`, `Body::share_point`, `split_edge_onto` and the Boolean's `slit.rs`.
- `heldrecords/glued-meet` touches `GluedPairs::build`.

If you touch the same functions, merge main often and say so in your report.
