# Review: PR 8628 (`heldrecords/slit-pinch-records`), frozen head `113081cfe5`, base `main` — single FULL review

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- The lane's brief `briefs/slit-pinch-records.md` (on `origin/heldrecords/briefs`), and the row it works: `git show origin/embedgate/orchestrator:work/heldrecords/the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record.md`.
- PR 5967's decisions 2 and 3; PR 8574's answer (`[topology.tiers]`, the ties rule); `crates/topo/README.md` tier 3 / 3′; `ee_collinear_lane` in `crates/topo/src/census.rs`.
- PR 7481 (`heldrecords/split-on`, head 49afe2ca51), the split's half: how it mints and cites its edge–edge records, and its `ArcOnFace` parting row. It is likely to land first.

Review `git diff origin/main...113081cfe5` and the PR body (its site table).

**What it claims:** `slit.rs` `part_riders` records the straight parting's two coincident edges edge–edge, citing (`consumed`) the records the parting turns into structure: the line's EF record, its ends' VF records, and a joined end's VV record. Where none is held it refuses the new `EdgeInFaceGap::Unbacked`. Every other site that could build a coincident pair already records one, or mints none. The pin `test_support::unrecorded_shared_segments` lists what the exemption passes, and each scene asserts it is empty.

**Claims to falsify:**
1. **Soundness of the citation.** Does citing the EF and end records decide the two edges coincide, at every scalar? A line's residual is affine, so the ends decide it, but only if both ends' ON verdicts are the same pair of carriers. Look for a pose where the cited records hold and the two edges are not one segment: a joined end through a VV record whose vertices are merely near, or an EF record on a face whose carrier differs from the partner's.
2. **The site table is complete.** Independently search `crates/topo/src/boolean/` (and `splitting/` where the Boolean calls it) for every place that leaves two distinct edges on one segment. Name any the table misses. In particular, look for the 19 Boolean rows still red on `embedgate/gate` with `BoundaryMeetsItself` (three_solids ×11, the keel flush/slab/glued/closed rows, the_keel_in_the_floor_refuses, the figure-eight). The lane reads their point witnesses as the point-key pinch row's, unverified. Verify or refute that reading on one or two of them.
3. **`Unbacked` is unreachable in the suites.** Is it reachable by a production pose? If so, is it a true refusal, i.e. the op cannot say the edges coincide?
4. **Choosing not to add a line parting row** (no new DecisionSite; lines cite via `consumed`, where 7481's arcs cite an `ArcOnFace` row). Do the two halves give the census and the gate one shape to read? When PR 7481 lands, can the two `coincident` lists be unified without changing either record? Say what the merge will have to do.
5. **Pins can fail.** Withhold the new record and see the named rows go red. Break `consumed` so it cites one row too few, and see a census or gate refusal.
6. **Evidence.** The lane's hosted rows are in the PR body: default ε ci, slow set, 1e-12, no diff. Spot-check one probe run id. Run sweep's slow set on the touched files only if something looks off.

Own `CARGO_TARGET_DIR` outside the checkout. Foreground rule: never end your turn with background work running; poll in the foreground; launch anything over 600 s `setsid`-detached. Probe commits go to `heldrecords/review-slit-pinch-<6 hex>`, never to the PR branch. No experiment row; no model names (commit trailers included); no email or personal identifier anywhere.

Report ≤150 lines, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. The report gives a verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); each claim; findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION; a `## Style` section with sure/likely/unsure, naming the questions exercised; and the probe rows.
