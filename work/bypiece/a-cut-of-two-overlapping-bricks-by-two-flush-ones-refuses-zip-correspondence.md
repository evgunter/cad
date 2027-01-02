---
id: a-cut-of-two-overlapping-bricks-by-two-flush-ones-refuses-zip-correspondence
kind: issue
title: A cut of two overlapping bricks by two flush ones refuses ZipCorrespondence, which the drawn-bricks row does not list
status: open
opened: 2027-01-02
priority: P2
cost: M
---

Drawn by `a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`
(`crates/topo/tests/a_boolean_of_overlapping_solids.rs`) at
`CAD_FUZZ_SEED=0xe9e1efc6b5dedcb4 CAD_FUZZ_EFFORT=1`, red at ε 1e-9 and at the
least ε. Main `e0adbc45957` at 1e-9 refuses the same. The target assembles

- `[2, 3] × [2, 3] × [3, 4]`,
- `[1, 3] × [2, 4] × [1, 4]`, which holds the first;

and the tool

- `[0, 1] × [1, 4] × [3, 4]`,
- `[1, 4] × [1, 4] × [1, 3]`.

The one-run cut refuses `ZipCorrespondence { what: "seam cycles differ in length" }`
(`crates/topo/src/boolean/zip.rs:1041`). The tool takes the second target brick
below z = 3 and only touches the first, so what is left is
`[1, 3] × [2, 4] × [3, 4]` with the first brick inside it. All corners are whole
numbers, so nothing is near the tolerance. No wrong body is served.

`ZipCorrespondence` is a kernel defect's ending and is not in the row's
`FLUSH_REFUSALS`, so the row is red at any seed that reaches this. Not traced, and
which of the four bricks it needs was not measured.

## Done when

The cut builds, or refuses `Pieces` for the two target bricks left overlapping out
of the tool's reach, and the draw is held by a row.
