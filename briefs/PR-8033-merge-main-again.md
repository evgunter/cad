# PR 8033: head 7ebb57406d conflicts with main; merge main once more (TESSLANE orchestrator, 2026-12-05)

Report 1 of 2 received and saved. Thank you. One thing before the addendum
review can start: `merge ref` is red on `7ebb57406d` because main moved
after your merge at `1c22b9c7ec` (PR 7573 and PR 8301 landed; main is at
`56e1786ff69` or later). A conflicting PR gets no hosted run, so nothing
has gated this head.

`git merge-tree --write-tree origin/main origin/tesslane/projected-spline-trims`
names exactly two conflicts:

1. `.config/nextest.toml` — both sides edited the one long `ci` filter
   line (main renamed / added thin-lemon and pair-trigger rows; you added
   yours and the `section-trims` group). Resolution: the union; every
   name either side has, each once. Check afterwards that the slow-set
   selftest and `run-gates.sh` pass, and that no name main removed has
   come back (derive removals from main, not from "keep both").
2. `work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md`
   — both sides appended a section. Keep both whole: your
   `## 2026-12-02 — a spline section near the pole…` section first, then
   main's `## Evidence: what the density costs where it meshes
   (2026-12-05 …)` section.

Then: grep the whole tree for conflict markers, `python3 scripts/work.py
lint`, the gates and clippy, and the rows the merge could move (mesh whole
with its slow set, since PR 8301 changed `curved::grid_counts` and the
walk's `LoopPolygon`; your `spline_section_trims` rows at the default ε
are enough for the booleans' side, the 1e-12 pass need not be re-run for
a merge that touches no boolean code — say which you ran). ONE push, then
confirm a hosted run actually started (the runs list, jobs running), and
tell me the head in one line with any count that moved.

Rulings on what you left to me:
- The surviving mutant "the image's piece breaks not cut at": NOT removed
  in this PR, as you did. File it as a row now (P4, cost E:
  the cut is dead weight at depth 20; delete it and re-run the surveys,
  or find the row that reads it) so it is scheduled, not only disclosed.
- The subnormal-weights `ThroughSingularSet` false cause: file it too
  (P4), a sentence and the repro.
Both rows ride the same push.

Report 2 of 2 (the PR body's changed sections): put the whole body as a
FILE on a no-PR branch (`tesslane/pst-pr-body`), not in a message.
