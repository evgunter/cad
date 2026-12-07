# Review: PR 8661 (`heldrecords/split-postcondition`), frozen head `8ee420d8fc`, base `main` — single FULL review

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- The lane's brief `briefs/split-postcondition.md` (on `origin/heldrecords/briefs`), and the row `work/heldrecords/the-split-checks-no-postcondition-that-each-sides-cells-lie-in-its-half-space.md`.
- `crates/topo/src/boolean/records.rs` `reaches_the_cut` (what leans on the postcondition), and `crates/topo/src/splitting/{reduce,classify,finish}.rs`.

Review `git diff origin/main...8ee420d8fc` and the PR body.

**What it claims:** `finish.rs` `held_in_half_spaces` runs at the end of `split_finish` on both paths, before the side's gate and the carry, and refuses `SplitFinishError::CellOffItsSide`. What it reads:
- vertex: the reduce's verdict, ON or the side's own;
- line edge: covered by its ends (affine);
- curved edge: the mid-parameter offset, decided at the band, which is sound because the reduce split every edge at each curve × plane meeting; only a sign decided across refuses;
- plane / cylinder / cone face: bounded by its edges (affine along each ruling);
- any other face: its reach must clear on the side's side (`reach_clears_on`).

**Claims to falsify:**
1. **Each arm's soundness premise.**
   - Curved edge: is "the reduce split every edge at each curve × plane meeting" true on every path, including a tangent meeting, an edge lying in the plane, and an edge the carve mints after the reduce? If a meeting can be missed, the midpoint sign says nothing about the span.
   - Cylinder / cone face: is the offset really bounded by the face's edges? A cylinder face whose boundary doesn't hold the extreme ruling (a face cut across its axis by a plane not parallel to it) can bulge past its edges toward the plane. Build one.
   - Sphere / torus / NURBS: is the reach a true bound, never sampled?
2. **No false refusal of a right body.** The in-band escalation fix: confirm an in-band reading refuses nothing on any arm. Then hunt for a right body refused: a side whose vertex is ON with no verdict (minted by the carve), a cone apex on the plane, a seam vertex.
3. **It catches what it claims.** The real-pipeline mutant (`flip the first binned shell`: 17 CellOffItsSide, 33 Desync(SideEmpty)). Re-run one variant yourself. Also try a mutant that puts one face on the wrong side while its vertices are all ON.
4. **Cost.** Median 30 µs per split. Look for a pose where the reach arm is expensive (a NURBS face).
5. **Evidence.** The lane's hosted rows are in the PR body. Run the 1e-12 slow set on the split files, and sweep's slow set on split-heavy files, through `probe.yml`. You may push `heldrecords/review-split-postcondition-<6 hex>` as the probe ref.

Own `CARGO_TARGET_DIR` outside the checkout. Foreground rule: never end your turn with background work running; poll in the foreground; launch anything over 600 s `setsid`-detached. Never push to the PR branch. No experiment row; no model names (commit trailers included); no email or personal identifier anywhere.

Report ≤150 lines, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Give:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- each claim;
- findings as MAJOR, MINOR or NOTE, each marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section, sorted sure / likely / unsure, naming the questions exercised;
- the probe rows.
