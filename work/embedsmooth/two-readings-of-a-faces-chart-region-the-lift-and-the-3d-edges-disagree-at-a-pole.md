---
id: two-readings-of-a-faces-chart-region-the-lift-and-the-3d-edges-disagree-at-a-pole
kind: issue
title: The certificate reads a face's chart region from its lift, the walk's window door and cell_region from its 3-D edges; at a sphere's or cone's pole the two differ by a cap
status: open
opened: 2026-12-09
priority: P3
---


## Finding

Found by the two designers weighing the bracket's sphere window (`~/.local/share/cad-work/bracket-fork-designer-{1,2}.md`, 2026-12-09; see `three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced`).

- **The certificate reads a face from its lift.** `injective::face_extent`, `Boundary::extent` and the topo README row "A loop's position in its face's chart" take the face as bounded by its stored chart rows. Under that reading a sphere octant's `u` is exact at its pole corner, and `sheets` → `Missed` reads polar cells outside the lift's `u` range as empty.
- **The walk reads a face from its 3-D edges.** The window door (`cover::bounded_chart_window`, `ChartChannels::of`) and `clearance::cell_region` take the face as the region inside its 3-D edges, which sit the measured allowance `a` off the carrier. Near a pole the face can then hold a cap a few `a` across at any azimuth.
- **The two differ by that cap** wherever a sphere, cone or spindle face has a pole or an apex as a vertex. The touching branch reads the first; the distance branch the second.
- **Several readers of the lift's hull:** `cover::PeriodicChartWindow`, `injective::extent_of` / `Boundary::extent` and `chart_window::face_azimuth_window`. `cover::sphere_window` is a second sphere reader beside the window door.

## What is needed

One definition of a face's region in its chart, read by every door, or a stated reason why the two readings may differ by the cap. Choosing the definition changes what `cell_region` and the certificate read, so it is likely a question for Ev.

## Update (2026-12-23, `boxes/one-chart-window`)

There is no second sphere reader left: `cover::sphere_window` and
`chart_window::face_azimuth_window` are deleted, and the face cover reads
`cover::bounded_chart_window` as the walk does. The lift's hull has two
readers, `cover::PeriodicChartWindow` and the certificate's
(`injective::extent_of`, `Boundary::extent`), and the question between
them stands.
