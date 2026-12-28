---
id: a-ruled-edges-crossing-is-read-only-near-it-where-the-face-is-short
kind: issue
title: A crossing at a ruled edge goes unread where the other face ends near the edge's point, or a second wall does not read
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by the review of PR 11035. The refusal is safe: no verdict is wrong.

**Priority P3, not the default P1 for an unread touch:** the effect is
measured, and at the default ε it is small (the table below).

## What

`census::touch_reading` reads a line edge on a cylinder's or cone's ruling,
lying in a planar face `F`, for a crossing. Two solids that decidedly
overlap there can still read undecided, for two reasons.

**1. `F` is short near the point.** The arc's point `q` stands no farther
out than half `Link::filled`, a ball about the point `p`. So the nearest end
of `F` limits it, on whichever side that is:

- across the edge, where the edge runs near one side of `F`: it limits the
  arc on the far side as well, though `F` runs on there;
- *along* the edge, where `F` is a thin plate's: a rod sunk through the
  plate is undecided at every turn, however wide `F` is across the edge.

What refuses depends on the turn between the wall and `F`:

- near `π`, the wall tangent to `F` and its solid behind it, `q` itself is
  within the band of `F`;
- elsewhere `q` can be far behind `F`, and `link::chords_clear` refuses. The
  lens between an arc and its chord is `ℓ²/2ρ` thick at the lever `ℓ`. Where
  that is within the band, the other half of the same wall, which leaves `p`
  the opposite way, does not read clear of the lens. A rod of radius 0.2 at a
  turn of `π/2`, the top ending 3e-3 from the seam, has `q` 1.5e-3 behind
  the top at ε 1e-6, and is undecided.

**2. A second wall hides a decided one.** `Link::chord_on_edge` needs every
ruled wall of the edge to read. One whose point is in the band refuses the
edge, though the other's is decidedly behind `F`.

## How large

Both limits in reason 1 are `ℓ²/2ρ` against the band's escalation `K·z`,
with `ℓ` half the distance `w` to `F`'s nearest end. So a crossing is
undecided while `w` is under about `√(8ρ·Kz)`:

| `ρ` | ε 1e-9 | ε 1e-6 |
|---|---|---|
| 0.02 | 3e-5 | 1e-3 |
| 0.2 | 1e-4 | 3e-3 |
| 2 | 3e-4 | 1e-2 |

For a plate, `w` is half its thickness at the middle of the seam. A rod of
0.2 through one is undecided at 7e-3 thick and less, and found at 1e-2, at ε
1e-6. At 1e-9 it is undecided at 1e-4 and found at 1e-3.

Reason 2 accounts for 16 of the 49 poses that the review's random search
left unread at 1e-9, and 46 of 159 at 1e-6.

## Poses to test

A rod of radius 0.2 and length 1, a full turn about `y`, its seam in the
top of a block 0.6 deep, over the seam from 0.25. The block is turned about
the seam by the angle between the wall's tangent and the top.

- **The seam near one side of the top:** the block 0.5 long. The top runs
  0.6 to one side of the seam and `w` to the other, both ways round, `w` in
  1e-2, 5e-3, 3e-3, 1e-3, 1e-4. The turns are `π`, `π − 0.1`, `π − 1`,
  `π/2`, 1 and 0.3.
- **A thin plate:** the top runs 0.6 to both sides. The block is 2e-2,
  1e-2, 7e-3, 5e-3, 2e-3, 1e-3 or 1e-4 long, at the turns `π`, `π − 0.1`,
  `π/2` and 0.3.

The review ran them as `a_turned_rod_near_the_end` and
`a_sunk_rod_in_a_thin_plate`.

## Direction

The argument for a crossing (`crates/topo/src/link/README.md`, the chord
reading) is about one arc. If its `q` is decidedly behind `F`, and `F`
reaches over the arc, the two materials meet. So a crossing can be read
wall by wall, with no word from the edge's other wall and no lens test:
those serve the stand-in link, which a rest needs. That removes reason 2,
and the lens part of reason 1.

What is left is how far `F` reaches over the arc. The arc lies in the one
plane through `p` square to the axis, so what counts is `F`'s extent from
`p` along that plane, on the arc's side. The distance to `F`'s boundary in
one half-plane of the edge is not enough: `F`'s ends along the seam still
cut it.
