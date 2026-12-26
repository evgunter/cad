---
id: a-windows-condition-at-a-touch-asks-for-a-proof-that-is-not-found
kind: issue
title: A window's condition at a touch is asked for a proof that the symbolic tier does not find, half a second each
status: open
opened: 2026-12-25
priority: P2
cost: M
---


`PairWindowRead::Recedes` is read exactly
(`crates/geom-brep/src/curve_pair/pose/window.rs`, `positive`), so a condition
that is truly zero, as at a touch, is left undecided by the rounding of its
own number, over no box at all. At `Sym` it is then asked in full, and the
tier finds no proof.

On two crossing arcs, in a frame that two angle parameters turn (the probe
`door` on branch `sect/review-11078`, zero width, debug build), 15 such
askings took 0.4 to 1.0 s each, some 8.5 s of the pair's 9.3 s, and all 15 stayed
undecided. Which condition of the reading they are was not traced.

Decided as bounds (`Margin::hull_bound`) the pair takes 1.0 s, but a bound may
leave undecided over a box what the value proves, and a drive would then split
to its limit and refuse. PR 11135 asks them in full for that reason.

**One way**: ask the bound first with its record sealed, and ask in full only
where the window does not hold and its open readings would stay on the record.
That saves nothing where the window does not hold, as here.
