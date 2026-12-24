---
id: a-line-in-a-full-turn-windows-strip-is-read-at-both-ends
kind: issue
title: A line in a full-turn window's strip past one exact turn is read at both ends of the window, where no seam starts it
status: open
opened: 2026-12-20
---


## Finding

Found by ONEROUND's corner-readings unit (round 21 of its prototype,
2026-12-19), reading which faces the landed seam start leaves unstarted.

A Trimmed face's window on a periodic axis that falls back to the
canonical turn is `full_turn()`, `(0, turns(1).hi())`
(`crates/topo/src/injective.rs`). Its far end lies past one exact
turn by the turn's outward rounding, so the strip `[lo, hi − τ]` (`τ`
exact) is in the window twice: once at its start and once, a turn on, at
its end. A line of the face held in that strip is read at both places.
`seam_start` (`crates/topo/src/clearance.rs`) moves such a window to
start at a seam's far bound (an edge the face uses twice on the axis), one
whole turn, so a seam is read once; it leaves every other window as it is, and with it a line in
the strip that is not a seam.

Measured on the prototype's N1 reading (`oneround/corner-readings-probe-r14`
@ `5c9921c018`, `R21-STRIP-TABLE.txt`, made from the N1 and N2 leg logs by
`R21-STRIP.py` in the same commit): 63 faces (test, body, face) hold a line
in the strip and are not seam-started on at least one leg. They are the
nodes, the cut rod and stub, the spiric torus, the two-poles ball, the
lunes, the torus cut off its axis and the revolved-ball rows. Each row of
the table names the face, axis, window, the lines in the strip and the
near lines outside it. Most strip lines are the start itself (`0`, or
`[-2e-323, 2e-323]`), some an ulp-scale value off it (`4.16e-17`,
`±1.78e-15`).

No leg is red for it on the landing: the reading counts no line twice
(no reader on the certify path counts lines or crossings across a window,
checked on the landing branch), so no reader counts it twice; that
reading it at both ends is sound is not shown. It is the place the window's principle
("a window end does not lie inside a line's enclosure") is not yet met.

**Open case (from design B):** the nodes' lines straddle the window's
start. If such a line were posed (held exactly), it would have no
enclosure to start the window past, so a strip key that starts the window
at the line's far bound has no start to give there.

## What closes it

The window's start moved past every line held in the strip, not only a
seam's, with the 63 faces of the table read once each and no leg of the
corner-readings set turned red; or a ruling that a line read on two
sheets is sound, with the reason.
