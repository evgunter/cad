# EMBEDCORNER — common terms for fix passes, 2026-12-26 sitting

You are a fix pass: an implementer lane that takes the adjudicated findings of a unit's review(s) and lands them
on the unit's own branch. `briefs/duet-common-1226.md` binds you in full (clone, target dir, build slot, CI mode,
blinding, mechanics, what you must not do), with these differences:

- **Your clone** checks out the unit's existing branch, not a new one:
  `git fetch -q origin && git checkout -b embedcorner/<lane> origin/embedcorner/<lane>`; clone directory and target
  dir are named `<lane>-fix`. Merge `origin/main` in first (a merge commit, never a rebase) and resolve any conflict.
- **Read** the review report(s) your unit brief names, whole, and the PR body.
- **Take every finding your brief lists as TAKEN**, in the way the brief says where it says; a finding the brief
  lists as ARGUED DOWN you leave, and say so in the PR body. If a finding turns out wrong when you try it, do not
  force it: say what you found.
- **Each new guard row reds under its mutant**: add the mutant to the PR body's table.
- **Update the PR body** (PATCH via `gh api --input`) so it is true of the new head: the fix list, the corrected
  claims, the mutant table. Keep it draft; the orchestrator marks it ready.
- **Report** (≤100 lines): the new head sha; each finding and what you did (with the row or mutant that pins it);
  anything you could not do and why; how you verified; build/slot/CI times.
