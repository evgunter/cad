---
id: a-spheres-seam-circle-meeting-an-off-axis-circle-has-no-chart-that-reads-both
kind: issue
title: At a sphere's corner where its seam circle meets an off-axis circle no chart of the sphere family reads both edges, so the off-equator lune's two halves refuse at the both-stuck return
status: dispatched
opened: 2026-12-02
priority: P0
cost: M
branch: embedchart/sphere-corner
refs: [departure-reads-no-curved-corner-off-its-shared-edge]
---


## Finding

Cut from `departure-reads-no-curved-corner-off-its-shared-edge` by its trace, `embedchart/trace-curved-corner` (`80b1c67f5b`, `measure/embedchart-trace-curved-corner.md`, measured on EMBEDCORNER's curve-corner head `8fd9ded998`). The lune hollow with its seam off the equator refuses sphere `7v1` × sphere `8v1` across `12v1` at `departure`'s both-stuck return, at once (main's pin read ~2,700 splits and 9 cells; stuck-typing's tree returns before splitting). Each corner is the seam circle (an `iso` image, shared) meeting an off-axis circle with no chart image, at 85–95° (24 face-sides). No chart of the sphere family reads both: `poses_of` tries no pose where a shared edge is no coordinate line, and `reading`'s chart branch argues no sphere. Needs an image kind for a non-coaxial circle on the line reading, or a chart (a pose) in which both edges are conics; `present_posed` (PR 7113) already reads a sphere's off-axis circle alone in a pose.
