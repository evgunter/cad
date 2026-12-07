# Lane: census-log — a census run at a door neither moves a node's diagnosis nor parts the witness from its replay

Read first:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md`;
- `briefs/common.md`;
- the row `work/heldrecords/a-census-run-at-a-door-moves-a-nodes-verdict-log-diagnoses-and-witness-replay-parity.md`, both its 2026-11-18 and 2026-12-07 sections;
- the gate row `work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`, its 2026-12-07 section on variant (ii).

**Why this matters.** The gate flip (every finish runs `census::census_and_certify`) cannot land while a census run (a) moves editor diagnoses onto census predicates with no recourse words, and (b) parts the f64 witness's verdict vector from the Interval replay's.

**Task**: do the row's Owed, measured under the flip.
1. **Reproduce under the flip.** Base the measurement on variant (ii) from `heldrecords/gate-flip-measure`'s scratch, or the split-3prime-gate measure commit 21401b2af: `AtRestBody::validate` runs the census at every finish. Confirm the 11 rows the row lists move.
2. **Witness–replay parity.** Trace which census decisions part `cut_cylinder`'s witness from its replay (`witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`), and the other interval leaf rows. Then pick the fix:
   - **(a)** log the census's decisions alike at the witness and the replay; or
   - **(b)** hold them off the node's verdict log, as the leaf's finish already does. Cite where.

   If the existing code and README already settle which is right, follow that. If both are plausible and neither is settled, STOP and report to me with the evidence for each. That would be a design fork for Ev.
3. **Recourse words.** Give the census predicates the verdict log can carry (`pm_census_ef_residual`, `pm_census_ee_parallel`, `pm_census_ee_span`, and any others found) their words in the recourse table. If (b) holds them off the log, say which still reach a diagnosis.
4. The fix must hold on main, where no door runs the census yet, and under the flip. Land it on main with pins:
   - the recourse words;
   - the parity, run under a test-only flipped finish if one exists or can be added cheaply. Otherwise give the measurement on the scratch flip.
5. Re-measure the 11 rows under the flip at default and 1e-12, and say which still move and why. The diagnosis rows that move to `Parted` belong to the gate row, not this one; note them there.

**Measure.** Run a hosted `probe.yml` per-test diff, base main vs head (unflipped), over topo / editor-core at default and 1e-12, with the slow set on. Nothing should move on main.

Branch: `heldrecords/census-log` off main.

Open a non-draft PR. Its body holds the choice and its citation, the trace, the recourse words, and both measurement tables (main and flipped).

The state-sync is the last commit: close the row, or leave it open with a dated note if part remains, and append a line to log.md. Wait for `gate ok` to go green, then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message`, and stop.

Review tier: a single FULL review (Opus).

Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.

Scratch refs go to `heldrecords/census-log-{base,measure}-*`.

No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Live lanes:
- glued-meet: the Boolean's door, `common_reach`;
- crossings-one-key: `split_edge_onto`;
- split-records: the split's `finish.rs` and `reduce`;
- lineage-read: the Boolean output stage.

Merge main often.
