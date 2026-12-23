---
id: two-step-tests-carry-one-emitter-of-a-blade-over-a-floor
kind: issue
title: Two step-import tests carry one hand-written STEP emitter of a blade over a floor
status: open
opened: 2026-12-23
---

## Finding

`crates/step-import/tests/a_blade_over_a_floor.rs` writes its STEP files
with a hand-made emitter (`W`, `Edge`, `Solid`), copied from
`crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs`
on `embedgate/pinned-two-face-pair`. Neither branch holds the other's
file, so neither could use one copy.

## Fix

Once both have landed on the gate, move the emitter to
`crates/step-import/tests/common` and have both files use it. No body
changes: compare each file's text before and after.
