---
id: a-tilted-moving-edges-stored-line-is-as-wide-as-its-chord-and-stops-the-fixed-rays-that-pass-it
kind: issue
title: A tilted moving edge's stored line is as wide as its chord, and stops the fixed rays that pass it with every member crossed alike
status: open
opened: 2026-11-28
priority: P2
cost: M
refs: [the-side-readers-ray-rides-the-body-it-reads-over-a-box, the-embedding-census-is-undecided-on-a-tilted-moving-cap]
---


Found by the fixed-ray unit
(`the-side-readers-ray-rides-the-body-it-reads-over-a-box`, branch
`boxfinish/fixed-ray`), holding each aimed ray's stop against the
members it crosses.

**What is there.** With the side reader's ray a place, every reading
takes one stored value against an exact line, so a reading is as wide
as that stored value. On the tilted brick
(`side_reader::boxed_brick_rows::tilted_cap_rows::tilted`, top cap
`z = h + s·x + r·y`, `h` a box at `Sym<Interval>`) the four top edges'
stored lines are as wide as their chords. The fixture states each
edge's line from its start along its exact unit direction and takes
that where it certifies; for a tilted edge it does not (the endpoint
check's residual is a rounding-sized constant in `h`, which escalates
over a box:
`work/sym/a-margin-whose-form-is-a-nonzero-constant-escalates-over-a-box.md`),
so the minted line stays, its direction read off two vertices that
each carry `h`. Read at `± 0.05` on the tilt `(0.3, 0.2)`:

| edge | direction, as stored |
|---|---|
| along `x`, at `y = 0` | `([0.928, 0.981], 0, [0.186, 0.392])` |
| along `y`, at `x = 1` | `(0, [0.958, 0.995], [0.0958, 0.299])` |

Every member's direction is one vector; the enclosure holds lines no
member has.

**What it stops** (the built unit, `Sym<Interval>`, eps 1e-9). A ray
set aside over these bodies stops on a reading of such an edge
(`side_at_infinity_edge`), where the lined brick's rays stop only where
a member's crossings change:

| body | top cap's ray reads to | bottom cap's | walls' | the reader's rays answer to |
|---|---|---|---|---|
| lined brick, level cap (every line stated) | `± 0.45` | `± 0.45` | `± 0.16` (then members differ) | `± 0.45` |
| the same brick with no line stated | `± 0.16` | `± 0.16` | `± 0.05` | `± 0.16`, unread from `± 0.25` |
| tilt `(0.3, 0.2)` | `± 0.2` | `± 0.2` | two of four at `± 0.05`, none from `± 0.1` | `± 0.2`, unread from `± 0.25` |
| tilt `(−0.45, 0.6)` | `± 0.34` | `± 0.1` | `± 0.05` | `± 0.34`, unread at `± 0.45` |

On an earlier build of the unit each box's own six lines were cast at
41 `f64` members across the box
(`side_reader::line_crossings_report`): on both tilts the first rays
set aside (a wall's at `± 0.04` and `± 0.08`) cross every member
alike. The lined brick's row holds the other half
(`each_ray_of_a_lined_boxed_brick_reads_until_a_members_crossings_change`).

**Whose it is.** Not the reader's: it reads the line the edge stores.
The same holds of a door's body wherever the door stores a moving
edge's line as wide as its chord
(`the-extrude-mints-its-plane-normals-and-a-cylinders-u-ref-through-arithmetic-over-the-box`);
no door builds a tilted moving edge today. Tier 3′'s embedding census
is undecided on the same body from `± 0.05`
(`the-embedding-census-is-undecided-on-a-tilted-moving-cap`), so no
finish waits on this alone.

**Not measured:** whether reading the edge's passage off its two
vertices, each against the ray's line, is narrower than the stored
line. From the form it is not (a line through two points is built on
their difference, which carries `h` twice).

**What closes it.** A tilted moving edge whose stored direction is one
vector (the fixture's stated line certifying, or a door that mints
it), and the tilted rows reading each ray until a member's crossings
change, as the lined brick's do.
