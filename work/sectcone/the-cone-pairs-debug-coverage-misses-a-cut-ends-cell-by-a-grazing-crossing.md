---
id: the-cone-pairs-debug-coverage-misses-a-cut-ends-cell-by-a-grazing-crossing
kind: issue
title: the cone pair march's debug coverage finds a cut end's cell by a grazing crossing in no tube, a ball within 1e-4 of a loop's farthest point
status: open
opened: 2026-12-22
priority: P2
cost: M
---


Found by `sectcone/grazing-cut-end` (item
`a-cut-end-near-a-grazing-crossing-lies-on-two-branches-within-their-pads`)
while it walked balls closing on a loop's farthest point from their
centre.

## Measured

`ssi::march_cone_ruled`'s debug coverage (`crates/geom-brep/src/ssi.rs:4094`,
`pair_section::ruling::coverage`, `ruling.rs:2993`) asserts, before the
carry reads anything:

```
the ruling angle's cells Err([1.9634954084936207, 1.9634954085850531]) hold meetings inside the ball the march ends at and in no found branch's tube: the count missed a component, or a tube is not its branch's
```

on these poses, both operand orders unless named, at ε `1e-9` and `1e-12`
(at `1e-6` each reads in band first):

| pose (the unit cone against) | ball | the cell |
|---|---|---|
| the rod of `cone_pair_section`'s bite (radius `0.4` about `(0, 1.3, 1)` along `x`) | about `(0.15, 1.2, 1.1)`, radius `0.6881160224 − 1e-4` and `− 1e-5` | `[1.96349540849, 1.96349540859]` (its low end `5π/8`) |
| a rod of radius `0.42` about `(0.1, 1.25, 1.05)` along `(1, 0.25, −0.15)` | about `(0.05, 1.2, 1.0)`, radius `0.6958852430 − 1e-5` | `[2.06167017892, 2.06167017901]` |
| the narrow cone (apex `(−5, 0, 2)`, axis `x`, half-angle `0.2`), the cone first | about `(2.10, 0.03, 2.37)`, radius `2.0135501231 − 1e-5` | `[6.08683576633, 6.08683576642]` |

Each radius is the loop's local farthest distance from the centre (read
off the carried loop's samples) less the offset, so the loop leaves the
ball over a stretch about `√(2·offset·ρ)` long. Every cell is a floor
cell `9.1e-11` wide. The same assertions on main `42a7c0d1837` (hosted
probe 51148534347, default ε; 51148541383 at `1e-12`: the same cells),
so they are no part of the grazing cut-end unit, which reads only after
the march. The narrow cone's other order desyncs there and carries on
that unit's branch.

Not read here: whether the tube misses part of the section by the
crossing (a missed cover, which the assertion exists to catch) or the
coverage reads a floor cell's meetings, near tangent to the ball's
sphere, inside the ball where the tube's end box stops at the march's
end.

Reproduce: the poses above in `crates/geom-brep/tests/cone_pair_section.rs`,
`built` then `carry(Some(SsiLane::marched()), band())` with debug
assertions on.

## Two cylinders as well

From IMPORTGATE (2027-01-02, the review of PR 12424): two cylinders meet the
same assertion, in `march_cylinder_cylinder`'s coverage, by a graze of about
1e-6 m at ε 1e-9. Both operand orders panic, on main (7be8f2974de) and on that
PR alike, and in a release build too, since the release profile keeps debug
assertions. The pose is `r12424_draw cc 5021 1 1 0 1e-6`, with the probe
`review/PR-12424/probes/r12424_draw.rs` on branch
`importgate/review-region-bounds`. Not read: whether the match after it refuses
the pose by name where the assertion is off.
