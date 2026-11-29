---
id: the-finished-aims-middle-stands-off-a-tilted-bricks-faces-where-its-ingredients-middles-do-not
kind: issue
title: The finished aim's middle stands off every member's face on a tilted brick over a wide box, where the middles of the aim's ingredients do not
status: open
opened: 2026-11-29
priority: P2
cost: M
refs: [the-side-readers-ray-rides-the-body-it-reads-over-a-box, a-tilted-moving-edges-stored-line-is-as-wide-as-its-chord-and-stops-the-fixed-rays-that-pass-it]
---


Found by the fixed-ray unit
(`the-side-readers-ray-rides-the-body-it-reads-over-a-box`, branch
`boxfinish/fixed-ray`), and left by ruling: the unit ships the place of
a line as `[ev]` pull request 7835 words it, read off the middle of the
FINISHED aim and normal (`geom::LinePlace::aimed`).

**What is there.** `side_reader::loop_aim` builds a planar face's aim at
the lane: a point of the first edge, stepped into the face by half the
least clearance of the other edges. Over a box each clearance is read
between stored points that share the box, so the step, and with it the
aim, is an enclosure wider than any member's aim moves, and its middle
is no member's aim. On the lined brick a wall's step is `[0.19, 0.276]`
at `± 0.2` where every member's is `0.19`; the middle hangs lower than
any member's aim, harmlessly. On a tilted brick the middle can stand
off the face of every member.

**Measured** (`Sym<Interval>`, eps 1e-9, the tilted bricks of
`side_reader::boxed_brick_rows::tilted_cap_rows`; "inputs" is a build
of this unit that read each stored value the aim is built from at its
middle and worked the aim at `f64`, not shipped):

| | finished aim's middle (shipped) | inputs' middles |
|---|---|---|
| tilt `(−0.45, 0.6)`: the reader's rays answer to | `± 0.15` | `± 0.34` |
| its top cap's ray reads to | `± 0.15` | `± 0.34` |
| tilt `(0.3, 0.2)`: the reader's rays answer to | `± 0.25` | `± 0.2` |
| lined brick, walls' rays read to | `± 0.2` | `± 0.16` |

With the aim and direction collapsed by hand (the finished aim's
middle, before the turn was read along the ray), at `± 0.45` two walls'
lines on the tilt `(0.3, 0.2)` crossed none of 41 `f64` members cast
across the box: the place stood off every member's face.

Neither reading is better everywhere. Both are sound: a place only
steers.

**What the other reading takes.** The aim worked from the middles of
its ingredients, behind a type with no accessor: a place-valued point
and vector with the operations `loop_aim` and the incidence use (point
± vector, scaling, cross, dot, normalize, a point's distance from a
segment across a normal, halving, and the two that select on middles:
the least of the clearances and the normal's frame), about a dozen in
all, closed over places, with the ray's line the only way out. That is
a design of its own.

**Who it holds.** No acceptance body: the tilted bricks stop first on
their edges' stored lines
(`a-tilted-moving-edges-stored-line-is-as-wide-as-its-chord-and-stops-the-fixed-rays-that-pass-it`),
and tier 3′ is undecided on them from `± 0.05`.

**What closes it.** A body whose finish passes over a box where the
finished aim's middle reads by no ray and the ingredients' middles do,
and then the place algebra above; or a ruling that the finished aim's
middle is the place.
