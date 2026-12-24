---
id: mate-and-pose-forwarders-the-census-does-not-weld
kind: issue
title: The mate, pose, part, transform and motion refusals NodeErrorKind forwards are not welded to their arms in the feature-tree census
status: open
opened: 2026-10-19
priority: P4
cost: M
---


Found by the STYLE review of PR 5407, which welds the feature-tree
census (`every_forwarded_arm_has_a_row` in
`crates/editor-core/tests/refusal_concision_chains.rs`) to the
editor-core refusals `NodeErrorKind` forwards. `forward` cites this row
(`UNWELDED_HELD`) for three arms on mate and pose ground:

- `Mate` forwards `mate::MateFault`, twelve arms, rendered by `mate()`'s
  own list;
- `SpaceMismatch` carries two `mate::Space` values (rows
  `WorldAndLoose` and `TwoLoose`);
- `PoseRead` forwards `pose::PoseReadFault`, four arms with one row
  (`NoAxis`).

## Parked on the D10 hold (2026-10-19, WIRE)

Mate and pose are datum and placement ground, held under D10, so
`wire-p4` listed these in `forward` and did not weld them. Parked on
`transform-retires-into-a-placement`, the row whose landing releases
that ground.

## Repair shape

Give `MateFault` and `PoseReadFault` an `f6_variants!` roster each, a
row per arm labelled `{family}/{arm}`, and move their `forward` arms to
`welded(..)`.

## Re-checked after D10 (2026-11-01, WIRE orchestrator)

From the read-only `wirehold-triage` against origin/main 8509df2510. INTENT closed on 2026-10-30, and every trigger this row waited on has fired.

**Still real.**
- `refusal_concision_chains.rs:1249-1251` covers `PoseRead`, `Mate` and `SpaceMismatch`, still unwelded. `MateFault` is at `mate.rs:761` and `PoseReadFault` at `pose.rs:1063`.
- **Path hazard:** the test reds if this file is missing (`:1366-1370`). Any `git mv` must update `:1133-1135` in the same PR.

Moved from WIREHOLD to DOCTAIL on 2026-11-20, by `git mv`, when WIREHOLD merged into DOCTAIL: WIREHOLD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one DOCTAIL carries.

## Merged from `placement-and-part-forwarders-the-census-does-not-weld` (2026-12-24, tracker clean-up)

`forward` (`crates/editor-core/tests/refusal_concision_chains.rs`) also cites a second path, `UNWELDED_PLACEMENT`, for these arms:

- `Part` forwards `parts::PartFault`, whose arms are rendered across three lists that no roster ties: `document_arms`' `parts`, `part_products`, and the viewer's `instance_authoring.rs` for `Unresolved`. Weld over every list, or name in the file the arms that only the viewer renders.
- `Transform` and `Mirror` forward `topo::TransformError`; `Motion` forwards `geom_core::RigidMotionError`.
- `MemberRefused` forwards the `NodeErrorKind` a family's member refused with: one level of the same roster, a recursive forward.

The repair is the same roster per refusal. Point `UNWELDED_PLACEMENT` at this file in the same PR. The test goes red if a cited file is missing, so neither row's file may be moved without it.
