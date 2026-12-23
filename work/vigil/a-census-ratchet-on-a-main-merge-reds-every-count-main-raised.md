---
id: a-census-ratchet-on-a-main-merge-reds-every-count-main-raised
kind: issue
title: A gate's base ratchet compares only with the PR's base, so a merge of main into an integration branch reds every count main raised
status: dispatched
opened: 2026-12-20
priority: P1
cost: M
refs: [9587, 9689]
branch: vigil/ratchet-carried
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

Give `gate_base_census_compare`, or `GATE_BASE`, the same carried refs
that `ci.yml`'s filter already passes to the fast-set check. Then a count
is red only where it is above the base and above each carried ref. Pin
the rule with a selftest on a fixture branch that merges a main commit,
as `merge_selftest` does.

Until then, a main-merge PR carries this red as main's. It reads the
ratchet against main by hand:

```
GATE_BASE=origin/main scripts/gates/reader-door-catches.sh
```

