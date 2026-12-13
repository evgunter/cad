---
id: an-imported-plane-wall-section-on-a-level-row-is-cut-into-a-general-intersection
kind: issue
title: An imported plane × spline-wall section that level_row answers with the wall's own iso is labelled Description::Intersection and cut at its ends, so its row is minted General and the C-prism's reflex inner corner has no reading
status: closed
opened: 2026-12-10
priority: P0
branch: embedsmooth/iso-mint
pr: 8898
closed: 2026-12-12
---


## Finding

Found by the C-prism's design weighing, round 2 (`~/.local/share/cad-work/cprism-fork-designer-1.md`, read from the code, not yet run), after lane iso-mint's probe (`~/.local/share/cad-work/iso-mint-scratch/stop-report.md`) showed the certificate refusing edges 22 and 26 of `c_prism.step`.

- The shared plane × spline-wall section (`plane_wall_section` → `level_row`, `crates/topo/src/offset_derive.rs`) already returns the wall's own exact row at the plane's root (`u* = 0.25000000000000006` for edge 22).
- The section answers with a bare `Curve3`, and `step-import`'s `build.rs` `spline_pair` labels the edge `Description::Intersection`. The edge is then not `whole`, so `params` cuts the row with `split_at` at the edge's computed ends; that cut is where the ~1.2e-14 knot miss comes from.
- The mint then sees a cut carrier, and the seam class (`geom-brep` `pcurve_cache.rs`, `shared_knots`/`shared_weights`) refuses it as a second spline space: `IsoUnsupported`. Uncut whole rows (edges 17, 27) certify. The rim pieces 18, 21 and 23 are the same case.
- So edges 22 and 26 are stored `General`, and the C-prism's reflex inner corner at vertex 12 (chart (0.25, 0.25)) gets no `Use::iso`, which `corner_cut` and the chart clips need.

## What is needed

Where the section's answer came from `level_row`, `spline_pair` states it: `Description::Iso` with an `IsoMap` (fixed `u*`, Own or Mirror), as `cap_row` does, carrier the whole row, uncut. The selector is structural because the curve is known in advance (Ev, the `[ev]` PR of 2026-10-16). Longer term the section's answer type carries the row, so a native boolean keeps the iso too.
