---
id: a-census-ratchet-on-a-main-merge-reds-every-count-main-raised
kind: issue
title: A gate's base ratchet compares only with the PR's base, so a merge of main into an integration branch reds every count main raised
status: closed
opened: 2026-12-20
priority: P1
cost: M
refs: [9587, 9689]
branch: vigil/ratchet-carried
pr: 9874
closed: 2026-12-23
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

A count is held to the base's plus what main brought, which is what main
holds above the fork, the commit where the base and the merged main parted.
`scripts/gates/census_ratchet.py` states the rule and its table pins it. The
seven gates that compare with `GATE_BASE` all go through it, by
`gate_ratchet` in `scripts/gates/lib.sh`: five censuses
(`gate_base_census_compare`) and two pin files (`gate_base_pins_compare`).
`gate_selftest_main_merge`, which each of the seven runs, checks the wiring.

`scripts/merged-main.sh` names the merged main and the fork, for `ci.yml`'s
filter job and for a local run. The merged main is HEAD's merge bases with
main, less the base's own ancestors. That is narrower than the `carried` list
the fast-set check takes, which also holds main's tip: a rise main took after
the merge is not in the tree, so excusing it would hide this change's own.
Where the base is main's tip both lists are empty and there is one comparison.

Replayed on three main merges into `embedgate/gate`, no count rises: PR 9689
(base `c4175e1de3`, main `1f6c5958fc`), whose nine files red against the base
alone; PR 9561 (base `10dca666b7`, main `2c4601fa37`), where the branch and
main each raised `crates/topo/src/validate.rs`; and PR 9444 (base
`1d77c0819f`, main `2bc8597ba0`).
