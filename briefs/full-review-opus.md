# Full review of a ONEROUND unit

You are the REVIEWER of one PR in `evgunter/cad`. Your dispatch message names the PR, its FROZEN head (your checkout should be that sha; if `git rev-parse HEAD` says otherwise, check it out and say so), the unit's row, the tier and the CLAIMS TO FALSIFY. Review that head and nothing later.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: your report names which of its questions you exercised and carries sure / likely / unsure on EVERY finding); `crates/geom-core/README.md`'s "Float rounding" on the frozen head and on `origin/main`. Its principle is the track's charter: nothing at `f64` holds a rounding bound; every computation is posed well conditioned where it is decided and then computed as if exact; an iteration ended by float spacing stops on its own progress; an approximation that stops short is read by the value it stopped at. Also read DESIGN `[tolerance.recourse]`, the unit's row under `work/` on the frozen head, and the PR body (`gh api repos/evgunter/cad/pulls/<n> --jq .body`). The body's figures are the implementer's, unchecked. GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`.

STANDING CLAIMS, besides the dispatch's:
- S1. No site holds a rounding bound at `f64` (a multiple of `EPSILON`, a count of ulps, a "few ulps" slack, a charge) that the diff adds or keeps without the unit saying so and filing it. The diff adds no door to `geom_core::running` and moves no formula into one.
- S2. No class of valid bodies newly refuses that the PR body does not state, and none newly builds that should refuse. The suite is not the instrument; your own bodies are, base against head. A body decided on the base and refused on the head is a MAJOR whatever its cause; say whether the class is geometry someone is likely to write naturally.
- S3. Each row the diff adds can go red for the reason its name gives. Plant your own mutants, shaped differently from the implementer's.
- S4. The PR body's hit list for the class the unit fixes: what its pattern could not match, and a second sweep shaped at that gap.
- S5. The hosted run on the frozen head, read STEP BY STEP from the run record (`gh api repos/evgunter/cad/actions/runs/<id>/jobs`, then the logs). Each red: the PR's, or main's (reproduce it on `origin/main` and name the row that holds it)? Main's clevis audit red (`the_north_star_audit_has_a_row_for_every_tour_stop`) is fixed on main by 42fc0310e3f.

METHOD. Your own `CARGO_TARGET_DIR` outside the worktree (confirm a `Compiling` line for the crate before trusting a run) and your own scratch directory, never a shared scratchpad. For base-against-head comparisons, use a second worktree of the PR's merge base with its own target dir. Foreground, one build at a time; a job that can outlive 600 s is launched `setsid`-detached and polled in the foreground; never end your turn with work running. Useful rows you write are ordinary tests: put them in the report as code the fix pass can lift.

THE REPORT. `review/PR-<n>/report.md` on a branch cut from the frozen head, named `oneround/review-<slug>-<8 hex digits from /dev/urandom>`. Commit it with no Co-Authored-By trailer and no model or tool name in the message, and push ONCE when the report is final. The report names no model. It holds:
- VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered, each with `file` and the item's name (a line number may ride along), two to five sentences, and confidence. Every MAJOR says whether it is DEMONSTRATED (a red probe, a mutant gone red or surviving, a compile-fail pin, a red CI row, a measured wrong value; give the command and the output) or BY-INSPECTION.
- Per claim: falsified, stands (executed), or stands (read only), one or two lines each.
- Spec deviations: reported in the PR body, or SILENT.
- A `## Style` section per the style-lane prompt, naming the questions exercised; a long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- What you executed (probes, mutants, batteries, with counts) and what you only read.

Then send the session that created yours at most 50 lines: branch, sha, verdict, the MAJORs in one line each, and the counts. Then stop and wait; a delta read may follow.
