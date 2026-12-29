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

How a document holds an imported file is ratified (`[import.document]` and `[import.revision]` in `docs/DESIGN.md`) and not built yet (`work/export/a-document-cannot-hold-an-imported-body.md`), so this scene works on the kernel's bodies.

## Read 2026-12-26 (nothing run)

By type nothing stands between an import and a boolean. `StepImport::Solid`'s `body` is documented as arriving finished (`topo::AtRestBody`), with `topo::validate_geometric` passed on it, and `topo::subtract` (`crates/topo/src/boolean/ops.rs`) takes two bodies of one finished type. So the scene is a direct call on what `import_step` answers, once its `Solid` variant is matched.
A search of `crates/step-import/tests` for a boolean on an imported body found none: the ones in `hollow_bodies_round_trip.rs` and in `one_record_forms_its_sets_first.rs`'s `glued` build the body first and then export it. Whether one holds is still open.
To start from: `demos/wild/src/main.rs` already imports other people's files through `import_step` with `ImportOptions::default()`.

## Closed (2026-12-26)

The tour's `bearingplate` stop (`demos/tour/src/bearingplate.rs`) imports the
NEMA 17 bracket, reads its flange, makes a bearing plate to fit, drills the two
together for dowels, and checks the fit. It is in `demos/tour`, since it is a
model made through the public API and wants the tour's checks and its ε rows.
`demos/wild` draws files as they come.

**A boolean does hold on an imported body.** A probe tried 73 operations on
the eight files that may be drawn and that import, each a process of its own
under a time limit. Each body that came out was then taken through tier 3′, the volume, the
mesh and STEP out and back. No boolean took over 0.5 s. The volumes on the
bracket were worked by hand and match.

- **What was tried**: holes through, blind, coaxial with a hole and flush at
  both ends; pockets, slots and level cuts; ribs, bosses, plates and lids glued
  on; beds and sealed moulds round the part; interference with a part that
  touches and one that fits inside.
- **On which**: the bracket (25 operations), the CadQuery cube and cylinder
  (6), the NIST washer `nist_ftc_11_asme1_rb` (10), and five Adafruit parts,
  the MPR121 (8), the battery (4), the breadboard (5), the switch (5) and the
  OLED board (10). `nist_ftc_09_asme1_rd` refuses at import, as `demos/wild`
  pins.
- **What failed**: two operations on the washer (below), and `min_separation`,
  which reads no useful lower end on a spigot in its bore.

The probe was a program run once and is not kept, so nothing takes these
counts again. What stays under test is the scene, and each failure is a row
with its own case.

A face's plane, and a hole's axis, radius and side, are read by
`topo::face_normal`. The refusals and frictions are rows:

- the slot: `work/export/spiric-step-spline-bound-is-second-order.md`, closed
  the same day by a new spline, on which the slot was not tried again;
- the rod: `work/heldrecords/a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair.md`;
- `min_separation`, and the clearance question between two bodies:
  `work/clear/two-bodies-outside-a-document-have-no-clearance-door.md`;
- the faces beside a face: `work/topo/a-faces-neighbours-have-no-public-door.md`;
- everything that needs a document:
  `work/export/a-document-cannot-hold-an-imported-body.md`.
