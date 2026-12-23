---
id: main-red-a-viewer-mate-row-runs-past-the-fast-sets-bar
kind: issue
title: The viewer row rv_the_sense_named_is_one_that_agrees takes 2.2 s against the fast set's 1 s bar, so the closure job is red on every PR that runs it
status: open
opened: 2026-12-23
priority: P2
cost: E
---


## Finding

`one_mate::rv_the_sense_named_is_one_that_agrees`
(`crates/viewer/tests/one_mate.rs`, new with PR 10093) passes, but took
2.176 s alone on a runner at the median speed; the bar for any fast-set
test is 1.0 s. `closure.yml` was red on PR 10064 for this one row and
nothing else (8,958 of 8,958 tests passed;
https://github.com/evgunter/cad/actions/runs/51361659292). That PR
touches only `topo`, so any PR whose closure run reaches `viewer` meets
the same red.

## Owed

The row made faster, or listed as slow in `.config/nextest.toml`.
