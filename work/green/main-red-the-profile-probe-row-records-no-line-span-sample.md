---
id: main-red-the-profile-probe-row-records-no-line-span-sample
kind: issue
title: main red: profile's probe row finds no sample recorded for Gate::LineSpan
status: closed
closed: 2026-12-26
pr: 11320
opened: 2026-12-25
priority: P1
cost: E
---

## Finding

(SMOOTH, met on `smooth/recourses` after it merged main.) `profile`
`scalar_channels_probe::probe_records_margin_distributions_without_changing_decisions`
fails with "no sample recorded for predicate 'profile::Gate::LineSpan'".

**Main has it**: the row fails alike on main at `3d0e66187bb`, run with
`cargo nextest run -p profile --all-features -E 'test(/scalar_channels_probe/)'`.
It was green at `7a17dacb64a`. The row compiles only with the `probe`
feature, so a run without it does not see it. Not bisected.

**Done when** the merge that stopped the sample is named, and either the
reading is recorded again or the row asks for the readings that validation now
makes.

## Closed (GREEN, lane C, PR 11320)

**BOXFINISH PR 11024 moved it** (merge `2101dde5528`, a pair of a sketch's segments is one question,
so walls that draw level certify over a box). First-parent bisect from `7a17dacb64a`: green at the
merge's first parent `8fe06ab9c7d`, red at the merge. Since then `judge_pair` asks a segment and an
arc one question, and its clear certificates screen first, so this fixture no longer reaches
`line_span`. The predicates the row records, printed on both sides: `LineSpan` goes, and
`CircleFootPastSegment` (the segment's span read with its making charged, `line_span`'s margin
plus a rounding charge), `CircleEndClear` and `CircleExtremePastArc` come.

A deliberate move, re-blessed: the row asks for those three in place of `LineSpan`, with PR 11024
named beside them. It passes on the branch with `--all-features`.
