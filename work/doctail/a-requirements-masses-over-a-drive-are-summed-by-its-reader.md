---
id: a-requirements-masses-over-a-drive-are-summed-by-its-reader
kind: issue
title: How much of a study meets its requirement has no door: a reader loops assertion_at over the drive's leaves and multiplies box_mass by hand
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Met by the tour's tolerance cell (`demos/tour/src/tolerance.rs`,
`answers_over_leaves`, `requirement_over_leaves`, `leaf_mass`).

"On what share of the parts does this requirement hold, and on what share is it
proven to fail?" is the question that a tolerance study is run for. The drive
prices what certified and what did not (`MassBudget`), and `stackup` and
`leaf_histogram` read a value over every leaf in one call, on every core. For
the requirement a reader writes that loop: `drive::assertion_at` once a leaf,
`analysis::box_mass` once an axis with the product taken by hand, and the
threads too. Each answer is a replay, so over the plate's 215 certified leaves a
serial loop is a large part of the cell's time.

A door beside `leaf_histogram` would do: a verdict and an assertion in, and the
masses on which it holds, fails and is unevaluated out, run under the drive's
own `parallel` switch.
