---
id: main-red-dual-corpus-loft-prism-census-disagrees-f64-interval
kind: issue
title: m10_di_dual_corpus at_rest_census_verdicts_match_f64_at_interval is red on main: loft_prism's census could not look at Interval and could at f64
status: closed
opened: 2026-12-03
priority: P2
cost: M
refs: [7292]
closed: 2026-12-28
pr: 11976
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
merge. The row is in the slow set, which the PR gate runs only at the default ε (and only when a diff seeds editor-core), never at 1e-6 or 1e-12.

## Bisected (GREEN, 2026-12-05)

**PR 7292 (`scalar/f64-built-data-is-built-at-t`, merge `7257251b8b`)
turned this row red**: its first-parent parent `5121ac7107` passes
(probe run 47584846861) and the merge fails on `loft_prism`'s census,
`left: Some(false)` against `right: Some(true)` (run 47584847414). The
bisect ran between the nightlies on `dc263f8553` (2026-11-23, green)
and `6a680cb845` (2026-11-24, red); its other probes were 47581266540
and 47582110255 green, 47584873776, 47583796145, 47583795736 and
47583795879 red. That PR builds a loft at `Interval` in `T` and no
longer skins the lifted `f64` loft, so `loft_prism`'s `Interval` body
is built differently since then.

**Red at every ε row**: the nightlies on `98189aee34` (run 47483587819,
2026-12-05) fail it at the default ε, at `1e-6` and at `1e-12`, and
the 1e-6 row has been red every night since 2026-11-24.

**Pinned** in `crates/editor-core/tests/m10_di_dual_corpus.rs`
`at_rest_census_verdicts_match_f64_at_interval`: at every ε
`loft_prism`'s check must stop on exactly this disagreement
(`test_utils::pinned_red::row`), and is then not counted as an
`Interval` witness. Every other document is still held to agree. The
pin goes red the day `loft_prism` agrees: take it out then.

**Where to start reading** (from the closed ONECOPY row on this test,
`work/onecopy/the-angle-reads-cleared-two-cross-scalar-census-disagreements-untraced.md`):
"Read `w` at `Polish::closest` first." Which finding the `Interval`
census could not look at has still not been read.

Reproduce:

```
cargo nextest run -p editor-core --ignore-default-filter \
  -E 'test(=m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval)'
```

on main before the pin, or with the pin taken out (any ε row).


**Band (GREEN orchestrator, 2026-12-05):** P2. The census refuses to look at `Interval` where `f64` looks: a loud refusal under interval propagation, which is P2's standing example in `work/README.md`'s Priority, not a wrong answer. The row is pinned on main (PR 8401), so it no longer hides other documents.

## The pin is red on main (2026-12-25)

At `9b37f8498b` and the default ε, `loft_prism`'s at-rest check finds
nothing at `f64` and nothing at `Interval`: the two agree, and the test is
red with "pinned to stop on …, and it passed". The pin can come out once
the `1e-6` and `1e-12` rows are read too, which they were not here. Which
merge made them agree was not looked for. (CENSUSREAD,
`censusread/a-finding-names-its-pair`)

## Closed 2026-12-28 (GREEN, lane C, PR 11976)

`loft_prism`'s census agrees at `Interval` and `f64` since SHELL PR 10798
(`45ca89f55de`), which reads a spline's speed and bend over the stretch in hand:
its first parent `3b6f038bceb` stops as pinned, the merge passes the pin. The
same on main `070f3ba4009` at 1e-9, 1e-6 and 1.37e-12. The pin in
`m10_di_dual_corpus` comes off.
