---
id: main-red-dual-corpus-loft-prism-census-disagrees-f64-interval
kind: issue
title: m10_di_dual_corpus at_rest_census_verdicts_match_f64_at_interval is red on main: loft_prism's census could not look at Interval and could at f64
status: open
opened: 2026-12-03
---



Filed by the `a-pierces-normal-is-read-on-the-value-channel` lane,
2026-12-03, from a slow-set run on `origin/main` at `1feb055ad3`.

## What

`cargo nextest run --ignore-default-filter -p editor-core --test all -E 'test(m10_di_dual_corpus) | test(r2_m10_di_probes)'`
on `origin/main` at `1feb055ad3` (the tree with four `eprintln`-style
probes added and nothing else changed): 15 run, 14 pass, one red.

```
m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval
panicked at crates/editor-core/tests/m10_di_dual_corpus.rs:228:9:
assertion `left == right` failed: loft_prism: the census disagreed
across certifying scalars (f64 None vs Interval None)
  left: Some(false)
 right: Some(true)
```

The at-rest census of the `loft_prism` document holds a could-not-look
finding at `Interval` and none at `f64`.

## Not the same row as

`main-red-dual-corpus-reshaped-rod-census-disagrees-at-1e-12` (closed
2026-11-09): that one was `reshaped_rod`, at ε 1e-12. This run was at
the default tolerance and stops at `loft_prism`, the first document to
disagree; later documents were not reached.

## Not traced

Which finding the `Interval` census could not look at, and since which
merge. The row is in the slow set, which the fast gate does not run.
