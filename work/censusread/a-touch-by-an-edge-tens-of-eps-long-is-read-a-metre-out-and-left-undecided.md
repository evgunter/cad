---
id: a-touch-by-an-edge-tens-of-eps-long-is-read-a-metre-out-and-left-undecided
kind: issue
title: A sound touch by an edge or on a ledge tens of ε wide is left undecided: the reading mixes scales
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by the recheck of PR 11081, whose probe is
`crates/sweep/examples/rsprobe.rs` on `censusread/record-sides-review-probe`:
`rsprobe spike 1 <seed>` at ε = 1e-9, a block and a tetrahedron on its tip,
exactly sound, made one body by the kernel's own union.

**Who refuses.** The census, on a body that the gate built. The union's
records state every meeting, and before a record was read for its sides the
census took them at their word. Assembled without a record, the same pairs
were undecided then too.

**The cause, seeds 42, 171 and 231.** The reading mixes two scales
(`link::cleared_fan`, `rest::judge`). A ray is fixed by a real end of an edge
40 to 300 ε away. The other solid's face about the point is a fan of points
about a metre out, and is cut where that ray meets it (`Link::cut_at`). There
the ray's direction is off by its own rounding times the ratio of the two
lengths, up to hundreds of ε. So a cut that should lie on both of the edge's
faces lies on neither, and the pieces beside it read in band.

**The cause, seed 17.** An edge lies in a face for 137 ε and leaves it over
the rim of a ledge 12 ε wide. The touch is read at the middle of that stretch
(`census::touch_reading`), 6 ε from the rim, where the face has no radius that
the band can tell from none. This one no scale mends: the reading has to take
the face past the rim into the same link, or read the stretch from its ends.

**Why it is not simply read near by.** A rest read only inside the ball the
faces fill would be false: an edge that dips under a plane at a slope of a
hundredth reads on that plane as far as 100 ε out, and pierces it at the point
itself. The ends of the edges have to be read where they are, and the faces'
fans where the rays that cut them are still known.

What is asked: seeds 17, 42, 171 and 231 read clean, with no overlap deeper
than the band passing `rsprobe spike` and `prof` (each prints the depth by
half-spaces alone).
