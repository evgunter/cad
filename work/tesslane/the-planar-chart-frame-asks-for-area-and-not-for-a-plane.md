---
id: the-planar-chart-frame-asks-for-area-and-not-for-a-plane
kind: issue
title: The mesher's planar chart frame asks whether a loop fixes a plane by twice its area over its reach, which is not a distance
status: open
opened: 2026-12-23
priority: P3
cost: M
---

`crates/mesh/src/planar.rs`, `chart_frame`, asks whether a planar face's
outer loop fixes a plane. It holds the loop's Newell sum over the
distance to its farthest point from the walk's first, `2A/reach`, against
ε, as the length of the normal that `RigidMotion::gram_schmidt` is given
(`CHART_FRAME`, axis `U`). That is a width averaged over the loop, and
not the distance of any point, so by DESIGN `[intrinsic.epsilon]` it
decides nothing against ε.

**I know of no real thin face that it refuses.** On random simple
polygons of 3 to 7 corners, from every starting corner (621,316
readings), `2A/reach` was never less than the least distance from a
corner to an edge that does not hold it, and it equals that distance on a
triangle walked from an end of its longest side. So a loop whose corners
all stand definitely off its other edges reads definite.

**What it gets wrong is the question.** A bent corridor less than ε wide
has points metres off any one line, so they fix a plane, and it is
refused as if they did not. The answer it stands in for is a distance:
whether the loop's points lie within ε of one line. Whether a sliver face
is to be tessellated is not this site's to decide.

A wrong answer here tilts the chart's frame, so this is not a sign to
take alone.

Read, and not run, but for the polygon check above. Found by the census
on `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`
(2026-12-23), which leaves this site out: it asks how well a direction is
determined, and not which way a loop winds.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
