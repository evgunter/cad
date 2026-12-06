# Review: PR 8490 (`heldrecords/census-rows`), frozen head `60584e997f`, base `main` — dual review (reviewer A or B, independent; FULL)

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- The brief the lane worked from: `briefs/census-rows.md` on `origin/heldrecords/briefs`. Its points 1–8 are the orchestrator's ruling. Review against them; do not re-litigate them.
- The row `work/heldrecords/is-a-row-a-joins-census-mints-among-the-values-coincidences.md` (its dated sections).
- `docs/DESIGN.md` and `crates/topo/README.md` `[topology.records]`; `crates/editor-core/ASSEMBLY.md`.

Review `git diff origin/main...60584e997f` and the PR body. Another reviewer reads the same head independently; do not coordinate.

**What it claims:**
- The census numbers rows from 0, and `numbering_from`/`first_row` are gone.
- `ContactRecords::cites_past` is the one range predicate. The Boolean gate refuses a record citing past its op's rows (JoinDesync, via `Held.rows`); the ⊔ gate asserts the same; `OpOut::assert_cites_listed` is loud at the value door.
- A ⊔'s census rows are on its value's `coincidences`. A distribute lists piece rows, then census rows, renumbered via `Citing::Each`. The at-rest gather reads rows off the value. `door_rows` skips CensusAtRest rows in node lists, so they are asked once.
- `Cites::decided` is test-support only.
- PR 8530's nested numbering is re-expressed under the same rule.
- The box-scalar take is traced but not fixed (BOXFINISH's row).

**Claims to falsify:**
1. **Every citation names its row**, at a ⊔, a distribute (`((a⊔b)⊔c) − t`, three deep, a nested piece with an empty census, mixed nesting orders), an n-ary fold, a family door, a placed copy and the product. For each record: `Decided(k)` resolves on the value's `coincidences` to the row that minted it (kind, site, cells). Is no row duplicated or dropped? Is the order the order the records cite?
2. **The range checks are where the ruling put them and can fire.** Mutate a gate to mint `Decided(rows.len())`. Do the kernel gate (tier 1) and the value door each go loud, at the site that made it? Is there a path that returns rows beside records and skips the check: `T::finish` with hand-built records, the scratch door, `respell_through_cuts`, the replay/box paths?
3. **The ordering hazard:** the check sits before `respell_through_cuts`. Is it true that respell never adds, drops or reorders rows? Look for a respell that splits a record across cuts.
4. **Nothing reported twice:** the at-rest check over a ⊔ whose census rows now arrive on the node's list. Compare the `unproven-coincidence` count with main's for the coincidence-door fixtures and a world ⊔ of several resting pairs.
5. **The Python surface:** `Evaluation.coincidences` at a ⊔ node. Stubs match, `ty` passes, and no Python test silently changes meaning.
6. **Evidence:** built→refused is empty and refused→built is the new pins only. Re-take the per-test verdict diff over editor-core and topo (default profile) against the merge base, plus sweep's ci profile. The pins must fail on the merge base, and fail again when the fix is reverted with the pins kept.
7. **Point 7 (box scalars):** is the trace right, and is it really outside this PR's ruling (a taker's minted rows landing off the value's list)? If this PR makes it worse, say so.

Own `CARGO_TARGET_DIR` outside the checkout. Foreground rule: never end your turn with background work running; poll in the foreground; launch anything over 600 s `setsid`-detached. Probe commits go to `heldrecords/review-census-rows-<A|B>-<6 hex>`, never to the PR branch. No experiment row; no model names (commit trailers included); no email or personal identifier anywhere.

Report ≤150 lines, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. The report gives:
- a verdict: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- each claim;
- findings as MAJOR/MINOR/NOTE, each marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section with sure/likely/unsure, naming the questions exercised;
- the probe rows.
