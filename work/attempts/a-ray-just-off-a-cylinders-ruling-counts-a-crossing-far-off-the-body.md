---
id: a-ray-just-off-a-cylinders-ruling-counts-a-crossing-far-off-the-body
kind: issue
title: A ray 2e-7 off a cylinder's ruling counts a crossing 4.5e6 m away, and its net count is one too many
status: closed
opened: 2026-12-26
priority: P1
closed: 2026-12-29
---

On main and on PR 11018 alike, with the same three hits (its second review, NOTE
4, at ε 1.37e-12): a ray 2e-7 off the direction of a cylinder's ruling meets the
cylinder's carrier again 4.5e6 m away. That crossing is counted as one of the
face, and a whole ray from outside comes to +1 where it should come to 0. No
point asked was given a wrong side by it: a point's walk answers at its first
turn.

**It is a wrong count at `f64` from one ray**, so P1, until it is shown that no
point is read by such a ray alone.

**The ray**, at ε 1.37e-12, from (0.03757473305873182, -0.748279966370707,
1.0449249081598295) along (-0.3947396638123654, 0.07139265802634061,
-0.9160151124262277), at a sine of 2.1e-7 to the cut rod's seam. The body is the
one in `a-ray-beside-a-ruling-panics-where-a-circle-is-started-at-a-point-off-it`.
Its hits, none marked: -1 at 2.863744423842185e-5, +1 at 1.3252631749252728, and +1
at 4541659.5012403885.

**Done** when the face's trim leaves out a crossing that far off it, or the ray
is set aside, with the ray as a row.

## What it was, and what it reached (2026-12-29)

**The trim read a point 4.5e6 m from the face by a path back to it.** Down the wall's ruling from there, the
path crosses both rims, and one crossing more says outside. Over that distance the path's rounding is about
1e-9 m, some 700 ε at the least ε. So it passed the near rim, met the far one alone, and read inside.

**A whole point was read wrong by it**, at the least ε: 108 of 996 points about a cut cone were inside, where
they are outside. One of the cone's rulings runs there at a sine of 1e-11 to 1e-5 to the first ray that a point
is read by. That ray's first crossing is the far one, and it says inside. The side at infinity is read by one
ray's whole count, so such a ray would give it wrong too. None was built.

**The cure**: a root past the ray's reach is on no face, and no trim is asked of it
(`solid_contain::root_past_reach`). It is the cure of
`a-ray-beside-a-ruling-panics-where-a-circle-is-started-at-a-point-off-it` too.
