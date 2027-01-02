---
id: a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part
kind: issue
title: a piece of a face that an earlier cut divides keeps its name on one part, and a selection of it carries over silently
status: open
opened: 2026-12-25
priority: P1
---

**A silent wrong answer, on main too.** Found by the second review of PR
10961, and run by its author on main `91dc5c2ad` and on that PR's `03f8eb5b8`.
Its sibling, for an edge, is `work/borders/a-seam-along-a-merged-wall-that-is-divided-keeps-its-name-on-one-piece.md`.

- A plate 12 × 4 × 0.5, and one ordinary tool, an L-shaped slot: it runs along
  `y = 2` from the left end to `x = 4`, and down `x = 4` to the front. So it
  cuts the land `x` in `0..4`, `y` in `0..2` off the rest of the top, and the
  land is selected.
- A notch, `x` in `1..2` and `y` in `-1..2.2`, comes to stand below the slot's
  cut. The land is in two now, `x` in `0..1` and `2..4`.
- The selection takes `2..4`. It should refuse, as a face that is divided does
  (names README N1).

| the land is cut off by | the notch is | main | PR 10961 |
|---|---|---|---|
| an L-shaped slot, one tool | slid in by a value | takes `2..4` | takes `2..4` |
| an L-shaped slot, one tool | inserted | refuses | takes `2..4` |
| a slot and an end trim, one list | slid in by a value | takes `2..4` | takes `2..4` |
| a slot and an end trim, one list | inserted | refuses | takes `2..4` |
| the same two, two cuts | either | refuses | refuses |

On main an inserted cut renames the parent face, so the selection refuses.
Where the names pass on, an inserted cut reaches it as a value does.

**One wall is enough, where two cuts made part of it.** A straight slot right
across the plate, `y` in `2..2.5`, leaves the land `0..12` in front of it, told
by that one wall. The same notch divides the land into `0..1` and `2..12`. A
small box, `x` in `6..7` and `y` in `2..2.3`, has a wall in the same plane:

| the small box is cut | main, by a value | main, inserted | PR 10961, either |
|---|---|---|---|
| already, before the slot | takes `2..12` | refuses | takes `2..12` |
| by the same edit as the notch | takes `0..1` | refuses | takes `0..1` |

**Why**, read off the names and N2, and not traced in the code. `Borders` cites
the walls that divide the face at that one cut. The two parts cite different
walls: of the L's two, `2..4` meets both and `0..1` one; and along the shared
plane one part cites `Merged` of the two walls and the other the slot's alone.
Whichever part cites what the whole land did has its old name. Two names, each
on one face, so nothing ties. Where both parts cite alike, they tie and the
selection refuses.

**The second oracle of that review, run again** on the PR's `1e208942b`, over 900
recipes, 6,848 edits and 1,370,241 selections that held, flagged ten divided
faces: two told by two walls, and eight by one wall that two cuts made part of.

**The question** is N2's: what a piece's qualifier says when an earlier cut has
divided the piece already. The parent's name is the plate's top in both, whole
or in pieces, so nothing in the name tells a part of the land from the land.

**Reproduce:** `d7_a_land_divided_upstream`, on the branch
`analysis/opus-first/perf-1224` at `7138177d2c7`, in
`opus-first/perf-1224/pr-10961/probes/r1_second_d3.rs`.

**A seam along such a face has it too** (the review of PR 12238, run there;
1 of 598 dense recipes). A plate 6 × 4 × 2. An L-shaped notch in its top, 4 × 4
with arms 1 wide, 1 deep, its corner at `(2.5, 0)`. Then a strip `y` in `0..1` is
cut off over `x` in `2..6`. The notch slides to `x = 4.5`. The top's edge `y = 1`,
`x` in `3.5..6`, is then in two, `2..4.5` and `5.5..6`, and the selection goes to
`5.5..6`. Whether two edges have the same walls beside them is asked by the faces
of the last operation's operands (`names/shared_lines.rs`), and the notch had cut
the top into two of those.

**The plan, and a draft of it,** are in
`work/borders/a-divided-face-or-edge-leaves-its-name-on-one-piece.md`.
