---
id: the-lint-jobs-gates-step-is-back-at-three-minutes
kind: issue
title: The lint job's gates step is back at three minutes, from one in November
status: open
opened: 2026-12-23
priority: P2
cost: M
---

PR 7439 took `gates (scripts/gates)` from about seven minutes to 1:06
(`work/ciw/the-lint-jobs-gates-step-scans-the-tree-64-times-for-5-to-11-minutes-on-every-pr`).
It is at 3.2 minutes at the median again (p90 4.5; 414 lint jobs, 2026-12-19 to
12-23), up from 2.95 to 3.3 within those four days. A pull request that changes
only prose waits for this step and nothing else.

## Where it goes (15 lint logs, medians)

- The gates' own times add up to 639 seconds over four at a time. The longest:
  `cover-kind-match` 47, `loop-boundary-discards` 40, `view-cache-agrees` 36,
  `bare-rounding-allowlist` 33, `reader-door-catches` 27, `from-computed-sites`
  27, `lever-doors` 23.
- 14 seconds build the view cache before any gate starts, and
  `payload-rung-sweep.py` runs alone for 10 after the last one ends.
- Seven gates compare with the merge base, 126 seconds together. Each extracts
  the base's files and lexes them again (`gate_base_tree` in
  `scripts/gates/lib.sh`); the view cache answers for the head's tree only.
  Most of the base's files are the head's, byte for byte.

## Levers

- The payload sweep beside the gates: about 10 seconds, one line.
- Serve the base's unchanged files from the view cache: at most about 60 CPU
  seconds, so 15 of wall.
- The per-gate costs of the first five, not profiled. The step reaches the one
  minute it had only with these.

Replayed, the step at 1.1 minutes takes nothing off the median run once the
clippy and rustdoc steps are cut (the test build is longer), and 2.6% off the
runner minutes.
