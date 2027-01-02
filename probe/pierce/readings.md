# The pierce's corners, read whole beside the build

On c5f59104765, at ε = 1e-9, opt-level 1. `vtxfac::read_vertex_on_face` carried an
instrument that changed no answer: for each corner it read `Star::undivided` and
`corner_pass::sides_passed`, with the edges' sides as the build gives them and the corner's
`seam` as the lever, and folded the result as the pierce does.

- `rows.tsv`: the 74 rows of the three lists at 08f78639c9c, one a line. A row that is gone
  has no counts. "No pierce" is a zero in the fourth column.
- `corners.tsv`: every divided corner of the whole run, by its reading. Sides: `O` out, `I`
  in, `0` in the plane. "Tied" is in the plane at first order, and the side then is the
  one read one order down. What the undivided corner passes leaves out a side that the
  edge beside it is on; `!` is an answer it does not have.

The run: `topo` 6 699 unit rows, `sweep` 3 366 and `editor-core` 3 418 of the default sets, and
351 of `sweep`'s slow rows. Three rows of these went red only for sharing one process.
