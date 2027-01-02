---
id: the-torus-vessels-tess-budget-rows-want-a-re-cut
kind: issue
title: torusvessel's and torusvesselcup's tess-budget rows want a re-cut: 20 and 19 faces in the baseline, 14 and 13 in the tour
status: closed
opened: 2026-12-26
priority: P2
cost: E
closed: 2027-01-02
pr: 12497
---


Filed by DEMOS (PR 11640, 2026-12-26). `docs/tess-budget-data/tess-budget-baseline.csv` holds both bodies from before a full revolve swept each curved wall as one face. Measured on main `687c5922320`, at the δ the tour draws them at:

| scene | baseline | main |
|---|---|---|
| `torusvessel/torusvessel` | 20 faces, 2784 triangles | 14 faces, 2776 |
| `torusvesselcup/torusvesselcup` | 19 faces, 2788 triangles | 13 faces, 2780 |

The two halves of each round wall are one face: the outer band's 594 and 594 triangles are one face of 1188, and the cavity's 520 and 520 are one of 1040. The faces' order moved with it: the sealed vessel's face 0 is a torus in the baseline and a plane now. So the gate's per-face join, which is by ordinal, should call both scenes changed at their first faces; that was read from the lint's rules and not seen. No growth: the totals are within a third of a percent.

`demos/tour/src/torusvessel.rs` is right as it is: its own censuses hold 14 and 13 faces.

## Owed

Re-cut the baseline (`docs/TESS-BUDGET.md`, "Re-cutting the baseline"). `lily-tess-budget-rows-want-a-re-cut` and `the-teapot-vessels-tess-budget-rows-want-a-re-cut-at-its-sphere-face` want the same sweep. None of these faces is sized, so of what `tools/tess-lint/tests/baseline_census.rs` pins, the rows (−12), the triangles (−16) and the pairs across every row move.

## Closed (2027-01-02, PR 12497)

Re-cut from a sweep of main `b5d6abb9d5`: 14 faces and 2776 triangles, 13
and 2780, with the round walls at 1188 and 1040, as measured above. The
gate printed both as notes, and not as findings.
