---
id: a-glue-carries-a-shared-rows-image-in-the-retired-records-chart
kind: issue
title: A glue carries a shared row's image in the retired record's chart, and refuses
status: open
opened: 2026-12-24
---

Found by a review of canal's unit
[a-fitted-bands-contact-is-read-from-its-description](../canal/a-fitted-bands-contact-is-read-from-its-description.md).
That unit did not cause it.

A shared row holds its image on each of its two walls (`SharedRow`,
`crates/geom-brep/src/description.rs`). Where a union puts two faces on one
record and the retired one is a wall of such a row, `recharted_onto`
(`crates/topo/src/attach.rs`) re-keys the row and leaves its image as it was,
which is a curve of the retired record's chart. `carried_spec` in the same
file drops an image that the re-chart leaves stale only for a `Chart`
description. So the row is certified in the kept record's chart by an image of
the other one, fails, and the union refuses with
`OneRecordUncertified`: a kernel defect by its own words, on valid input.

**Bodies.** A `D` (the loop `(-.5, -.5)`, `(.5, -.5)`, `(.5, .5)`,
`(-.5, .5)`, its last side a bulge of 1) swept by `path_sweep` along a line of
2, a turn of a quarter about the line `x = 3`, and a line of 2. Its smooth
joints are shared rows. Joined to any of these four, with the block as the
first operand, so that the block's record is kept:

- the block `[5, 6] × [-.5, .5] × [4.5, 5]`, flush past the end;
- the block `[0, .5] × [-.5, .5] × [-1, 0]`, flush before the start;
- more of the round wall alone, extruded from `z = -1` up to the start;
- the same, extruded from `z = 0` down.

With the swept body first the union passes, since its own record is kept.

**What is needed.** The image restated in the kept record's chart, where the
two charts of one surface differ by a map the kernel has, or derived again
from the edge's carrier there. A row for each body, both ways round.
