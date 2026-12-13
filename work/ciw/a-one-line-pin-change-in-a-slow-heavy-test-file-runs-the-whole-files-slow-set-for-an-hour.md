---
id: a-one-line-pin-change-in-a-slow-heavy-test-file-runs-the-whole-files-slow-set-for-an-hour
kind: issue
title: A one-line pin change in a slow-heavy test file runs that whole file's slow set on the PR: an hour for one re-pinned pose
status: open
opened: 2026-12-13
priority: P2
cost: M
refs: [9056]
---


Filed by EMBEDCORNER's orchestrator (2026-12-13) from PR 9056's CI (`embedcorner/strip-middle`, run 49041097639 on `2d27a15e6d`).

## Measured

The head re-pinned one pose of one row in `crates/sweep/tests/self_intersection_proves_injectivity.rs`, `the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_as_built_and_placed`. Its `src` change lives in topo.

| job | started | finished | wall |
|---|---|---|---|
| `slow set (the tests this diff adds or edits)` | 23:43:22Z | 00:43:03Z | **59 min 41 s** |
| `test (kernel)` | 23:47:23Z | 00:01:48Z | 14 min 25 s |
| `lint (fmt, clippy, gates)` | 23:44:36Z | 23:58:44Z | 14 min 8 s |

Every other job finished by 00:01Z. `gate ok` waited 41 minutes on the slow-set job alone. The bar is 25 minutes for a diff that touches topo (`memories/orchestration-model.md`, "Friction is a finding").

## The shape

`scripts/slow_set.py`'s `selected` runs every slow test in a file the diff edits. That is right for a test the diff changes. Here, though, it buys the whole file to check one re-pinned assertion: `self_intersection_proves_injectivity.rs` holds most of the 172 rows a hosted probe of it and `shell_cavity_embedded` ran (run 49033265602), and the bracket row alone takes 178 s locally. So the selection's unit is the file, while the change's unit is the test.

This is not `a-pr-whose-diff-edits-the-cylinder-sphere-frame-rows-runs-its-slow-set-step-for-hours`. There, the rows themselves had become slow. Here, each row costs what it did on main; the selection just takes every one of them.

## What would close it

- Take per-row times from the run's junit, to confirm the file accounts for the hour.
- Weigh narrowing `selected` to the tests whose bodies (or the helpers they call) the diff's hunks fall in, with the file-wide run kept for a change to shared helpers or the file's header. Or split the slow-heavy files so that one file is one family.
- Say what a narrower selection could miss: a helper edit that `selected` reads as one test's hunk.
