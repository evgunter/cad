---
id: the-pcurve-mint-error-keeps-a-third-ending-table
kind: issue
title: PcurveMintError keeps a third ending table beside the one decision table, and its Escalated arm carries no decision to read one by
status: open
opened: 2026-11-04
priority: P2
cost: M
---


(PCERT implementer, from `two-decision-tables-for-one-ending`'s sweep.)

## What

`PcurveMintError::ending` (`crates/topo/src/pcurves.rs`) maps each
mint refusal to its ending in its own match, beside the one decision
table (`geom_brep::recourse::Decision`) the certification doors read.
Its arms are kinds the table already writes:

- `Certify` → the nested `PcurveCertifyError::ending` (the table);
- `Escalated`, `NetStretchUndecided` → `not_yet` on the undecided arm
  (the table's `NotYet` is the definite arm's);
- `Band` → `validate::TOLERANCE`, which is `BAND_TOLERANCE_RECOURSE`
  (the table's `Lever(Lever::Tolerance)`; the lever-arm `BandError`
  arm, which the pcurve door ends by its own recourse, is not split
  out here);
- `PlaceholderChart` → `PLACEHOLDER_RECOURSE` (the table's
  `Lever(Lever::Placeholder)`);
- `JointWithoutRoom` → its own lever;
- seven torn arms → `None` (the door's defect).

A new ending kind added to the table does not reach this match, and
the `Band` split already differs.

The at-rest classifier (`classify_pcurve`,
`crates/topo/src/validate.rs`) spells the same arms' endings a second
time beside their reasons, and the two disagree on one:
`JointWithoutRoom` ends in its lever (`JOINT_WITHOUT_ROOM_RECOURSE`) in
`PcurveMintError::ending` but in `NOT_YET_ENDING` at rest. The
classifier's comment says the arm is never produced at rest.

## Repair shape

Outside geom-brep, so not folded by the refactor. Either read the
table through a crate-visible door (its `Lever`/`NotYet` kinds) or
state why a mint refusal ends by a table of its own.

## Now (2026-12-24)

`PcurveMintError::ending` is in `crates/topo/src/pcurves/mint.rs`. Its
placeholder arm is `PendingChart` (`PENDING_SURFACE_RECOURSE`), and `FitGap`
("not yet") and `SingularTurn` (its own lever) joined the match.

## Merged from `pcurve-mint-escalation-carries-no-decision`

`Escalated { half_edge, cause }` is raised by several readings of the loop
walk and carries none of them, so every one ends "not yet" and none can
name its lever or a tolerance. The recourse follows from the decision and
its verdict (`[tolerance.recourse]`), so give the arm a closed decision,
set where each reading is made. Priced M for the two together.
