---
id: the-inflection-ruling-box-refuses-budget-on-26-asks-untraced
kind: issue
title: The box along an inflection ruling refuses Budget(Depth) on 26 gate asks once a lone curve's part is cut, untraced
status: open
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

Measured by the probe pair of
`plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell`
(2026-12-10). The gate's ask was logged and passed
(`embedwalk/budget-remeasure-instrument`'s hook) on main `1d2cc6898b`
(probe run 48551287210) and with that row's fix, PR 8904 (run
48551296845).

`sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_an_inflection_ruling`
asks 454 solids, 350 of them `Embedded` on both. On main, 32 refuse
`Budget(Depth)`; with the fix, 26 do. All 26 are Plane/Plane except
`6v1`/`10v5`, which is Cylinder/Plane:

| pair | asks |
|---|---:|
| `2v1`/`14v1` | 4 |
| `5v1`/`10v5` | 4 |
| `6v1`/`10v5` | 4 |
| `9v3`/`10v3` | 4 |
| `11v7`/`12v3` | 2 |
| `2v1`/`16v1` | 2 |
| `2v1`/`9v5` | 2 |
| `5v1`/`8v5` | 2 |
| `5v3`/`12v3` | 2 |

The faces sit along a concave arc, so both flankers are tangent to the
box face and curve to opposite sides of it. No pair is traced: not its
cells, not what `parted_on_faces` read, and not whether it is the
line–arc vertex cell of
`work/embedcorner/a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path.md`
or another reading.
