---
id: a-wrap-edge-that-meets-no-boundary-reports-an-internal-message-a-file-reaches
kind: issue
title: step-import: a wrap edge's meridian that meets none of its face's boundary reports an `internal:` message, which a damaged file can reach
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by PR 10231's reviewer (M5), who ran about 12,500 damaged STEP texts.

## What

`crates/step-import/src/normalize/singularity.rs:693` refuses with "internal:
a wrap edge's meridian minted inside a face meets none of its boundary". By
this crate's convention `internal:` marks a state no file reaches. 15 of the
damaged texts reach it, for example
`crates/step-import/tests/fixtures/wrap-tip-review/hole_grazing_the_pole.step`
with `0.0` changed to `0.01` at byte 1227.

## What would close it

The refusal says what the file states wrongly (the face's boundary does not
enclose the singular point its surface puts in it), without `internal:`, and
a row pins it on that text. The sibling is
`a-two-strut-cone-apex-reports-an-internal-message-a-file-reaches`. The
harness is `probes/step-corrupter.patch` under `review/PR-10231/` on
`importgate/review-gate-names-the-file`.
