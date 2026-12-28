---
id: findings-are-joined-flat-on-marks-their-own-text-holds
kind: issue
title: NotFinished and the Python validators join findings on '; ' and ' | ', marks a finding's own text holds
status: open
opened: 2026-12-26
priority: P4
cost: E
---

Found by EXPORT, sweeping for the siblings of
`step-import-joins-rendered-refusals-on-a-mark-they-may-contain`.

## What

Two places write a list of `ValidationError` texts flat, and a finding's
own text holds the mark between them, so a reader cannot tell where one
finding ends:

- `NotFinished::write` (`crates/topo/src/finish.rs`) writes `" | "`
  between a family's findings and `"; "` between families.
- `Body::validator_err` (`crates/pncad-py/src/py/value.rs`, PYDOOR's)
  joins the findings on `"; "`, after stating their count. The findings
  also cross as data (`ValidationError.findings`), so only the sentence
  is unclear.

A finding does hold `"; "`: the solid's sign finding writes `"; and its
volume's enclosure holds zero"` (`crates/topo/src/validate.rs`), and an
ending puts `"; "` before its note (`crates/geom-core/src/predicate.rs`).

## What closing it takes

A structure in which an item cannot be taken for two, and not another
separator. `step-import`'s `listed` (`crates/step-import/src/error.rs`)
writes one: a numbered line per item, with an item's own line breaks
indented past the numbers. If both take it, it wants one home that all
three read, beside `geom_core::prose::List`.
