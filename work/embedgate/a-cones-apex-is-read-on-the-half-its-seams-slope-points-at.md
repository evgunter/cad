---
id: a-cones-apex-is-read-on-the-half-its-seams-slope-points-at
kind: issue
title: Tier 3 prime reads a cone's apex on the half its seam's spline points at, so a body through its own bottom passes
status: closed
opened: 2026-12-28
closed: 2026-12-28
priority: P0
cost: H
---

## Finding

`rest::apex` (`crates/topo/src/link/rest/apex.rs`, `whole_nappes`) chose the
half of the double cone that a face lies on from the direction its first edge
leaves the apex by. An edge on a spline has no certified direction there: its
certificate bounds where it lies, within ε. On a wide cone the two halves are
close to one plane, so a small lean is enough to point at the wrong one.

Two solids of one shell each, on main at `ac81a5ccb30`, at ε 1e-9 and 1e-6. The
cone's half-angle is 1.4 rad (80.2°), its height 0.1, and its seam a cubic
spline that is on its ruling but for a last stretch of a few ε, over which it
strays 0.4 ε at most and by which it leaves the apex 14° off. Its slope changes
halves 9.8° off. Tier 3 passes both. Tier 3′, with the apex on the face on record:

| Body | Seam straight, or 6° off | 14° off |
|---|---|---|
| **The pit.** A block 0.1 high with the cone cut from its top, apex on its bottom. Valid. | passes | **refused**, `BoundaryCrossesItself` |
| **The hanging chamber.** A block with a chamber that goes out through its bottom by a neck, wide below, and comes back up to the bottom's underside by the cone as a spire. It crosses itself. | refused, `BoundaryCrossesItself` | **passes** |

Both bodies are built in `crates/topo/src/census/apex_seam_rows.rs`.

**The chamber is caught by its apex alone.** The neck's wall leaves through the
bottom, and has no seam, so no edge pierces a face, and tier 3′ does not look for
that crossing. With the spire taken away it passes tier 3′ whatever the seam. That
is [tier-3-prime-passes-a-blind-holes-end-that-stands-through-a-blends-cylinder-wall](../censusread/tier-3-prime-passes-a-blind-holes-end-that-stands-through-a-blends-cylinder-wall.md),
ruled the at-rest gate's.

**No door of ours is known to make such a seam**, by reading. A revolve's and a
cone's own seam is a line. The STEP import takes every spline that certifies
within the file's ε of a line to be that line (`step-import/src/recognize_curve.rs`),
and a spline left on a cone to its apex has no chart image there
(`CertifyError::ChartImageUnavailable`), so it refuses. A body built through the
API's own edge door, which states its image as a net, holds one.

## Closed 2026-12-28: the half is where the face's corners stand

PR 12063. `census::tangent_sectors` reads it by `offset_nappe::face_nappe_reading`,
and `rest::apex` draws the ruling it reads with off the cone. Both bodies read
rightly with the seam up to 14° off, with the cone's axis run either way
(`census::apex_seam_rows`). Left over:

- [a-nappe-in-two-corners-with-a-spline-between-them-is-refused](a-nappe-in-two-corners-with-a-spline-between-them-is-refused.md);
- [the-booleans-readers-of-a-cones-apex-take-its-half-from-an-edges-slope](the-booleans-readers-of-a-cones-apex-take-its-half-from-an-edges-slope.md).
