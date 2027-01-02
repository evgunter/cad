---
id: a-divided-face-or-edge-leaves-its-name-on-one-piece
kind: issue
title: A selected face or edge that is divided can stay on one piece in silence, since a name does not say that what it cites is shared
status: open
opened: 2026-12-25
priority: P1
cost: H
refs: [a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part, a-seam-along-a-merged-wall-that-is-divided-keeps-its-name-on-one-piece, borders-and-keeps-spell-a-lone-piece-bare, a-union-seam-cut-to-one-piece-keeps-its-bare-name, two-pieces-one-curved-face-divides-tie-though-a-members-own-wall-tells-them-apart]
---


**A silent wrong answer, on main.** Found by the reviews of PR 10961, and
weighed by three designers (`docs/DESIGN-FORK-LOG.md`; their reports are on
`analysis/design-fork/pieces-of-one-thing`).

**The cause.** Pieces are told apart by the set of things that each name
cites. The emitters see two pieces only where their sets are *equal*. Where
one set holds the other, the piece with the larger set keeps the name that the
whole had, and a selection of the whole goes to it without a word. The rule
that cures it is in the names README, N2 ("What a name cites bare").

**Shapes that were run:**

- *A face piece's wall.* A plate 12 x 4; an L-shaped slot, one tool, cuts off
  the land x 0..4, y 0..2, which is selected; a notch x 1..2, y -1..2.2 made
  before the slot. The selection resolves to x 2..4.
- *A seam.* Two box tools whose left walls lie in the plane x = 7 cut a plate
  12 x 4 x 0.5 with a round hole at (3, 3): the first for y 0..1, the second
  for y 0..4. The top edge at x = 7 is selected, and the hole's tool is slid
  to (7, 3). The selection resolves to y 0..2.8. Its row, with both
  trees' answers, is
  `a-seam-along-a-merged-wall-that-is-divided-keeps-its-name-on-one-piece`.
- *A face piece along one straight wall that two coplanar cuts made part of.*
  So two walls are not needed. This and the first shape, with both trees'
  answers, are in
  `a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part`.

Since PR 10961 a cut that is *inserted* upstream does what one moved by a value
did before: it used to rename the parent, so that the selection refused. The
cure closes both of those rows with this one.

**Three more, run on main `8f7041e281d` on 2026-12-29.** They had only been
read in the code. Lengths are in metres, a box is `x × y × z`, and each edit
moves one body by its values and renames nothing. The selection resolves, in
silence, to the part in bold.

- *A set of flush edges.* The union of `0..4 × 0..4 × 0..1`,
  `4..8 × 0..4 × 0..1` and `5..6 × 1..3 × 0.5..2`. The user picks the front top
  edge, `y = 0, z = 1`, `x` in `0..8`, which is named for the set of the first
  two boxes' edges. The third box is slid by `y -2` and stands across it. The
  edge is in two, **`x` in `0..5`** and `6..8`, and the first has the old name
  (`emit_union::group_member_edges`: `Along::Set` is always `Lone::Whole`).
- *A seam that runs partly along a member's edge*, divided inside that part.
  The union of a slab `0..4 × 0..1 × 0..8`, a step `2..4 × 0.5..2 × 0..8`, an
  L-shaped prism over `z` in `0..3` (corners `(1, 0.25)`, `(3, 0.25)`, `(3, 2)`,
  `(2, 2)`, `(2, 1)`, `(1, 1)`, so that its own edge lies along `x = 2, y = 1`),
  and a box `2.5..3.5 × 0.75..1.75 × 1..2` hidden in the step. The user picks
  the seam `x = 2, y = 1`, `z` in `0..8`. The box is slid by `x -1` and comes
  out across it. The edge is in two, `z` in `0..1`, named for the prism's edge
  with its ends, and **`z` in `2..8`**, which has the old name.
