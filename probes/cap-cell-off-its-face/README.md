# A cell just off its face, read `Undecided` at the depth floor

Measurement only, not to land. For the unit that reads `cell_region` on the
cell's rectangle and not on its ball.

**The body.** Two unit rods square to each other, A's cap `δ = 1.483e-4` off
B's axis, both re-posed; their union. The scratch test is
`bisector_nodes::scratch_the_reposed_cap_whose_cell_lies_off_its_face`, and the
one it is cut from is
`a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it`. The direct
pose builds.

    Uncertified { a: 4v3, b: 9v3, shared: Edge(15v3), arm: Departure }

**The trace** (`trace.txt`) is of the pair the walk ends on, at its depth floor.
It was taken on the gate's tip `be8ea023f5` with PR 10363, PR 10402, PR 10175
and one more `arc_pencil` call merged in. The untouched tip gives the same
refusal, with the same faces and edge; its cell was not traced.

- 4v3's cell is `u [5.883032038, 5.883035034]`, 3.0e-6 wide. Its edge 22v1 is
  the ruling `u = 5.883036983`, with the face at greater `u`. So the cell ends
  1.95e-6 short of the face and holds no point of it.
- `cell_region` answers `Undecided` for that cell. Cut 2 by 2, 4 by 4 and 8 by
  8, every part is `Outside`. That its ball reaching the edge is the reason is
  read off the code and those answers, not traced inside `cell_region`.
- 9v3's cell lies on its short arc 12v1 (`v = 0`). The two walls are about 6 ε
  apart there and 11 ε at the most, so distance does not part them.
- `present_chart` answers `Local` for 4v3's cell: the cell is past the line, and
  `vacuous` reads a line only where it touches the cell to a rounding.
