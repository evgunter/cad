---
id: no-scene-models-on-an-imported-part
kind: unit
title: No scene imports a STEP part and then models on it
status: closed
opened: 2026-12-26
closed: 2026-12-26
branch: demos/imported-part
priority: P1
cost: M
pr: 11468
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). Import is used to read our own files back (`demos/tour/src/lib.rs`) and to draw other people's (`demos/wild`). Nobody cuts, drills, measures or fits anything to an imported body, which is what a person imports a part for: an adapter plate for a bought bracket, a case round a board. Whether a boolean holds on such a body is not known, and a refusal is a finding.

The EXPORT program has a question open with Ev on how a document holds an imported file (PR 11360), so this scene works on the kernel's bodies until that is answered.

## Closed (2026-12-26)

The tour's `bearingplate` stop (`demos/tour/src/bearingplate.rs`) imports the
NEMA 17 bracket, reads its flange, makes a bearing plate to fit, drills the two
together for dowels, and checks the fit. It is in `demos/tour`, since it is a
model made through the public API and wants the tour's checks and its ε rows.
`demos/wild` draws files as they come.

**A boolean does hold on an imported body.** A probe tried 73 operations on
the nine files that may be drawn, each a process of its own under a time
limit. Each body that came out was then taken through tier 3′, the volume, the
mesh and STEP out and back. No boolean took over 0.5 s. The volumes on the
bracket were worked by hand and match.

| part | imports | tried | held |
|---|---|---|---|
| `b123d_nema17_bracket` | yes | 25: through and blind holes in either leg, a drill flush at both ends, a pocket, a slot open to the pilot, holes opened out and counterbored on their own axes, a tool on a hole's own wall, the foot cut short, a rib, a filled corner, bosses, plates glued on two faces, a moulded bed and a sealed mould, interference with a touching plate and with a spigot | all, but `min_separation` reads the spigot's gap as [0, 0.76] mm |
| `cq_red_cube_blue_cylinder` (two solids) | yes | 6: each solid drilled, a pocket, a boss, a bar joining the two, both cut level | all |
| `nist_ftc_11_asme1_rb` (a washer with a rounded face) | yes | 10: holes through and blind, a cross hole, a slot, the bore opened out, a peg, two rods under it, a spigot in it | 7. The slot does not export to STEP. The rod of the bore's own radius fails tier 3′. `min_separation` as above |
| `1982_MPR121` | yes | 8: drilled, a mounting hole opened, a window, a chip on top, two cases round it, the fit | all |
| `328_2500mAh_battery` | yes | 4: a tray, a hole, a lid, a gap of 0.3 mm read exactly | all |
| `64_Halfsize_Breadboard` | yes | 5: a tray, a hole, a cut across, a strip on top, a groove filled | all |
| `805_slide_switch` | yes | 5: a housing, a bezel, a hole, a plate glued on, interference with a panel | all |
| `931_OLED_128x32_I2C` | yes | 10: two cases and a mould, holes, standoffs, a cover glass | all, with `min_separation` as above |
| `nist_ftc_09_asme1_rd` | no | — | refused by the snap, as `demos/wild` pins |

A face's plane, and a hole's axis, radius and side, are read by
`topo::face_normal`. The refusals and frictions are rows:

- the slot: `work/export/spiric-step-spline-bound-is-second-order.md`;
- the rod: `work/heldrecords/a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair.md`;
- `min_separation`, and the clearance question between two bodies:
  `work/clear/two-bodies-outside-a-document-have-no-clearance-door.md`;
- everything that needs a document:
  `work/export/a-document-cannot-hold-an-imported-body.md`.
