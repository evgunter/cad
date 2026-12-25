# SCALAR review lane — the common brief

You review one pull request of the SCALAR program (`work/scalar/`) in
`evgunter/cad`, at a FROZEN HEAD named in your review brief (the other
file named in your prompt). You run in a cloud session of your own.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: the standing second half of
  every review. Your report names which of its questions you exercised
  and carries its `sure` / `likely` / `unsure` vocabulary on every
  finding.
- The unit's row file and its implementer brief (both named in your
  review brief), the PR body, and the diff at the frozen head
  (`git fetch origin <branch> && git diff <base>...<head>`).
- The ratified text the review brief cites.

## Your job

1. **Falsify the claims** your review brief lists. Each claim is the
   dispatcher's belief about the tree, not a finding: check it, and a
   correction to the brief is a finding in its own right. Reviewers
   correcting the dispatcher is a working lane, not a malfunction.
2. **The style lane**, as `reviewer-style-lane.md` sets it.
3. **Execute, do not only read.** Build the frozen head
   (`CARGO_TARGET_DIR=/home/user/review-target`, outside the checkout; the
   base's worktree gets a directory of its own, since cargo names the
   artifacts of both alike, and one then runs the other's binary)
   and run what bears on the claims: the PR's rows, the suites it moves,
   probes, and mutants (break the change one way at a time and see which
   row goes red; a guarantee whose mutant stays green is unpinned). Run
   real end-to-end bodies where the change reaches them
   (`memories/review-and-dependency-policy.md`). Long jobs: launch
   `setsid`-detached with output to a file and poll in the foreground;
   never arm background waiters, and never end your turn with a job
   running.
4. Work in your own checkout. **Never push to the PR's branch.** A row
   you wrote that the fix pass should keep goes in your report as a
   patch, or on a branch `scalar/review-<unit>-<your label>` that you
   push; commits there carry NO `Co-Authored-By` or `Claude-Session`
   trailer (a blinding rule, `docs/OPUS-FIRST-PROTOCOL.md` rule 5; it overrides the
   attribution reminder).

## Blinding

Do not name yourself, your model, or any other reviewer in your report,
your commits or anything you push. Do NOT post on the PR or anywhere on
GitHub: another reviewer may be reading the same head, and neither may
see the other's work until both are in. Do not read `analysis/` branches.

## The report

Your final message is the report, at most 200 lines:

- **Verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- **Findings**, numbered, each MAJOR / MINOR / NOTE, each DEMONSTRATED
  (a red probe, a mutant gone red or staying green, a compile-fail pin,
  a red CI row, a measured wrong value: say which and how to reproduce)
  or BY-INSPECTION, with `file:line` citations by name.
- **Claims**: each claim of the brief, held / falsified / not settled,
  with the evidence.
- **`## Style`**, separate, per `reviewer-style-lane.md` §3, naming the
  questions exercised.
- **What you executed** (commands, rows, probes, mutants) and what you
  did not.
- **Deviations** the PR discloses or that you found silent, each judged
  better than the brief or owing a scheduled follow-up.

If you have a `send_message` tool, also send the report to the
orchestrator's session named in your prompt. Then stop.
