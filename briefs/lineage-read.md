# Lane: lineage-read — the parting's read-back follows every stage's mints

Read first:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md`;
- `briefs/common.md`;
- the row `work/heldrecords/the-partings-read-back-leaves-a-lineage-it-does-not-follow.md`;
- PR 8687's body (spell-parting), plus its two review reports as quoted in the row.

This is not a design question: the row's Owed names the outcome.

**Task**: do the row's Owed.
1. **First, inventory.** List every stage between the clone and the parting's read-back that mints a key on an input cell:
   - re-descriptions;
   - `finish_output`'s joins and merges;
   - the zip's own keys outside the ledger's `Incidence`;
   - anything else you find.
   For each, say whether `output_input_end` / `part_riders` follows it today. Try to build a witness that reaches `EdgeInFaceGap::LineageUnread` through a missed stage; a real fixture is better than a hand-built body.
2. **Make `LineageUnread` unreachable by construction.** Preferred: each stage hands its lineage to one read-back. For instance, the read-back reads the output stage's `Descendants::cells` substitutions as the forward map's inverse, rather than re-deriving them stage by stage.
   - If a missed stage is real, pin its witness beside the fix: it builds, or refuses honestly, where it refused `LineageUnread`.
   - If you reach unreachability by construction, retire `LineageUnread` and `join_input_edge`'s matching drop. Otherwise keep it as a typed defect, and say in the PR why it stays.
3. Keep the parting's rows keyed exactly as PR 8687 keys them today. Pin that the keys do not change on the existing spell-parting rows.

**Measure.** Run a hosted `probe.yml` per-test diff, base main vs head, over topo / sweep / editor-core at ε default and 1e-12, with the slow set on. Split sweep if it hits the 180-minute cap.
- Explain every moved Boolean verdict.
- built→refused must be none.

Branch: `heldrecords/lineage-read` off main.

Open a non-draft PR. Its body holds the stage inventory, the witness (or the argument that none exists), and the measurement table.

The state-sync is the last commit: close the row and append a line to log.md. Wait for `gate ok` to go green, then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message`, and stop.

Review tier: a single FULL review (Opus).

Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.

Scratch refs go to `heldrecords/lineage-read-{base,measure}-*`.

No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Live lanes:
- `heldrecords/crossings-one-key` (PR 8734) touches `boolean/slit.rs` around `split_edge_onto` and the Boolean's `share_points` / `split_logged`.
- `heldrecords/glued-meet` touches `GluedPairs::build`.
- `heldrecords/split-records` touches the split's `finish.rs` and `reduce`.

Merge main often, and coordinate with crossings-one-key through me if you both need `slit.rs`.
