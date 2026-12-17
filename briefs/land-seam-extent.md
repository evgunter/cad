# Brief: land the extent_of whole-turn guard narrowing (seam row, P2)

The user ruled 2026-12-17 that EMBEDCHART lands this fix in clearance.rs, although the file is EMBEDWALK's.

Row: work/embedchart/two-torus-faces-across-a-seam-in-the-seamed-fat-torus-are-both-unpresented-at-the-seam.md. It's parked, blocked_on EMBEDWALK's row a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced. Read both rows in full, and PR 9533's body and comments.

Branch: embedchart/seam-extent, from origin/main. Open a PR titled "embedchart: <what it makes true>".

## Goal
Land the narrowing you probed in PR 9533: `clearance::extent_of` drops a hull when `wide && wraps`. The probe gave fat bar 253/12 → 265/0, topo lib 4155 green, and EMBEDWALK's notch blocker a_notch_above_the_ball_on_a_torus passing.

## Steps
1. Merge origin/main and re-probe. Confirm the narrowing is sound: say in the PR why a hull of a face that wraps but isn't wide is still a true bound. If it isn't sound in some case, STOP and report.
2. Add a unit witness in clearance.rs's tests that is red before and green after.
3. Mutants, each must go red: restore the `wide` drop; drop the wraps check entirely; any off-by-one in the turn test.
4. Walk the remaining callers of extent_of. Run the tour walk, the eps rows, and the multi-row winding case.
5. Close our seam row in the PR, with a log line in work/embedchart/log.md. Do NOT edit work/embedwalk/. Say in the PR body which EMBEDWALK row this unblocks (the notch blocker), so their orchestrator can close it.

## Constraints
- Run: topo lib nextest --profile ci, the fat bar witness, a_notch_above_the_ball_on_a_torus, clippy -D warnings (topo, geom-core), fmt, work.py lint, certified_endpoint_census. Re-pin with a reason if reads move.
- Build one test binary at a time if memory is tight.
- Report to @parent: the soundness argument, measurements before and after (fat bar, the topo lib door ask-by-ask), mutants, and gate ok on your head. Don't merge; the orchestrator reviews first.
