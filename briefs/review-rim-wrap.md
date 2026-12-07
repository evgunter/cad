# Review: PR 8688 (`heldrecords/rim-wrap`), frozen head `6ab46733e2`, base `main` — single FULL review

Read first:
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md`, IN FULL;
- the lane's brief, `briefs/rim-wrap.md` on `origin/heldrecords/briefs`;
- the rim-wrap row and its dated notes;
- `crates/topo/README.md` on the parting, the slit, and the decision registry.

Review `git diff origin/main...6ab46733e2` and the PR body.

**Gate.** `gate ok` is red only on two pi_seam slow rows that fail identically on main (`work/green/main-red-two-pi-seam-slow-rows-at-the-default-eps.md`, filed on this branch). A separate lane is fixing them on main. Confirm by running both on the merge base, and do not count them against the PR.

**What it claims.** The fix site is `boolean/slit.rs`:
- `pass_into` picks the pass whose corner holds the edge's heading. This is a new decision, `BooleanDecision::RiderPass`, at site `bool_rider_pass`.
- A closed rim joined twice at one vertex fuses at one pass and parts off as a copy at the other.
- `rest_on_boundary` divides the boundary edge at the end's point, re-keying the v-e record as v-v and re-pointing the other vertices resting on that edge.
- Built→refused: none. Refused→built: tube∖bore keel and torus∖keel, with their volumes stated.

**Claims to falsify:**
1. **The decision.** `RiderPass` reads sine and cosine through the lever (no raw curve read). Its margin and band are honest. Find a pose where the heading lies in band between two passes and the decision must escalate: does it escalate typed, or pick silently? Is it registered everywhere a decision must be (registry, offer rows, refusal routes)?
2. **The surgery.** The fuse-then-copy at a twice-passed vertex leaves a valid body (tiers 1, 3 and 3′) with every record keyed to live cells. The "otherwise refuses Shared before any surgery" guard holds. Mutate the guard and see a pin go red.
3. **rest_on_boundary.** Not limited to wrap edges. Does re-keying v-e→v-v and re-pointing other resting vertices keep every record honest? Is there a pose where two ends rest on one boundary edge in an order `parting_order` gets wrong?
4. **The re-pins.** INSIDE's ball∖tube (6 poses → RegionRayExhausted), the sphere keels (Shared → Unread(Curved(RegionRayExhausted))), pi_seam t∖d (EndOnBoundary → PartsTouch), and cone-on-torus (EndOnBoundary → Shared, pinned on the variant only). Each new refusal must be honest and still owned by an open row. Check `pin-cites-an-open-row`.
5. **Evidence.** The editor-core slow set and sweep's slow rows outside the edited files were not run. Run the editor-core slow set (excluding rows over 400 s if needed, and say which were left out) and sweep's slow parting, slit, keel and rim modules, on base `heldrecords/rim-wrap-base` against the head. Report built→refused.

Own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.

Foreground rule: never end your turn with background work running; poll in the foreground; launch anything over 600 s `setsid`-detached.

Probe commits go to `heldrecords/review-rim-wrap-<6 hex>`, never to the PR branch.

No model names (commit trailers included); no email or personal identifier anywhere.

Report in ≤150 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
- each claim;
- findings, each MAJOR/MINOR/NOTE and DEMONSTRATED/BY-INSPECTION;
- a `## Style` section with sure/likely/unsure;
- the probe rows.
