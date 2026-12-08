# Review: PR 8743 (`heldrecords/split-records`), frozen head `4a0de49faa`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the lane's brief, `briefs/split-records.md`, on `origin/heldrecords/briefs`
- the three rows (keel, on-vertex, figure-eight), plus the PR body
- `crates/topo/README.md` tier 3′
- `work/borders/a-split-records-an-on-vertex-only-where-it-leaves-two-runs.md`, which is `design: true` and which this PR must NOT answer

Review `git diff origin/main...4a0de49faa`.

**What it claims:**
- **Keel.** `finish::keel_pairs` reads, from every completed section, a curved operand edge read Lies, closed or open, facing a minted copy on the coincident loop. It records the pair as a slit's Coincident, citing the keel's SplitOn row. The open-arc sibling is found and recorded too.
- **On-vertex.** `ReducedRows::one_run` keeps margin-decided ON vertices that miss the runs≥2 arm. `Sides::on_vertex_contacts` places each against its side's section faces it does not bound. Where it reads In, it emits a SplitOn row and a vertex–face contact. A new typed refusal, `OnVertexUnplaced`, is unreached.
- **engine-leaves:** coincidence.rs names-boolean goes 15→19, cited to the onecopy move row.
- **Figure-eight:** left open, pinned red; it waits on CLEAVETAIL's design row.
- Movers: none.

**Claims to falsify:**
1. **The borders question stays unanswered.** Check that the on-vertex arm records ONLY a one-run ON vertex that lies inside a section face it does not bound, and that it emits no row for a one-run vertex that only places the cut. Build the borderline case: a one-run ON vertex exactly on a section face's boundary (OnEdge or OnVertex). The lane says no fixture reaches it and it is not recorded. Does it then refuse, or ship unrecorded? If it ships unrecorded and is reachable, that is a finding.
2. **Keel pairing is exact.** `keel_pairs` pairs a curved operand edge with "a minted circle facing it". Check, without lowering the bar:
   - Could it pair the wrong edges when a section has two coincident curved loops, for example two keels, or a keel and a ring?
   - Does it require that the two edges actually coincide, a decided Zero over their whole extent? A matching position alone is not enough.
   - Does an open arc's pairing respect the arc's ends?
   Build a two-keel fixture if one is reachable.
3. **Record honesty.** Each new record cites a SplitOn row. Check that the row exists in the side's ledger, and that the record survives the lint's stale-record check. Check that `decided_vertex_on_face` uses the decided margin, not a re-read.
4. **The engine-leaves rise.** 15→19 names-boolean in coincidence.rs. Is it legitimate? Is the helper truly root-level, or does it pull boolean types into the root? Is the cited move row really the one that retires these names?
5. **OnVertexUnplaced.** It is new, typed and unreached. Is it reachable by construction? If it is unreachable, should it be a ClassificationInvariant instead of a user-facing refusal? Check that it is honest per the crate's convention.
6. **Pins.** Revert each fix, keel and on-vertex, and see their pins go red. Check that the figure-eight pinned_red row cites the CLEAVETAIL row correctly.
7. **Evidence.** The sweep slow set at 1e-12 was not run. Run the keel, pit, pinch and split modules locally at 1e-12, base vs head. Report built→refused.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-split-records-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
