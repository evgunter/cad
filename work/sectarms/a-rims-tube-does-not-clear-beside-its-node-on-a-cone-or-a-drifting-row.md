---
id: a-rims-tube-does-not-clear-beside-its-node-on-a-cone-or-a-drifting-row
kind: issue
title: A rim within ε of its partner refuses on the tube beside its node, on a cone off by any amount and on a row that drifts
status: open
opened: 2026-12-23
priority: P2
---


Found building the rule that takes a row within ε as the edge
(`sectarms/a-row-within-eps-is-the-edge`, 2026-12-23), with a probe over the
fixture of `crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs`: a
quarter rim that is its spline wall's own row, tangent to the wall at one
end, slopes 2e-2 and 0.2 at the other.

## What happens

Each of these refuses on `TransversalityTube`, though the rim lies within ε
of both surfaces:

| pose | slope | ε |
|---|---|---|
| cone, the wall ±0.5 or ±0.9 ε off it | both | 1e-6, 1e-9, 1e-12 |
| cylinder, the row's offset changing linearly along the rim from a node (0 to ±0.5 ε, 0.5 to −0.5 ε), a node at both ends | both | 1e-6, 1e-9, 1e-12 |
| sphere and cone, the wall on them | 2e-2 | 1e-6 |
| sphere, the wall off it | 2e-2 | 1e-6, 1e-9 |
| sphere, the wall on it, its tangent end last | 2e-2 | 1e-12 |

The refusal takes 10 to 20 s at 1e-9 and about 50 s at 1e-12 (opt 1). The
base refuses the same poses at 1e-6. Turned pairs refuse the same way and
have their own item
([limb-threes-chart-tube-refuses-a-turned-pair-it-certifies-on-the-axes](limb-threes-chart-tube-refuses-a-turned-pair-it-certifies-on-the-axes.md)).

## What is known

None of these is traced. For the drifting row the arithmetic says the node
stands farther than ε from the rim's end: a row off by `d(s)` has a slope
`d'` along the rim there, which moves the node by `d'` over the rate the
wall's slope grows at. That is the case of
[a-partner-slid-along-the-rims-tangent-at-its-node-refuses-on-the-tube](a-partner-slid-along-the-rims-tangent-at-its-node-refuses-on-the-tube.md).
A cone offset by a constant has no such drift, so it is a different cause.

## What would close it

First a trace of the cone: which reading at the end, or which window past
it, does not clear. Then the reading or the node box it asks for.
