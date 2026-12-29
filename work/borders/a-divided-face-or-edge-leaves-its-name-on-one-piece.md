---
id: a-divided-face-or-edge-leaves-its-name-on-one-piece
kind: issue
title: A selected face or edge that is divided can stay on one piece in silence, since a name does not say that what it cites is shared
status: dispatched
opened: 2026-12-25
priority: P1
cost: H
refs: [a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part, a-seam-along-a-merged-wall-that-is-divided-keeps-its-name-on-one-piece, borders-and-keeps-spell-a-lone-piece-bare, a-union-seam-cut-to-one-piece-keeps-its-bare-name, two-pieces-one-curved-face-divides-tie-though-a-members-own-wall-tells-them-apart]
branch: borders/part-in-pieces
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

**Shapes that were read in the code and not run**, each to be a red test
first, and struck here if it is not real:

- *A set of flush edges.* Unite `[0,4]x[0,4]x[0,1]` and `[4,8]x[0,4]x[0,1]`,
  select the edge y = 0, z = 1, then add `[5,6]x[-1,1]x[0,2]` to the list
  (`emit_union::group_member_edges`: `Along::Set` is always `Lone::Whole`; and
  `emit_topo`'s `joined_sets`). Expected: x 0..5.
- *A seam that runs partly along a member edge*, divided inside that part. One
  piece is named for the member edge, so grouping seams with seams misses it.
- *A face piece along a partly merged wall*: `Merged{a, b}` on one piece, `b` on
  the other.
- *A split's `Keeps`.* A prong keeps {left, top, right, the rim of a hole inside
  it}. The hole is slid until it cuts off the corner between the right edge and
  the cutting plane: the large part still keeps all four. It takes a second
  prong in that half.
- *A holder that meets no divider* (`name_held_faces`). It has no wall whose
  ends could be stated, so the means does not reach it. Probe whether a
  selection can.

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
