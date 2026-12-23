# What every ONEROUND implementer brief shares

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding); `work/README.md`; `crates/geom-core/README.md`, "Float rounding"; your item file on `origin/oneround/orchestrator`.

STANDING RULES OF THIS TRACK.
- Nothing at `f64` holds, combines or decides a rounding bound (Ev, PR 8299). No door is added to `geom_core::running`.
- A change that newly refuses a class of bodies comes to me before you push it, with the smallest body that shows it and its size in plain words.
- Where a ratified sentence cannot be turned into an instruction, or the item is wrong about today's tree, stop and tell me. Do not choose.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Open the PR, and do not comment on it. Merge commits only: no rebase, squash or force-push.

VERIFY once, locally or on CI, whichever is faster, as `docs/prompts/implementer-discipline.md` §2 says. Beyond what the gate runs, this track adds two things, because its slow-set reds have reached main unseen:
- The slow set (`--ignore-default-filter`) of each crate that reads a shared function whose behaviour you change.
- Your own rows at 1e-6, the least ε (`.config/least-eps` where the branch has it, 1e-12 where not) and `Interval`, where the change could move them there.

Neither is owed by a change that cannot reach them. Say in the PR body what you ran and on which head. Tell a red of main's from yours by running it on your merge base.

SHAPE. Push interim work to `<branch>-wip`, and the finished branch once. Close the item in the PR (`python3 scripts/work.py set <id> status=closed closed=<date>`). The PR body says what changed, what it moves (with counts), the mutants you planted and what caught each, and every deviation from the item.

BLINDING. NO Co-Authored-By trailer in your commits: this overrides the harness's convention. If one lands in a pushed commit, say so in the PR body and carry on; never rewrite history. Neither the PR body, your report nor any commit names a model.

REPORT to me, the session that created yours, in at most 60 lines each time. One full review follows.
