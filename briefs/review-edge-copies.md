# Review: PR 9340 (`heldrecords/edge-copies`), frozen head `9239c4e511`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- Ev's approved design: `[ev]` PR 9330's body and diff (merged at ced5d3deec), i.e. `docs/DESIGN.md` `[topology.records]` and `crates/topo/README.md`'s carry paragraph with the copy principle
- the row it closes, `work/cleavetail/the-split-keeps-an-in-plane-edge-it-doubles-at-a-dead-key.md`, the figure-eight row, the gate row `the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime`, the P3 it files (`work/heldrecords/the-booleans-join-logs-edge-copies-its-lineage-does-not-read.md`), and the PR body
- Ev's PR 5967 ruling on the split's coincident-pair records

Review `git diff origin/main...9239c4e511`.

**What it claims:** the join logs edge copies at the mint (`EdgeCopies`), vertex copies move to a minted list (`VertexCopies`), `Kept`/`Substituted` become `Held(Holders)`, the split's lineage states each copied root as held by its copies, the split's pair records are read off the copy rows (retiring `Tree::slit`'s segment-key pairing, `edge_pairs`' `shared_segments` branch and `keel_pairs`), and `Sides::accounted` refuses `CellUnstated` with no carve-outs. The carry is unchanged.

**Claims to falsify:**
1. **Conformance to the ratified text.** Does the code do what PR 9330's README and DESIGN text say, no more and no less? In particular: "once per run of material it bounds there", "states each copy where it mints it", and "held whole by the cells it names". Any divergence the text doesn't license is MAJOR.
2. **Mint completeness.** Is every edge copy the split can make logged at its mint, including the closed-edge ring, a slit, a ring, and the doubled keel? Is `stands_in` right when exactly one chord is dropped, and what happens when two are, or none? Is "a strut is no copy" true against the copy principle? Demonstrate with a mutant that drops a copy row and confirm `accounted` catches it.
3. **The completeness check.** Is `Sides::accounted` sound (no false accept: a side holding an unstated cell passes) and complete (no false refuse on the corpus and the sweep fuzzers)? Is "no carve-outs" true? Run the split's fuzzers and the corpus.
4. **The pair records.** Do the rows-based pair records match the retired point-key ones on every split in the corpus (same pairs, same `SplitOn` citation, same margins)? Did anything that used to be recorded stop being recorded? Is retiring `KeelPartnerAmbiguous` and `CoincidentUnheld` justified, or were those arms reachable?
5. **The fate migration.** Check every writer and reader of `Fate`. Does `Holders`' key order leak into any record or verdict order? Does `with_division` still refuse `Restated` for a held cell? Does the Boolean's `landings` behave identically?
6. **The Boolean's join.** It now logs copies it ignores (filed P3). Is ignoring them safe today, or does it make the completeness of the Boolean's lineage wrong?
7. **Pins and evidence.** Check the new pins go red under the matching revert. Check the figure-eight pin's count change (2→3) is the right count. Check the hosted measurement (MEASUREMENT section, filled when the probes land): no built→refused, no new refusal, movers named.
8. **Territory.** The coupled seams listed in the PR body: is anything owned by another track changed in substance rather than mechanically?

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-edge-copies-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, as plain text with no shell substitutions, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
