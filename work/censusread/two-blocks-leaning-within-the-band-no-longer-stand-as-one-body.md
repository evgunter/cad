---
id: two-blocks-leaning-within-the-band-no-longer-stand-as-one-body
kind: issue
title: Since PR 11081 a body of two blocks whose touching sides lean within ε is refused, where it built before
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P0
cost: M
branch: honeone/wedge-lever
---

Found by BORDERS on main's slow set, and reproduced here.

`editor-core::all emit_crossing_sense_at_a_tie::a_long_edge_over_a_seam_within_the_band_is_named_as_over_a_flush_one`
passes at PR 11081's parent (3ac759d1da6, probe run 52590882538) and fails at
its merge (d0ce4af3fa6, run 52590856800): `Poisoned`, through an operand, so the
body of the two blocks is refused before the tool is read. The row was not in
the slow set of 11081's own hosted runs.

The scene: two blocks side by side, assembled, and split across; their touching
sides 0.5 wide, the second's leaning up to 0.9 ε into the first at its far end or
away from it; 0.5 or 20 tall. The two solids overlap by less than ε everywhere,
which is a tie, and a tie rests. Which of the row's five poses it is, which door
refuses and by which reading is not traced. PR 11081 made a recorded meeting be
read for its sides, so a reading at one of the seam's records is the likely place.

P0: a verb that built this morning refuses, on two blocks side by side.

Near it: `work/honeone/two-leaning-faces-on-tall-blocks-are-two-carriers-to-the-assembly.md`,
of the same blocks, which records no touch of theirs at 20 tall.

## Closed

The reading was the material wedges at the seam, which weighed the lean over
the blocks' height: 0.9 ε over 0.5 is 36 ε over 20. They now weigh it over how
far the faces run (`census::sheet_reach`), so the split across the 20 tall
blocks builds, and the test is green at 1e-9.
