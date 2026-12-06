# Lane `heldrecords/slit-pinch-records` — the Boolean's slit and pinch lanes write the edge–edge record

Row: `work/heldrecords/the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record.md` (P0, M), filed by the EMBEDGATE orchestrator on branch `embedgate/orchestrator` (`git show origin/embedgate/orchestrator:work/heldrecords/the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record.md`); it reaches main with EMBEDGATE's next tracker PR. Ev agreed to it on PR 8574 (2026-12-06 17:53Z). Read the row, PR 8574's answer (`[topology.tiers]`, the ties rule: the at-rest gate infers no tie; the door that makes a meeting says so), and PR 5967's decisions 2 and 3.

Branch `heldrecords/slit-pinch-records` off `origin/main`; PR base `main`.

Owed:
1. Where the Boolean's slit, keel and pinch lanes build two distinct coincident edges sharing their end vertices (`crates/topo/src/boolean/slit.rs`, the pinch/slit sites in `join.rs`, and wherever else `gate` builds one: find them all, and list them in the PR body with file:line), write the edge–edge contact record PR 5967 decision 2 owes, straight and curved alike. Mint it the way the split does on PR 7481 (`heldrecords/split-on`, still open: read how it mints its `SplitOn`/edge rows and follow the same record shape and consumption rule, so the two halves agree; do not merge that branch in).
2. Do NOT remove the census's shared-bounds exemption (`ee_collinear_lane`, `crates/topo/src/census.rs`) in this PR. It comes out once both halves are on main (HELDRECORDS step 3), as its own change. Instead, add a pin that each Boolean slit/keel/pinch scene carries its record and that tier 3′ would pass it without the exemption (e.g. a test that runs the census lane with the exemption bypassed, if that is readable without new API; otherwise say how you pinned it).
3. Evidence: the bar in `briefs/common.md` against `origin/main`. Also run the tests the row names on `embedgate/gate` merged with your branch (a throwaway local merge, never pushed) and report how many of the 84 go green, split into the Boolean's and the split's (the split's stay red until PR 7481 lands).
4. Report: head sha, the sites, the per-test diff, `gate ok`, the embedgate/gate count. Do not merge.

Review tier: single FULL review (Opus).

Standing rules: `briefs/common.md` on this branch.
