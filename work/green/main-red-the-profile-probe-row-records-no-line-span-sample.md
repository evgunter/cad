---
id: main-red-the-profile-probe-row-records-no-line-span-sample
kind: issue
title: main red: profile's probe row finds no sample recorded for Gate::LineSpan
status: open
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
