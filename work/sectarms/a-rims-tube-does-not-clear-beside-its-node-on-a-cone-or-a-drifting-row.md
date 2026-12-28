---
id: a-rims-tube-does-not-clear-beside-its-node-on-a-cone-or-a-drifting-row
kind: issue
title: A rim within ε of its partner refuses on the tube beside its node, on a cone or torus off all along and on a row that drifts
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
of both surfaces. The verdict is the same at `+d` and `−d` everywhere.
Slopes are the wall's at the rim's far end; "at a uniform offset" is the
wall ±0.3 to ±0.97 ε off along the whole rim.

| pose | slope | ε |
|---|---|---|
| cone, at a uniform offset | 0.2, 0.02 | 1e-6, 1e-9, 1e-12 |
| torus of minor radius 0.08 m, at a uniform offset | 0.2 | 1e-6, 1e-9, 1e-12 |
| the row's offset growing linearly along the rim from the node, every partner | 0.2, 0.02 | 1e-6, 1e-9, 1e-12 |
| the same, sphere from 0.6 ε | 1 | 1e-6, 1e-9, 1e-12 |
| the same, torus | 1 | 1e-6, 1e-9, 1e-12 |
| sphere, cone, with no offset too | 0.02 | 1e-6, 1e-9 |
| sphere on its wall, the tangent end last | 0.02 | 1e-12 |
| torus, with no offset too | 0.02 | 1e-6, 1e-9, 1e-12 |
| torus, with no offset too | 0.2 | 1e-6, 1e-9 |

These certify, on the same fixture and at each of the three ε, on either
side up to 0.97 ε: the cone at slope 1 and where it crosses all along; the
cone at 0.2 with the offset at the rim's far end alone; plane and cylinder
at every slope at a uniform or a far-end offset. The torus does at slope 1
and crossing all along.

A refusal at slope 0.02 takes 2 to 4 s at 1e-6, 5 to 13 s at 1e-9 and 13 to
20 s at 1e-12 (opt 3). Turned
pairs refuse the same way and have their own item
([limb-threes-chart-tube-refuses-a-turned-pair-it-certifies-on-the-axes](limb-threes-chart-tube-refuses-a-turned-pair-it-certifies-on-the-axes.md)).

The table was measured on 2026-12-23, before PR 10021's last changes to the
tube came in. With them the torus's refusals at slope 1 and crossing all along
at 1e-6 went away, and the rest has not been read again.

## What is known

One cause is found and fixed on that branch. A side's distance from a cone
or a torus divides the form by a bound read over the row's whole control
box. A quarter rim's box reaches the partner's axis, so the distance read
2 times too long on the cone and 14 times on the torus, and refused walls
within ε. It is now read piece by piece along the side. The refusals above
are what is left after it.

None of those is traced. For the drifting row the arithmetic says the node
stands farther than ε from the rim's end: a row off by `d(s)` has a slope
`d'` along the rim there, which moves the node by `d'` over the rate the
wall's slope grows at. That is the case of
[a-partner-slid-along-the-rims-tangent-at-its-node-refuses-on-the-tube](a-partner-slid-along-the-rims-tangent-at-its-node-refuses-on-the-tube.md).
A uniform offset has no such drift on a plane, a cylinder or a sphere,
which certify, so the cone's and the torus's have another cause.

## What would close it

First a trace of the cone at slope 0.2: which reading at the end, or which
window past it, does not clear. Then the reading or the node box it asks
for.