- *A split's `Keeps`.* A comb 1 thick, base `x` in `0..10`, `y` in `0..2`, with
  prongs `x` in `0..4` and `6..10` up to `y = 8`, less a round bore of radius 1
  about `(3.2, 5.8)`, is split at `y = 3`. The user picks the top of the left
  prong in the upper half, which keeps the prong's left, top and right edges and
  the bore's rim. The bore is slid by `y -2` and cuts off the corner between the
  right edge and the plane. The face is in two, the corner `x` in `3.8..4`, `y`
  in `3..3.2`, and **the rest of the prong**, which still keeps all four and has
  the old name. It takes the second prong for the top to say its `Keeps` at all.

**Built for edges** (`names/shared_lines.rs`): the seam, the set and the seam
beside a member's edge are rows of
`crates/editor-core/tests/a_divided_thing_leaves_its_name.rs`, and a refusal
offers both parts. **Left**: the walls of a face piece and a split's `Keeps`.
Their three tests are written, and red, at `56a6d9c71f5` in that file:
`a_face_piece_told_by_two_walls`, `a_face_piece_along_a_partly_merged_wall` and
`a_splits_piece_that_keeps_all_it_had`. *A face piece along a partly merged
wall*, which was read too, is the third of the shapes that were run.

**A draft for face pieces** is `44579739d4c`, on the branch
`borders/lost-regions-by-extent`. It compiles, and no test was run on it. It was
made before the last changes to the edges' half, so it has to be merged with
that (`names/shared_lines.rs`, `emit_topo.rs`, `emit_union.rs`,
`resolve/mod.rs`). What it does:

- A piece's stretch of a wall is each of the piece's own edges that has that
  wall across it, said by `Ends`. `cited_wall` is the one place that makes a
  cited wall, and it panics on a shared wall with no edge.
- A wall is shared where another piece of the same face has a face across one of
  its edges that holds a common member face.
- Faces are named after edges and vertices already (PR 12246), so the ends
  have their names.
- A refusal offers the pieces that share a wall (`pieces_sharing`), and
  `border_delta` compares walls without their stretches.

**The order from here**: `Borders` first, with the two face tests named above.
Then `Keeps`, a split's section faces with it, and a split naming its faces
last as a boolean does, with the third test. Each needs the edit oracle (the
two of PR 10961's review), and each selection that is refused and was right
looked at by its shape.

**Read in the code and not run**, to be a red test first, or struck here:

- *A holder that meets no divider* (`name_held_faces`). It has no wall whose
  ends could be stated, so the means does not reach it. Probe whether a
  selection can. A probe in that branch was reached by none of 407 naming
  tests (2026-12-29). A curved wall in several faces is where it is likeliest.

**For the build.**

- A script's pattern asks again each time that it runs, so a pattern that
  mentions walls p and q still finds a piece whose name also states its
  stretch of either (`names/select.rs`). Ev approved the rule on the ground
  that a part stores what was picked and never a description (PR 11176,
  2026-12-29); a pattern is the description, and keeps its meaning.
- Whether a thing is shared is read off the finished body's faces and member
  edges, never off the names already given.
- A stretch is best cited by the name of the rim edge there, which has its
  `Ends` already. That means naming faces after edges. No reading found a cycle,
  since an edge cites its faces' parents and never their qualifiers; show it.
- Make "shared, and no ends" impossible to build at the one place that mints
  a cited wall.
- `resolve`'s offers read one cited line. They must read every row that shares a
  source with it, or a refusal offers one piece of the two.
- The edge half needs PR 10961's N4 (the line says what to offer, and never
  what a name denotes). Before it, "exactly one piece lies on its line" hands
  back the piece that states its ends.
- The face half trusts the walls that `Borders` cites, so it follows PR 11085.
- Check with the two edit oracles of PR 10961's review
  (`analysis/opus-first/perf-1224`). Their flags for a divided seam and a divided
  face go to none, with some recipes that begin from a face already divided.
  Count the selections refused though nothing was divided.
