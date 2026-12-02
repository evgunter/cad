---
id: a-spheres-seam-circle-meeting-an-off-axis-circle-has-no-chart-that-reads-both
kind: issue
title: At a sphere's corner where its seam circle meets an off-axis circle no chart of the sphere family reads both edges, so the off-equator lune's two halves refuse at the both-stuck return
status: review
opened: 2026-12-02
priority: P0
cost: M
branch: embedchart/sphere-corner
refs: [departure-reads-no-curved-corner-off-its-shared-edge]
---


## Finding

Cut from `departure-reads-no-curved-corner-off-its-shared-edge` by its trace, `embedchart/trace-curved-corner` (`80b1c67f5b`, `measure/embedchart-trace-curved-corner.md`, measured on EMBEDCORNER's curve-corner head `8fd9ded998`). The lune hollow with its seam off the equator refuses sphere `7v1` × sphere `8v1` across `12v1` at `departure`'s both-stuck return, at once (main's pin read ~2,700 splits and 9 cells; stuck-typing's tree returns before splitting). Each corner is the seam circle (an `iso` image, shared) meeting an off-axis circle with no chart image, at 85–95° (24 face-sides). No chart of the sphere family reads both: `poses_of` tries no pose where a shared edge is no coordinate line, and `reading`'s chart branch argues no sphere. Needs an image kind for a non-coaxial circle on the line reading, or a chart (a pose) in which both edges are conics; `present_posed` (PR 7113) already reads a sphere's off-axis circle alone in a pose.

## Traced and fixed (2026-12-02, `embedchart/sphere-corner`, PR 8049)

**Confirmed on main `2b5af53c6`** (`measure/embedchart-sphere-corner.md` on
`embedchart/sphere-corner-measure`): the lune hollow at 0.4 refuses at the
root cell, both sphere halves `Structural`. The stored chart's
`beside_curve` finds each seam end an unread corner (`corner_of` gives the
seam read and the cap's circle other; `reading`'s chart arm needs the other
edge's `u.curve`, and a sphere's off-axis circle is stored
`Pcurve::Projected`, which has none); no pose reads the shared seam as a
line, so the stored answer stands.

**Fix, on the line reading.** `reading` gives `Reading::Line` for a
sphere's parallel or meridian against a circle off the chart's lines, its
image `OnSphere` (`ChartCurve::Sphere`: point and signed rate per axis),
and `present_line_corner` / `leaves_line` read it as on a cylinder or a
cone, on a rectangle `chart_regular` keeps off the poles. A pose is a
sphere chart too, so a corner whose shared circle is off-axis is read in
that circle's pose the same way; `poses_of`'s `unread_corner` asks the
readings, not lines alone. Both-shared and vertex-alone corners stay
unread (`corner_of`; `vertex_corner`, row
`a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant`).

**Where the image lives is the open coupling**: `OnSphere` encloses the
carrier through the chart's inverse in `injective.rs`, the form the
2026-12-02 decision on `curved-presentation-reads-plane-and-cylinder-images-only`
rejected for curved presentations. Once `embedchart/chart-image` gives a
stored row's box and signed derivative box from `geom_brep`, the sphere
arm reads the stored `Projected` row like every other arm and `OnSphere`
goes; the reading (`Reading::Line`, the pole guard, `unread_corner`) is
unchanged by that.

The lune hollow holds at 0, 0.4 and −0.3, at both scalars, in the
program's five poses (`a_lunes_hollow_holds_across_its_seam_in_five_poses`);
its `Interval` shell, refused at `Departure` on main, now builds
(EMBEDCORNER's `a-lunes-cavity-refuses-its-shell-at-interval`, evidence
added there).
