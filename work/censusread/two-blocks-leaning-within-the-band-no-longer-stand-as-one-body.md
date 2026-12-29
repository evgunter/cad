---
id: two-blocks-leaning-within-the-band-no-longer-stand-as-one-body
kind: issue
title: Since PR 11081 a body of two blocks whose touching sides lean within ε is refused, where it built before
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P0
cost: M
branch: censusread/leaning-seam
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
which is a tie, and a tie rests.

P0: a verb that built this morning refuses, on two blocks side by side.

Near it: `work/honeone/two-leaning-faces-on-tall-blocks-are-two-carriers-to-the-assembly.md`,
of the same blocks, which records no touch of theirs at 20 tall.

## Traced

- **The pose** is the second: 20 tall, leaning 0.9 ε into the first, split
  across. The other four build.
- **The door** is the gate that the split hands each half to, and not the
  assembly's: `SplitFinish(ResultNotAtRest { half: Below })`,
  `CoincidentWedgesOverlap` at (1.5, 1, 10).
- **The record** is the edge pair up the seam. Before PR 11081 the census could
  not decide the blocks' crossings, so the assembly recorded nothing and the
  split had no record to confirm. PR 11081 decided them, by the plane of the
  leaning side (`census::parted_by_a_wall`), so the touch is recorded, as it
  should be, and then confirmed.
- **The reading** is older than PR 11081. `line_wedges` reads the two sides by
  their directions at the edge's length: 0.9 ε in 0.5 is 36 ε over 20. Tall blocks
  whose touch was recorded before it were refused so already, at 0.3 ε.

One more reading was turned by PR 11081, of a body that builds: with the first
block's side a metre longer, so that the second's edge lies in it, the census of
the whole assembly named an overlap (`edge_in_face_sides`, by the same length).

## Mended

The plane of a face that parts the two materials over the whole of their faces,
to within the zero band, now answers for a line touch as it does for two crossed
edges (`crates/topo/src/link/README.md`). An overlap past the zero band is not
answered by it.

What stays is in two rows of HONEONE: the wedge reading itself
(`line-wedges-lever-their-signs-by-the-edges-length`), by which an overlap in
the band is still named a decided one on a tall seam, and by which a boolean on
these blocks still refuses; and the door that records no face pair of theirs
(`two-leaning-faces-on-tall-blocks-are-two-carriers-to-the-assembly`).
