---
id: a-shallow-mouth-beside-another-on-a-tight-ring-refuses-where-its-shell-exists
kind: issue
title: A bar across a ring with a small hole refuses to shell at most wall thicknesses near the one that closes its shallow mouth
status: open
opened: 2026-12-29
priority: P1
cost: M
---


Found by `shell/thin-loops` while it looked for a mouth that vanishes. Lengths
are in mm. A ring of tube radius 5 whose spine has radius 5.6, so its hole is
1.2 wide, joined with a bar of radius 2 right through it. The bar's axis passes
`low` above the spine on one side of the ring, and on the other its lower side
goes `bite` into the tube's top, where it makes a shallow mouth of its own.
Walls inset by `t` keep that mouth while `t` is under half of `bite`: the tube
falls by `t` and the bar's side rises by `t`.

| `low` | `bite` | Shells at `t` | Refuses at `t` |
|---|---|---|---|
| 0 | 0.4 | | 0.1 |
| 0 | 1.0 | 0.1 | 0.25 |
| 0 | 2.0 | 0.1, 0.25 | 0.55, 0.9 |
| 1.5 | 1.0 | | 0.1, 0.25 |
| −1.5 | 0.4 | 0.1 | |
| −1.5 | 1.0 | 0.1, 0.25 | |

Each at four places of the bar's seams, two with one seam and two with two. Which
of two refusals comes turns on the seams:

- `VertexDisagreement`, by 2.18 to 4.56: 2.23 at `bite` 0.4 and `t` 0.1;
- `EdgeSection` with `SectionVerdict::BranchesPart`.

A bar of radius 3 with `low` 0 shells at `bite` 0.4, 1.0 and 2.0, up to 0.55,
and at 2.0 and `t` 0.9 refuses `CornerSection`, `NoRoot`. So it is not one ring
or one wall. None of these builds a wrong body.

Not traced. The mouths of the two sides stand a few millimetres apart on the
same two walls, and the moved shallow mouth shrinks as it nears the wall that
closes it, so its nearest neighbour may be another mouth's loop
(`offset_derive::continuing_at`). Whether every refused shell exists is read off
the bar's height over the tube alone, and not off a closed form of the body.
Measured on main as of PR 11443, with PR 12102 merged in and without PR 12078.

## Done when

Each body above shells to a volume the kernel does not produce, with a row, or
the row says why its shell does not exist.
