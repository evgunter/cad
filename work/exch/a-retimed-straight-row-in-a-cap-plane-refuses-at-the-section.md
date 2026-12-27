---
id: a-retimed-straight-row-in-a-cap-plane-refuses-at-the-section
kind: issue
title: a spline wall's re-timed straight boundary row in a cap plane refuses at the plane x wall section's limb 2
status: closed
opened: 2026-11-20
closed: 2026-12-27
pr: 11760
branch: importgate/two-bands
priority: P3
cost: M
---


Found by EXCH unit B's fix pass (PR 7170). The committed M7-8 cube
(`crates/step-import/tests/fixtures/m7-8-cube/m7_8_cube.step`) with its
bowed wall's net transposed (rows for columns, the face's `same_sense`
flipped to `.F.`) and the two straight boundaries' middle controls moved
along their lines to `z = 0.2` (#82 and #88, off the Greville `0.5`):
the straight rims #95 and #101 are now the wall's ROWS in the cap
planes, and the import refuses edge #95 at the plane × wall section,
limb 2 (`7.49e-4` m at a break, "the certificate's own image of the
carrier misses the carrier's foot path there"). The untransposed file
(`tests/fixtures/retimed-rim/side_column.step`) imports, carried on the
wall's column.

On main at `7a5b67afd` the transposed cube imports, so the section no longer
refuses it. The row's question was whether a wall's own boundary row in a cap
plane should be read as that row before the section, as a rational row was. It
is now (`build::cap_row`), so no section is asked for these rims at all, and
the transposed cube is a test (`a_retimed_straight_rim_imports_on_its_wall`).
