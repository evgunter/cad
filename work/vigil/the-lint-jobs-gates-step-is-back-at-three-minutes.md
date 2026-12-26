---
id: the-lint-jobs-gates-step-is-back-at-three-minutes
kind: issue
title: The lint job's gates step is back at three minutes, from one in November
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: vigil/gates-step-1224
closed: 2026-12-24
pr: 10840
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

## What the time is

A profile of each gate (each child process timed, each Python reader under
cProfile) finds few causes, and most gates share them:

- **The Python lexer** (`rust_strip.py`) searches for a token at every
  character. Fifteen gates each lex their files with it, 4 to 8 s for the
  whole tree.
- **The marker walk** (`site_markers.py`) parses every line of the view for
  the few files that hold a site, 3.5 s in each of 20 gates.
- **Loops over characters in Python** to match brackets, in some 15 readers.
- **Joins that copy what they have** (`text += line`), in two gates. One is
  all of `decision-enums-named-once`.
- **Whole-tree views in shell variables**, which bash copies into every
  matcher: 2 to 11 s of system time in seven gates.
- **The test-only mount resolver** starts 460 processes. Four gates run it
  beside the cache's build, and the cache's own check runs it four times.
- **The view cache** lexes the tree once per view, in one process per view.
- **The base's half of a census** runs also where the base holds the same
  files.
- **The order**: `view-cache-agrees` starts near the end and runs on alone.

Each is fixed at its cause: the lexer takes a token at a match, the resolver
places every declaration in one pass, one lexing builds all four cached
views in one process per CPU, a view goes through a file, a scan for a word
opens the files that spell it (`gate_files_spelling`), and the longest gate
and the payload sweep start first. No gate is dropped, moved or narrowed.
The bracket loops that cost little are left
(`gate-readers-walk-brackets-by-hand`).

## Measured

On one 4-core box, the same commit, `scripts/run-gates.sh` plain, two runs a
side in turn, with `GATE_BASE` the commit itself:

| | wall | CPU (user + sys) |
|---|---|---|
| before | 182 s, 173 s | 603 s, 578 s |
| after | 45 s, 53 s | 157 s, 187 s |

With a base 40 Rust files away, where three to five censuses read the base
too: 184 s and 190 s before, 63 s and 60 s after (615 and 634 CPU seconds,
then 230 and 215). Hosted, the step
took 100 s in PR 10840's run of 2026-12-24, against 235 s at the median of 21
lint jobs that afternoon (174 to 325).

What is left, in CPU seconds: `view-cache-agrees` 20 (it reads the tree twice
by design), the cache 13, `bare-rounding-allowlist`
and `loop-boundary-discards` 8 each, then none above 7.

Not done: the base's unchanged files served from the view cache. It is worth
about 12 CPU seconds, 3 of wall, on a pull request that changes Rust, and it
needs a second cache with a proof of its own.

Replayed, the step at 1.1 minutes takes nothing off the median run once the
clippy and rustdoc steps are cut (the test build is longer), and 2.6% off the
runner minutes.
