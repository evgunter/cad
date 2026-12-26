---
id: a-requirements-masses-over-a-drive-are-summed-by-its-reader
kind: issue
title: How much of a study meets its requirement has no door, so a reader loops assertion_at over the drive's leaves and adds up their masses
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Met by the tour's tolerance cell (`demos/tour/src/tolerance.rs`,
`answers_over_leaves`, `requirement_over_leaves`).

"On what share of the parts does this requirement hold, and on what share is it
proven to fail?" is the question that a tolerance study is run for. The drive
prices what certified and what did not (`MassBudget`), and `stackup` and
`leaf_histogram` read a VALUE over every leaf in one call. For the requirement a
reader writes that loop: `drive::assertion_at` once a leaf, each answer sorted
into holds, fails and unevaluated, and `ParamBox::mass` added up for each. Every
answer is a replay, so over the plate's 103 certified leaves a serial loop is a
large part of the cell's time, and the reader brings the threads too.

A door beside `leaf_histogram` would do: a verdict and an assertion in, and the
three masses out, run on every core as `stackup` runs its leaves.
`leaf_histogram` itself is a serial loop, and would gain the same.
