---
id: a-cone-face-whose-whole-height-is-within-the-band-of-its-apex-reads-a-far-point-inside
kind: issue
title: A cone face whose whole height is within the band of its apex reads a point far outside it as inside
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Filed by EMBED's `embed/leg-by-the-cones-parallel` lane. It reads the same
before and after that unit.

**What happens.** `RuledFaceRegion::contains`
(`crates/topo/src/ruled_region.rs`), `f64`, band (1e-9, 1e-8), half-angle
89.9°: the strip between two parallels at the slants 3.5e-8 and 1.05e-7 m,
so at most 1.8e-10 m over the apex's level, the face's cone moved 0.9e-9
along its normal under them. Seven points on their ruling at slants from
1e-5 to 1e-4 m, a thousand bands and more outside, read inside. With the
cone not moved, or moved the other way, none does.

**Why**, by reading. Moved so, the apex is past both edges' level, and they
stand on the other nappe by less than the band. The point's nappe is
decided and theirs is not (`reaches_nappe` answers that they may be on it).
Of the four single legs only the ruling toward the apex answers, and it
answers wrong: it crosses the outer edge, and the face's normal there is
read at the edge's point, on the nappe that point falls on, so its side is
the other nappe's.

The face is a few bands across and all of it is within the band of a plane
disc, so no feature a body is asked for holds one. The answer is wrong all
the same, where a refusal would do.
