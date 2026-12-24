---
id: a-cell-past-a-line-and-its-neighbour-can-both-leave-unread-the-strip-the-touch-drops
kind: issue
title: A cell past a line and its neighbour can both leave unread the strip the touch drops, near a curve
status: open
opened: 2026-12-24
priority: P1
---


`vacuous` (`crates/topo/src/injective.rs`) reads a cell as empty of its face
where the cell lies past one of the face's lines, and lets the line stand
inside the cell by a rounding's strip (`few_ulps`). The strip is then the
neighbour's to read. Its argument is that the neighbour, which has the line on
its face side, runs its rectangle out to the line and so holds the strip.

**That is not so of every reading.** `present_chart_in` runs a cell out to a
line past its side only in the reading by the chart's lines, which is its last.
A cell near a curve may be presented before that, by any reading that
`curved_walls` returns: by a curve, which takes the cell's own columns, or by
one line at its corner with a curve (`present_line_corner`), which reads that
line and no other. So the cell past the line drops the strip, and the cell
across does not have it.

**Measured** (PR 10210's review, 2026-12-24, at `85491521526`), the strip in
neither rectangle:

- a ruling and a curve that share a vertex out of the cell's reach, the pair
  sharing neither edge: 3,000 of 3,000 cells. With either edge shared the strip
  was held in all of them;
- a ruling and a curve that share no vertex: 1,047 of 3,000 cells;
- a cell read by a shared ruling at its corner with a steep curve, a second
  ruling 1.5e-15 past the cell's other side.

The strip is at most one strip wide: 2.5ε with PR 10210's bound, and with no
stated bound before it.

**What it could cost:** two faces that meet inside such a strip only would be
certified apart. **No pair and no body that does is known**; the torus-meridian
lane's 336 poses of two kinds of cell showed the gap in the rectangles and no
crossing through it (PR 10452).

Since PR 8634 a reading beside a tangent contact concedes a crossing up to ε
deep. No one certificate concedes that and a strip at one point, but a crossing
so conceded may run on across a strip that no cell holds, so there the two are
met one after the other.

**Fix:** take the cell out over its strips once, in `present_chart_in`, before
any reading, by a line or by a curve, and hand every reading that cell alone, so
that a new reading cannot leave the strip out. The review's configurations above
are to be rows that are red without it. Branch `embedgate/overrun-strip`, into
main, two reviews. PR 10452 rests on the same sentence, pins the gap as known,
and lands after the fix.
