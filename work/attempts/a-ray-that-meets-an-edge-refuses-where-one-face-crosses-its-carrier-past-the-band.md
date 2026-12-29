---
id: a-ray-that-meets-an-edge-refuses-where-one-face-crosses-its-carrier-past-the-band
kind: issue
title: A ray that meets an edge in band reads nothing where one of the edge's faces crosses its carrier past the band from the edge
status: open
opened: 2026-12-26
priority: P2
---

## The finding

A ray passes an edge within the band. One of the edge's faces crosses the ray
beside it; the other, near tangent to the ray, crosses its carrier up to
thousands of ε along, 10 ε to 5,600 ε from the edge. The edge is marked, and the
ray reads nothing. Found by the second review of PR 11018 and traced there:
most of the rays that main reads and that PR sets aside with a corner nowhere
near are this. They are edges of a flat torus (spirics) first, and a cone's and a
cylinder's rims.

**A witness**, at ε 1e-9: the torus of radii 2 and 0.5 about y, cut by
x = 1.499; the ray through (1.4989999934004297, -0.1145615396923875,
-1.9841042165228748) along (0.037820183297677834, 0.9648150224250494,
-0.26019532324444594), at a sine of 0.044 to the edge. It passes the edge at
3.8e-8, crosses the plane at 1.7e-7, 6 ε from the edge, and leaves the torus's
carrier at 3.1e-6, 136 ε from it.

**The review's two**, at ε 1e-9: the same torus cut by x = 1.2, from outside.
Through (1.1999999899903477, -0.1931967998129296, 0.9633312227124005) along
(2.0061404118882452e-7, 0.8874707031455549, -0.46086413513995006) it meets an oval
at 0.0926, 8.6 ε off. Through (1.2000000104227113, 0.07487331379806622,
-0.9093652612769186) along (-6.652658949067093e-8, -0.976304039374633,
0.21640337959646255) it meets one at 0.0177, 9.2 ε off, where main counts no hit
at all.

**A second kind: the edge is met, and a face's region then refuses** (the third
read of PR 11018). Of 52,000 whole rays at ε 1e-9 about 13 bodies, 8 that main
reads are lost so, all beside a spiric of a torus cut flat: the edge is met, and the
torus's own region read refuses, `SpiricClear` on 6 and `SpiricOn` on 2. The other
crossing is far along the ray. A crossing of the torus 10 to 12 ε from the edge has a
lower bound of 9.2 to 9.96 ε, so it reads in band of the edge. Main's answer is right
on each. The other 40 lost there: 36 marked as above, 3 that pass 10.06, 10.08 and
10.54 ε off and are refused on the carrier's lower bound (`CarrierRead::Clear`), and 1
whose search does not settle, 16.4 ε off at a sine of 9.5e-5.

**Main read it by luck.** Its search stopped short of the edge, read it clear, and
let each face answer for itself. The answer was right. The ray is in band of the
edge, so no face can say whether it holds its crossing there.

## What the text asks

`[coincidence.booleans]`: "A ray that meets an edge within the band counts half a
crossing for each face the edge bounds." So this ray should count, a half for the
plane and a half for the torus's far crossing, and it comes to the right count:
beside the edge the two faces are a wedge, and the ray leaves by one or the other.

**Why it does not.** A met edge stands for a crossing only where that is in band of
the edge or of the passage, or where the face holds it and the ray reaches it in
band of the carrier (`solid_contain::ray_crossings`). The guard is there for a
wrong side: a ray shallow to a face can pass another edge of it first, and the far
crossing is then not this edge's (the first review of PR 5697, a bored prism that
read `In` from outside).

## Done

When a met edge stands for a far crossing that the ray reaches with no other edge
of that face between, which is a reading that does not exist yet, and the guard's
row stays green. A whole point loses nothing meanwhile: its next ray answers, and
none of 240,000 points changed.
