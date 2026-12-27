---
id: a-ripple-within-eps-across-a-short-first-span-reads-as-a-lean
kind: issue
title: A copy of a row off by less than ε leans its wall by the offset over the first span, which the angle's longer reach reads as a crease
status: open
opened: 2026-12-23
priority: P2
cost: M
---

An edge's angle is judged at a reach (`edge_wedge`'s arm) that can be much longer than the wall's first knot span across the edge. Let one wall's copy of a shared row stand off by `δ`, and let its next row of control points stand where it should. Then the wall truly leans by `δ/h` over the first span `h`, though it departs from where it should be by only `δ`. At `δ = ε/2`, `h` = 1 mm and a reach of 0.1 m, that reads as 50 ε: a crease, or no class at all.

**Who meets it.** A file whose control points were rounded coarsely, where two walls should touch. Copies that agree to 1e-15 m read about 1e-4 ε, so a body that this kernel builds does not.

**What to decide.** Whether an angle may be judged at a reach past the stretch over which the wall holds that direction. The reach's rule is C7's (`crates/geom-brep/README.md`).

Found by a designer weighing C7's rule on two copies of one row (PR 9843's question). Computed by hand, not run in the kernel.

**2026-12-23 (BOXFINISH): PR 9727's meter answers most of this, by hand.** Ev asked about it on PR 10036, and the meter is being built as PR 10099: a crease is read by the faces' greatest parting, `max (sin θ·s − ½|κ_rel|·s²)` over the narrower face's run. With only the first row of control points off by `δ` and `s` running over the first span `h`:

- degree 2 across the edge: slope `2δ/h`, second derivative `2δ/h²`, so the parting is `δ`;
- degree 3: `3δ/h` and `6δ/h²`, so it is `¾δ`;
- degree 1: no bend is counted, and the parting is `δ/h` times the run, a crease as before.

The first two are within ε, so no crease. Not run in the kernel: the lane on PR 10036 runs all three. The whole-edge contact reader still takes a crossing at the longer folded arm (a row on PR 10099's branch, `the-contact-reader-decides-a-crossing-at-the-folded-arm-where-the-stations-read-the-parting`), so it may refuse where the stations read a touch. Then what is left of this row is a wall of degree 1 across.

## Run in the kernel (2026-12-23), with PR 10099's meter

A stray of 0.9 ε, a first span of 1 mm, a run of 0.1 m, the wall beside a plane (on PR 10036's branch):

| degree across | the stations | the whole edge |
|---|---|---|
| 1 | a crease, 90 ε | undecided: no class |
| 2 | a seam, 0.90 ε | refused as a sliver |
| 3 | a seam, 0.675 ε | refused as a sliver |

With that meter the stations are right wherever the wall bends across, and no wall is given a wrong class. What is left is the whole-edge reader's crossing, which is `the-contact-reader-decides-a-crossing-at-the-folded-arm-where-the-stations-read-the-parting`'s, and degree 1, where the lean is all there is to read.

## Without the meter (2026-12-24)

The edge rule is on main without PR 10099, and there degree 2 and 3 read a crease as they did before it: `a-curved-wall-whose-first-row-strays-by-less-than-eps-reads-a-crease`, whose cure is that meter. This row keeps degree 1.
