---
id: a-thread-of-one-turn-is-refused-by-the-embedding-question
kind: issue
title: A threaded rod or a spring of one turn is refused by the embedding question, out of cell pairs on its walls against themselves
status: closed
opened: 2026-12-28
closed: 2026-12-28
priority: P1
cost: M
refs: [the-self-crossing-check-reads-a-screw-wall-turn-by-turn, the-at-rest-gate-certifies-embedding]
---

**Blocks the landing of the at-rest gate**
(`the-at-rest-gate-certifies-embedding`): with it on, a threaded rod, a tap
and a spring are refused.

## Finding

Asked on main as the gate asks a solid (`clearance::embedded`, f64, ε 1e-9,
depth 40, 65,536 cell pairs; main of 2026-12-28 with PR 12036's change), each
body as its own test finishes it. Two or three ran at once, so the seconds are
loose.

| body | faces | verdict | splits | seconds |
|---|---|---|---|---|
| M6 × 1 rod, one turn (`sections_swept_along_a_screw`, `rod`) | 6 | refused, `Budget` on wall `3v1` with itself | 65,516 | 580 |
| the spring of that file, one turn | 6 | refused, `Budget` on wall `3v1` with itself | 65,516 | 518 |
| the first thread of `screw_walls_cut_square`'s tap, die, bar and join | 6 | refused, `Budget` on wall `6v1` with itself | 65,515 | 821 |
| the twisted bar of `a_bar_twists_about_an_axis_across_it` | 6 | embedded | 30 | 5 |
| the same test's second bar | 10 | embedded | 65 | 9 |

- **Many cells, and no reading that never ends.** A cell pair takes about 10 ms
  and two or three decisions, so a budget of decisions does not stop it. The
  budget of pairs does.
- **The pairs are a wall against itself**: 97% of the splits logged. On the rod
  all four walls share them. On the spring it is the two walls at a constant
  radius; the two flat ones are certified at depth 4.
- **The flat ends cost nothing**: each is certified against each wall in one
  cell pair.
- **It should grow with the length of the wall.** The cell that certifies is
  set by how far the wall turns inside it, so twenty turns need twenty times
  the cells. Read off the cells of one turn; no longer thread was run, since
  one turn is refused already.

## Cause

A spline wall is shown not to meet itself inside a cell by the monotone arm
(`injective::monotone`): `L∘S`, the wall projected by the polar factor of its
Jacobian at the cell's middle, has a Jacobian whose symmetric part is positive
definite over the whole cell. Two things make that arm late on a thread.

1. **The partials are boxed in the world's axes** and dotted with `L` after
   (`Presented::dotted_first`). Every analytic carrier is read along `L` itself
   (`Surface::jet_along`), and a spline answers `None` there. Over a cell that
   turns by δ the boxed reading is loose by the order of δ and the wall's own by
   the order of δ². It shows as cells certified early only where the wall runs
   along a world axis.
2. **The chart is sheared.** The section is stored square to the axis, so on the
   crest and the root both chart directions run round the axis, 3° apart (the
   climb over the girth). The Jacobian's two columns are near parallel, and the
   arm asks for a small difference of large entries. All of them shrink together
   by the same factor as the wall turns, and an enclosure of each entry alone
   does not know that.

**Tried, as a scratch reading: `L`'s frame for the partials**
(`geom_brep::spline_jet`). The flanks come down from about 12,300 and 9,600
splits logged to 3,300 and 2,900: their cells certify at depth 7 whatever way
they face. The crest and the root certify at depth 12, and the rod is refused as
before, at 65,516. So it is worth having for spline walls and does not serve a
thread.

## What would answer it

`embedgate/the-self-crossing-check-reads-a-screw-wall-turn-by-turn` has it: two
walls of one screw, and a wall with itself, meet only where their curves in the
section do, moved along the axis by whole climbs, and `sweep::screw_sweep`
settles that before it builds. The answer takes no search and does not grow with
the turns. That row also says what has to be watched: the band is
`topo::screw_turns::Stance::nearness`, not the section's own gap, and a wall cut
by a boolean keeps "they do not meet" and not "they meet".

**What other open work changes.** PR 12036 (in the build above) and PR 12046 do
not: the cells here read no shared curve's graph, and few decisions. PR 12037
reads a wall's side of a plane, which no refused pair here asks.

- 2026-12-29 (LOFTMATCH) — the demo tour holds such a body now: the right-hand spring of `springs` (`demos/tour/src/springs.rs`), four turns of square wire swept along a screw. It was not asked the embedding question. With the gate on, that stop is refused until this is answered, by the table above.

## Answered (2026-12-28)

A thread's walls are read from their section, whole, before any cell is cut
(`topo::screw_faces`, and
`embedgate/the-self-crossing-check-reads-a-screw-wall-turn-by-turn`). Whole bodies,
asked as above but optimised:

| body | turns | verdict | splits |
|---|---|---|---|
| rod | 1, 6 and 20 | embedded | 0 |
| spring of square wire | 1, 6 and 20 | embedded | 0 |
| spring of round wire | 1 | embedded | 0 |
| tap, and the bar less its die | 1 | embedded | 0 |
| rod turned down | 1 | embedded | 2,898 |
| rod bored | 1 | embedded | 10,523 |

What still stands before the landing, each its own row:
`a-cut-threads-flank-against-the-cutters-cylinder-is-searched-turn-by-turn`,
`the-asks-beside-a-shared-edge-grow-with-a-threads-turns` and
`a-shank-joined-on-a-threads-end-is-refused-at-the-vertex-where-its-rim-leaves-the-flank`.
The two readings under "Cause" stand for a spline wall that no screw states.
