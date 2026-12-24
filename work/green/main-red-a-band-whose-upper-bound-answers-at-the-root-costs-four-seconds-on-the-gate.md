---
id: main-red-a-band-whose-upper-bound-answers-at-the-root-costs-four-seconds-on-the-gate
kind: issue
title: Main red on the PR gate: m10_5's a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone costs 4.3 s, past the fast set's 1 s bar, since PR 10173
status: open
opened: 2026-12-24
priority: P1
cost: E
---

Seen on PR 10386's gate (CI run 51537466867, `test (app)`, head
`f082a938d3`, main `16d5c19182` merged in). The fast-set duration check
failed it:

```text
editor-core::all m10_5_clearance_interval::a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone costs 4.252 s (fastest alone 5.230 s on a runner at 1.230x the median one; 5.230 s alone, 8.548 s in the parallel pass; bar: any fast-set test: 1.0 s)
```

It is not that PR's: locally (debug profile, run alone) the test takes
18.3 to 19.6 s with main's `geom-core` and the same with the PR's. It
was last edited by `e5539b17dfa`, which main took in PR 10173's merge
`a10af2512ff`. So every PR whose gate selects `editor-core`'s fast set
reds on it.

## Owed

Make it faster, or add
`binary_id(editor-core::all) & test(=m10_5_clearance_interval::a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone)`
to the `ci` filter of `.config/nextest.toml`, as the check says.
