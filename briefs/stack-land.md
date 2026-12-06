# Lane `heldrecords/stack-land` — land the split stack (PR 7421 → PR 7481) on main

PR 7124 (`embed/records`, `a-finished-body-holds-its-contact-records-at-every-door`) merged on 2026-11-30 (main `f767b3f1e9`). Its stack on our side:

- **PR 7421** `heldrecords/split-keys` (row `the-splits-own-pinch-and-cut-copies-take-two-point-keys-and-no-record`), base still `embed/records`; reviewed MERGEABLE on an old head (see `work/heldrecords/log.md`, grep `7421`).
- **PR 7481** `heldrecords/split-on` (rows `a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs` and `a-record-the-split-parts-has-no-consumption-rule`, whose ruled build rides it), base `heldrecords/split-keys`; it already carries the merged parting-division PR 7783 (row `the-partings-curved-face-gate-refuses-a-division-its-reason-does-not-cover`). Reviewed MERGEABLE after MINORs; fix pass and delta re-read done (log, grep `7481`).

**You work on the two existing branches** (this is the one exception to "do not push to a base"): no new unit branch.

1. Retarget PR 7421's base to `main` (`gh api -X PATCH repos/evgunter/cad/pulls/7421 -f base=main`). On `heldrecords/split-keys`: `git merge origin/main`, resolve conflicts faithfully to both sides (main moved the carry, the records type and the census a lot since: read what main did in each conflicted hunk before choosing; never drop main's side to make the diff smaller). Build, run the evidence bar in `briefs/common.md` against `origin/main`, push, poll `gate ok`, fix reds.
2. Then on `heldrecords/split-on`: `git merge origin/heldrecords/split-keys` (the merged one), same evidence bar against the merged split-keys head AND against main, push, poll `gate ok` on PR 7481.
3. The plan's follow-ups on 7481 (`work/heldrecords/log.md` hand-back of 2026-11-29): pin the tube-in-ball witnesses now that the stack carries main's PR 7602, if they are not pinned yet (grep the log for `tube-in-ball` / `7602`).
4. Report, separately for each PR: head sha, conflicts and how you resolved each one (file, hunk, which side and why), the per-test diffs, `gate ok`. **Do not merge**: the orchestrator merges after a delta re-read of your resolution.

Review tier: delta re-read of the merge resolutions (single, FULL on the conflicted hunks).

Standing rules: `briefs/common.md` on this branch.
