---
id: an-edgeless-spindle-sheets-reach-from-below-stops-at-its-lone-vertex
kind: issue
title: A spindle sheet face with no boundary edge reads its tangent plane's reach from below at its lone vertices, not its carrier's farthest point
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Found by the second fix pass of the link's departure unit (PR 8333, MAJOR B.1). `cover::face_reach_below` (`crates/topo/src/cover.rs`) reads a face whose boundary holds no edge off its carrier, through `cover::carrier_far_point` (the same file), whose point `cover::point_reach` measures: a sphere's farthest point `|p − c| + r` and a torus's `√((ρ + R)² + h²) + r`. Every other kind falls back to the farthest of its lone vertices. Of those, the one closed carrier a whole face can be is a spindle or horn torus's sheet (`geom::Surface::Spindle`), whose apex points are its lone vertices. Its farthest point from a touch is not at either apex in general, so a touch near one apex reads its tangent plane's arm short by the apex's nearness. That is the class row D-R1 measured on a whole ball (the refused window `escalate / gap`), on that kind.

Wanted: the sheet's farthest point from the pivot (the outer tube circle's far side, clipped to the sheet's arc of the tube), or the farthest of points evaluated on it as a bound from below, in `carrier_far_point`; and a row of a box edge off a spindle sheet near its apex.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
