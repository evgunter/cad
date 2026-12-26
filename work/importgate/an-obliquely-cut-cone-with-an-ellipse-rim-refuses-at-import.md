---
id: an-obliquely-cut-cone-with-an-ellipse-rim-refuses-at-import
kind: issue
title: an obliquely cut Open CASCADE cone, its rim an ELLIPSE, refuses at import: the pole-form meridian reads no crossing of a conic other than a circle
status: closed
opened: 2026-10-29
closed: 2026-12-24
priority: P3
cost: M
---


Found by PR 6007's review (FOREIGN, 2026-10-29); its row is `crates/step-import/tests/review_pole_vertex_probes.rs`'s `an_obliquely_cut_open_cascade_cone_refuses_typed`.

A cone stated Open CASCADE's way (a seam generator to a valence-1 apex) whose base is cut by an oblique plane has an ELLIPSE rim (and OCC states even a coaxial cut that way in the probe's generator). The chart-singularity pass completes the pole form with the seam's half-turn twin and runs it to the first boundary edge it meets; `crossings` (`crates/step-import/src/normalize/singularity.rs`) reads lines and circles only, so the import refuses typed, "a boundary carrier the chart-singularity normalization reads no crossing of" — one of the spec's listed refusals. Main refuses the same files too, earlier, at its LINE-edge gate, so nothing regressed; but an obliquely cut cone is an everyday shape.

To close: a line × ellipse crossing in `crossings` (the generator meets the ellipse's plane at one point; check it lies on the ellipse within the band), with the edge-parameter reading for an ellipse (`param_at`'s eccentric anomaly, the convention `geometry::endpoint_params` already derives) and the sampled-distance arm the pole's reading takes for an ellipse replaced by the same: since PR 6054 that arm is the kernel's (`geom_brep::chart_singularity`, `sampled_near`, refined against the carrier's speed bound), which import cites, and import refuses an ellipse it places a pole or apex inside (`normalize/singularity.rs`, `scan`, an `InsideEdge` on a carrier the pass does not cut) — the closed-form foot belongs in the kernel's `foot`, beside the line's and the circle's. Interop on an everyday shape: P3 by the band definitions.

- 2026-11-02 — moved from FOREIGN to IMPORTGATE by `git mv` when FOREIGN merged into IMPORTGATE, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and FOREIGN had fallen far under it).

- 2026-11-25 — evidence from `lathe/import-wrap-tip` (LATHE): import's pole form is the wrap tip now, so a seam generator ending at a valence-1 apex is adopted as stated and nothing is cut. The probe's two files (slope 0 and 0.2) import with no record and measure their closed form; the row is `an_obliquely_cut_open_cascade_cone_imports_as_stated`. What this row's title names no longer refuses. What still refuses is the shape with no seam: a cone face holding its apex inside an ellipse rim, where the pass mints a wrap edge to the rim (`require_read_carriers`, `foreign_carrier`), and an apex placed inside an ellipse edge (`scan`'s `InsideEdge`). The fix this row describes is unchanged for those.

## Closed (2026-12-24, tracker clean-up): merged into `the-singularity-pass-refuses-boundary-carriers-its-meeting-reader-reads`

The file the title names imports since 2026-11-25 (`an_obliquely_cut_open_cascade_cone_imports_as_stated`). What still refused is a face holding its pole or apex inside an ellipse boundary, the gate that row lifts.
