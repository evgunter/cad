---
id: a-thread-wall-under-ten-micrometres-wide-costs-more-triangles-than-its-fits-chart
kind: issue
title: A thread's wall under about 10 um wide takes more triangles than on its fit's chart
status: open
opened: 2026-12-27
priority: P3
cost: M
---

A leaning wall's cells are held to `√8` long for their breadth
(`crates/mesh/src/nurbs_cert.rs`, `true_aspect`), where a wall on its own chart
is allowed 16 (`ASPECT_CAP`). On a very narrow wall the shape binds and not the
sag, so it takes more columns:

| M6, at δ 1 mm | on the fit's chart | leaning |
|---|---|---|
| 1 µm crest | 4,276 triangles, 33 ms | 32,218 triangles, 293 ms |
| 0.3 µm crest | not measured | 320,000 triangles, 28 s |

The two are level near a crest of 8 to 10 µm at δ 1 mm, and at 1 µm at 0.1 mm.
No thread that is cut or printed has such a crest, but a section with a stray
short leg does.

What limits the aspect at `√8` is that the rolled-flat plane squares no cell, so
the whole aspect is residual (`crates/mesh/README.md`, "The sizing rule"). A
mend would let a narrow wall have longer cells where the certificate still holds
over its slivers.

Found by the review of PR 11924. The probes are on
`newverbs/review-thread-mesh-kqwzdp-probes`.
