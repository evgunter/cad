---
id: a-census-ratchet-on-a-main-merge-reds-every-count-main-raised
kind: issue
title: A gate's base ratchet compares only with the PR's base, so a merge of main into an integration branch reds every count main raised
status: review
opened: 2026-12-20
priority: P1
cost: M
refs: [9587, 9689]
branch: vigil/ratchet-carried
pr: 9874
---

## Finding

The gates that hold a count against a base compare this tree with
`GATE_BASE` only. One example is `scripts/gates/reader-door-catches.sh`,
through `gate_base_census_start` and `gate_base_census_compare` in
`scripts/gates/lib.sh`. `ci.yml:332` sets `GATE_BASE` from the filter
job's `base`, which is the PR's base.

On a PR that merges main into an integration branch, that base is the
branch's tip. The tip lacks main's work, so every count that main
legitimately raised reads as this PR's raise, and the gate goes red.

Witness: PR 9689 merges main into `embedgate/gate`. `reader-door-catches`
reds on every file main raised. Against main as the base, only
`crates/topo/src/validate.rs` rises (11 to 12), from the gate's own
witness check.

This is the same class as the fast-set re-run row that PR 9587 closed.
That fix gave `check-fast-set-times.py --new-since` a `--carried-from`
list (main's tip and HEAD's merge bases with main). A file counts as
raised only if it differs from the base and from every carried ref. The
base ratchets have no such list.

## Fix

`gate_ratchet` in `scripts/gates/lib.sh` holds a count to the base and to
each commit named by `GATE_CARRIED`, the main a change merges into a base
that lacks it. A count is a rise only where it is above all of them, and the
raise is measured from the highest. The seven gates that compare with
`GATE_BASE` all go through it: the five censuses
(`gate_base_census_compare`) and the two pin files
(`gate_base_pins_compare`). `scripts/gates/census_ratchet.py`'s table and
`gate_selftest_main_merge`, which each of the seven runs, pin the rule.

`ci.yml`'s filter job names those commits as `merged_main`: HEAD's merge
bases with main, less the base's own ancestors. That is narrower than the
`carried` list the fast-set check takes, which also holds main's tip. A rise
main took after the merge is not in the tree, so excusing it would hide this
change's own rise. A PR to main has an empty list and one comparison.

Replayed on PR 9689's merge (base `c4175e1de3`, main `1f6c5958fc`), the nine
files `reader-door-catches` reds on clear, and the other gates stay green.

Two answers the rule gives on purpose:

- The branch and main each raised one file: the merged sum is above both and
  reds, since the branch then holds more than main there and its landing on
  main reds by at least as much.
- The branch cleared a site main still has and the merge brings it back: it
  passes, since main already holds that count.
