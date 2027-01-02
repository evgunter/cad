---
id: a-wrap-edge-that-meets-no-boundary-reports-an-internal-message-a-file-reaches
kind: issue
title: step-import: a wrap edge's meridian that meets none of its face's boundary reports an `internal:` message, which a damaged file can reach
status: closed
opened: 2026-12-24
priority: P3
cost: E
closed: 2026-12-27
pr: 11932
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

## Closed

The text above moves the sphere 0.01 mm from under its face's circle. The
meridian runs from the pole through the boundary's nearest point, so it misses
the boundary only where that point is off the surface, and not where the
boundary fails to enclose the pole. The refusal now says that the outer bound
does not lie on the face's surface. Pinned on that text, at 0.01 mm and
3.3 mm, and on a cone moved from under its rim, by
`a_cap_whose_rim_is_off_its_surface_refuses_typed`
(`crates/step-import/tests/wrap_tip_review_witnesses.rs`). At 1e-6 the 0.01 mm
offset is refused as undecided.
