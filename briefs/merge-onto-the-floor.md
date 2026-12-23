# PRs 9607 and 9599: take the admission floor in now, ahead of its merge

Both PRs are reviewed and accepted. Each waits for PR 9580 (the admission floor), and each conflicts with main. PR 9580 is built and is running its last mutants, with two delta reads to come, so its branch is a good base today: `oneround/ev-admission-floor-wip` at `c11e6f26e8`, which holds main as of `157b0ba029`.

**Do, each in your own PR:**

1. Merge that commit into your branch, then `origin/main` as it stands. Work on a branch of your own with the suffix `-floor` (`oneround/march-state-floor`, `oneround/span-projection-floor`), and leave the PR's branch where it is until PR 9580 is on main, so that the PR's diff stays yours. Merge only; no rebase.
2. Resolve by meaning. Where both sides deleted, take both deletions. Where main reworked what you changed, say what the two together should claim, and write that. A semantic conflict that a clean text merge hides counts too: a caller of what you deleted, a new sibling of what you fixed, a row that main added at a value you moved.
   - **PR 9607**: main has the one image function (`sectarms`), in the same files under `ssi/` and `pair_section/spline_implicit*`. The rows at an admitted ε of 1.4e-12 and 2e-12 move to `geom_core::tolerance::EPS_MIN`, as the floor makes it, and stay red under the `world-coordinates` mutant there. Show that they do.
   - **PR 9599**: main reworked the census's piercings (`census/pierce_*`) and the recourse roster. Any reader there that charged a span the way you removed joins your rule.
3. Verify the merged head once, locally, as `docs/prompts/implementer-discipline.md` §2 says, with the slow tests of the files you touch and the 1e-6 and 1e-12 rows of the crates you touch. Search `work/*/main-red-*` for a red before you build main to compare.
4. Bring the PR body up to date in a file on your branch's side (send me the text or its path; do not patch the PR yet).

**Report**, in at most 25 lines: the head, each conflict that was more than text and what you decided, anything of the floor's that your change now contradicts or makes needless, the runs, and every red by name with its row.

If PR 9580 changes under its reads, I send you what changed. When it is on main you merge main, which should then be small, and push to the PR's branch.

No Co-Authored-By trailer in lane commits. Do not stop between items.
