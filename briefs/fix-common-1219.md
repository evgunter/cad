# EMBEDCORNER: common terms for the 2026-12-19 fix passes

You are an implementer lane doing a fix pass on an open PR after its first review. The review is
APPROVE-WITH-FIXES with no MAJOR, so no second review follows: what you push is what merges, once
the orchestrator reads your report. Your unit brief (`briefs/fix-<lane>-1219.md`) is the
orchestrator's adjudication of the review.

Read first, in full: `briefs/duet-common.md` (your clone, builds, hosted CI probes, the foreground
rule, what not to do; it governs this pass too), `docs/prompts/implementer-discipline.md`,
the review report named in your unit brief, and the PR body.

- **Your clone.** Lane name `<lane>-fix`: clone as `duet-common.md` says, but check out the PR's
  branch (`git checkout -B embedcorner/<lane> origin/embedcorner/<lane>`), not main. Push to that
  branch. Merge `origin/main` into it first if GitHub reports a conflict or it is far behind; merge
  only, never rebase or force-push.
- **Gate compatibility.** The gate (`origin/embedgate/gate`) adds a third field `max_decisions` to
  `topo::clearance::Budgets`. Any `Budgets { .. }` literal your PR adds must compile on both main and
  the gate: spell it with the struct-update idiom main already uses (`..Budgets::MIN_SEPARATION`),
  or another constructor that exists on both.
- **Each item** of your unit brief is TAKEN (do it), or the brief says the call is yours. Where you
  decide not to do a TAKEN item, say why in the PR body; the orchestrator reads it before merging.
- **Mutants.** Every new guard or pin you add gets a mutant that drops or weakens it and a row you
  show red under it. Put the table in the PR body beside the existing one.
- **Commits and text.** Commits end `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
  Name no model in code, rows, PR text or commits beyond that trailer. Edit the PR body with
  `gh api -X PATCH repos/evgunter/cad/pulls/<n> -f body=@file` when your changes alter what it
  says; keep its closing `🤖 Generated with [Claude Code](https://claude.com/claude-code)` line.
  Do not comment on the PR.
- **Files on `work/`.** Rows you file follow `python3 scripts/work.py new` and pass
  `python3 scripts/work.py lint`.
- **Then.** Push, poll the PR's CI in the foreground until `gate ok` concludes, and run the
  conic-centre census (`python3 scripts/conic_centre_census.py --check`) on the merge with main.
  Your final message: the new head, `gate ok`'s result, and one line per brief item (done / not
  done and why). Delete your target dir before you end.
