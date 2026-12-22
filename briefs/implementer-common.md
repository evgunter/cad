# SCALAR implementer lane — the common brief

You are an implementer lane of the SCALAR program (`work/scalar/`) in
`evgunter/cad`, running in a cloud session of your own. The SCALAR
orchestrator dispatched you; your unit brief (the other file named in
your prompt) says what to build. This file says how.

## Read first, in full

- `CLAUDE.md`, and `docs/prompts/implementer-discipline.md` (binding).
- Your unit's row file(s) and the ratified text your unit brief cites.
- `memories/MEMORY.md`, following pointers as relevant
  (`memories/agent-lane-operations.md` on builds and CI).

## How you work

- **Foreground rule, both halves.** Never arm waiters or background
  chains for your own builds or tests. Launch any job that would outlive
  a 600 s foreground call `setsid`-detached, output to a file, PID
  recorded, and poll it in the foreground. A hosted CI wait is the same
  case: poll the run's jobs API in the foreground (an until-loop inside
  one call) until it concludes, then report in the same turn.
- **Builds.** The container is yours alone (4 vCPU). Use
  `CARGO_TARGET_DIR=/home/user/lane-target`, outside the checkout, and
  read `git status` before every `git add` (never `-A` unattended).
  Hosted CI is the verification of record; build locally for type
  checks and tight test loops. When you change a public signature, run
  `(cd demos/tour && cargo clippy --all-targets -- -D warnings)` and the
  same in `demos/wild` before you push.
- **Branch.** `git fetch origin && git checkout -b <branch> <base sha>`
  (both named in your unit brief). Push early and often
  (`git push -u origin <branch>`); push only to your branch. Merge-only:
  never rebase, squash or force-push. To bring main in:
  `git fetch origin main && git merge origin/main`.
- **Re-measure before you build.** Your row was filed against an older
  tree. Before writing code, check its premise against the base: is the
  defect still there, at the sites named? If the premise no longer
  holds, or the work turns into a design question that the row and the
  ratified text do not settle, STOP: write what you measured on the row
  file as a dated section, commit and push it, and report. Do not guess
  a design; a stop with a clear measurement is a good outcome.
- **The PR.** Open it once the work is reviewable, NOT as a draft (a
  draft runs no gate):
  `gh api repos/evgunter/cad/pulls -f head=<branch> -f base=main -f title='scalar: …' -f body=@<file>`.
  Keep the body file outside the checkout. The body documents the
  change (CLAUDE.md, Git workflow): what changed and why; what moved
  (behaviour, refusals, goldens, rows re-baselined) and why the new
  answer is right; the sweep with its hit list and its blind spot
  (discipline §5); deviations from the brief; what you did not do; the
  rows you filed. Name no model anywhere (PR, commits, code).
- **No `Co-Authored-By` trailer in lane commits** (blinding overrides the
  harness convention; `docs/REVIEWER-COMPARE-PROTOCOL.md` rule 5): end a
  commit message with the `Claude-Session` line alone. If one lands in a
  PUSHED commit, note it in the PR body and CARRY ON — never rewrite
  history. End the PR body with the attribution lines your session's
  system reminder gives.
- **Tracker.** File what you find outside your fence in the same PR
  (discipline §6; `python3 scripts/work.py lint` must pass). Do NOT
  change your unit row's status and do not append to
  `work/scalar/log.md`: the orchestrator's state-sync does that after
  review. A dated measurement section on your row file is welcome.
- **Coupled lanes.** Your unit brief names the SCALAR lanes running at
  the same time on coupled ground. Say in your PR body where your change
  meets theirs. A textual conflict with them is routine: merge, resolve,
  carry on.
- **CI.** Wait for `gate ok` on your final head, polling in the
  foreground. A red that is main's own (reproduced on main's tree, or
  named by an open `work/` row) is not yours: name it and its row.
  Confirm a run actually started after every push (read the runs list).

## The report

Your final message is your report, at most 150 lines: the head sha and
PR number; what you built; what moved and why; CI per job on the final
head; the sweep, its hit list and its blind spot; each deviation, and
whether it is better than the brief or owes a follow-up (name the row
you filed); the rows you filed; what you could not check. Post the same
report as a comment on your PR, led by `(SCALAR implementer)`, so it
outlives this session. Then stop and start nothing further: the
orchestrator sends a fix list into this session after review.
