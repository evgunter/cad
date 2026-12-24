---
id: main-red-a-renamed-range-row-leaves-a-stale-slow-entry-and-runs-four-seconds-in-the-fast-set
kind: issue
title: Main red on the PR gate since PR 10309: a renamed a_range_stated row leaves its slow-set entry matching nothing, and runs 4.1 s in the fast set
status: open
opened: 2026-12-24
priority: P1
cost: C
---

Seen on PR 10386's gate (CI run 51556029809, `test (app)`, head
`4a7f1caa7b`), which does not touch the file. Two errors:

```text
editor-core::all a_range_stated_is_a_range_that_builds::a_refusals_search_blends_at_most_the_stated_number_of_edges costs 4.113 s (fastest alone 4.586 s on a runner at 1.115x the median one; ... bar: any fast-set test: 1.0 s)
slow-set entry matches no test: editor-core::all: a_range_stated_is_a_range_that_builds::a_refusal_builds_at_most_the_stated_number_of_sizes
```

PR 10309 (`ux/blend-size`, merge `82bf63527e`, commit `6c867981c9`)
renamed `a_refusal_builds_at_most_the_stated_number_of_sizes` to
`a_refusals_search_blends_at_most_the_stated_number_of_edges`
(`crates/editor-core/tests/a_range_stated_is_a_range_that_builds.rs`).
The `ci` filter of `.config/nextest.toml` still names the old test, so the
new one runs in the fast set. Every PR whose gate selects `editor-core`'s
fast set reds on it.

## Owed

Rename the entry in `.config/nextest.toml`, its filter and its timing
comment, to the new test name.
