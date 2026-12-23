# Designer brief: common part (COINCIDE)

You are a designer lane. Read `docs/prompts/designer.md` in full first; it
binds you. Then `docs/prompts/ev-pr.md`, and the sections `[coincidence]`
(the door, the lint, booleans), `[assertions]`, `[intent.*]`,
`[verdicts.consumers]` and `[placement]` of `docs/DESIGN.md`.

- Work from a checkout of your own at `origin/main`. Make it with
  `git -C /home/user/cad worktree add --detach <your private dir>/cad origin/main`,
  under the private directory your dispatch names. Never edit or switch
  branches in `/home/user/cad`. Remove the worktree when you finish.
- Commit and push nothing, and open no PR. Your deliverable is your final
  message: the report `designer.md` §5 describes, at most 150 lines.
- Other designers are weighing the same question. Do not look for their
  work, and do not read `analysis/` branches, `docs/DESIGN-FORK-LOG.md`
  or other lanes' directories.
- Do not name the model you run on anywhere in the report.
- Reading is the main instrument. A cold build here takes about 20 minutes
  and the box is shared, so build only to settle a claim your
  recommendation turns on. If you do, use
  `local-scripts/with-build-slot.sh -- <cargo ...>`, with
  `CARGO_TARGET_DIR` at `<your private dir>/target`, in the foreground or
  `setsid`-detached and polled in the foreground. Delete that target when done.
- The tracker row you are pointed at may hold earlier suggestions for a
  fix. They are one lane's hypotheses, unweighed. The options are yours to
  find.
- The checkout is shallow: check the provenance of a ratified sentence
  with `gh api` on the PRs it cites, where `git log -S` stops at a graft.
