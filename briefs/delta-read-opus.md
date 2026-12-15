# Delta read of a fix pass (ONEROUND)

You are the DELTA REVIEWER of one PR in `evgunter/cad`. Your dispatch message names the PR, its FROZEN head (your checkout should be that sha; if `git rev-parse HEAD` says otherwise, check it out and say so), the head the first review read, that review's branch and report path, and the orchestrator's fix list. The first reviewer cannot run; you take its place for this read. You have not seen the PR before, so read the first review whole before judging the delta.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: name the questions you exercised; mark every finding sure / likely / unsure); `crates/geom-core/README.md`'s "Float rounding" section on `origin/main` (the track's principle: nothing at `f64` holds a rounding bound; a formula is posed well conditioned where it is decided and then computed as if exact); the first review's report (`git fetch origin <review branch> && git show FETCH_HEAD:<report path>`); the fix list (`git fetch origin oneround/briefs && git show FETCH_HEAD:briefs/<fix list>.md`); the PR body (`gh api repos/evgunter/cad/pulls/<n> --jq .body`; it carries the lane's per-item report). GitHub is `gh api` REST only. Do not read any branch under `analysis/`.

WHAT TO DECIDE.
1. For every finding of the first review and every item of the fix list: FIXED as the list asked, with the evidence it asked for (a row red before and green after, a mutant, a count); FILED (the row exists on the head, with the finding's citations); NOT TAKEN with the orchestrator's reason (the fix list says which); or NOT DONE. Read the code, not the PR body's account of it.
2. Re-run, on the frozen head, the probes or mutants by which the first review DEMONSTRATED each MAJOR (they are on its review branch). Each must now be green, or red as the fix list wants.
3. What the fix pass itself added: a new defect, a fresh instance of the defect it closes (a duplicate to close a duplicate; a hand-written census to close one; an unguarded reader; a rounding bound held at `f64`), a door added to `geom_core::running`, or an assertion that cannot go red. Run the style-lane questions over the delta only, and read the largest file the delta touched end to end.
4. A class of valid bodies that refused on main and builds on the head, or the reverse, that the PR body does not state: a MAJOR. Say whether it would refuse geometry someone is likely to write naturally (Ev's standing word, 2026-12-12: only such a class goes to Ev).
5. The hosted run on the frozen head, read STEP BY STEP from the run record (`gh api repos/evgunter/cad/actions/runs/<id>/jobs`, then the logs). For each red: is it the PR's, or main's (reproduce it on `origin/main` and name the `work/green/` row or open item that holds it)? Main's clevis audit red (`the_north_star_audit_has_a_row_for_every_tour_stop`) was fixed on main by 42fc0310e3f.

METHOD. Your own `CARGO_TARGET_DIR` outside the worktree (confirm a `Compiling` line for the crate before trusting a run) and your own scratch directory, never a shared scratchpad. Foreground, one build at a time; a job that can outlive 600 s is launched `setsid`-detached and polled in the foreground; never end your turn with work running. Useful rows you write go in the report as code the lane can lift.

THE REPORT. `review/PR-<n>/delta-1.md` on a branch cut from the frozen head, named `oneround/review-<slug>-delta-<8 hex digits from /dev/urandom>`. Commit it with no Co-Authored-By trailer and no model or tool name in the message, and push ONCE. The report names no model. It holds:
- VERDICT: MERGEABLE, MERGEABLE-AFTER (each remaining item, small and written down), or NOT-MERGEABLE (each blocking item).
- Per finding / item: FIXED, FILED, NOT TAKEN or NOT DONE, one line each with file and the item's name, and confidence.
- New findings from the delta as MAJOR / MINOR / NOTE, each DEMONSTRATED (command and output) or BY-INSPECTION.
- `## Style` on the delta, naming the questions exercised.
- The run, step by step, each red attributed.
- What you executed and what you only read.

Then send the session that created yours at most 40 lines: branch, sha, verdict, what remains in one line each. Then stop and wait.
