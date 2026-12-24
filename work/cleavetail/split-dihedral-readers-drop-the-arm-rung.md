---
id: split-dihedral-readers-drop-the-arm-rung
kind: issue
title: topo: the split's finish and reduce rules drop classify_dihedral's rung, so an arm, undecided or collapsed, refuses as a sliver wedge
status: open
opened: 2026-09-29
priority: P3
cost: M
---

## What

`topo::splitting::finish::describe_section_boundary` (both
`SplitFinishError::DescribeEscalated` arms),
`splitting::neighborhood::classify_neighborhood` and
`splitting::rules`'s `apply_rule_a`, `edge_wedge` and `wall_graze`
(`SplitReduceError::SliverSector`) read only
`geom_brep::LeverEscalation::diag()`, so the dihedral's arm —
undecided, or decided collapsed (`LeverEscalation::collapsed_arm`) —
refuses as a sliver of the wedge rather than as the arm's decision
(`geom_brep::DIHEDRAL_ARM`). The boolean's seam
(`boolean::ops::seam_refusal`) keeps the rung, and does not yet read
the arm's verdict. Found by ENCL's sweep (PR 3431); filed on REACH,
which closed, and carried here with its ground.

## Shape

Keep the rung, end the arm through `DIHEDRAL_ARM` at `Reading::Build`,
and a collapsed arm as a definite refusal.

## The door that exists

A gate's rejection carries the margin the classifier decided, tagged
with the sign it refused (`geom_core::MarginDiag::rejected_sign`;
`geom_brep::recourse::Refused::rejected` reads it as a verdict). A
dihedral or `enters_material` escalation is a `geom_brep::LeverEscalation`:
its `rung` names the arm or the reading, and
`LeverEscalation::collapsed_arm` hands back the arm's verdict where the
gate decided it (ENCL, `work/encl/certify-collapsed-arm-gates-route-as-the-decision-they-guard.md`,
PR 3431). Certification (`CertCheck::TransversalityArm`,
`CertifyError::ArmCollapsed`, `CertCheck::ParamSpanMeter`) and the
validator (`WedgeCheck::Arm`, `ValidationError::NoDihedralArm`) route
through them.

## The boolean seam and merge doors drop the verdict too (ENCL, PR 4366)

`pcurves::seam_reading` and `must_carry_reading` hand on
`(DihedralReading::Lever(escalation.rung()), escalation.diag())`, and
`merge_faces::DihedralReading::Lever` carries a bare `LeverRung` too, so
an arm the gate decided collapsed reaches `seam_refusal` and
`MergeCoplanarError::KeptBoundaryUndecided` as an undecided escalation.
`BooleanError::of_lever_rung(gate, read, rung, diag)` takes parts, so its
signature cannot carry the gate's verdict either. The design point for
the repair: carry the escalation whole, as
`DihedralReading::Lever(geom_brep::LeverEscalation)`, so
`LeverEscalation::collapsed_arm` stays reachable at every door that ends
the reading, and route a collapsed arm as the definite refusal it is.
`BooleanError::of_lever` takes the whole escalation but delegates to
`of_lever_rung` with its rung and diag, so it drops `collapsed_arm` too:
`boolean::sectors`'s two lever-arm readers, `side_code` (`enters_material`) and
`tangent_relative_side` (`enters_material_order2`), route a collapsed arm
as an undecided one.

## Slate triage (2026-10-26, CLEAVE)

- Banded P3: a collapsed arm refuses as a sliver, not as the arm's decision: library usability: the refusal names the wrong cause, recourse or payload, P3 by `work/README.md` Priority.
- Priced `M`, the effort the body describes.
- Moved to HONEWORD (`work/honeword/`) by `git mv`, id and body unchanged: whose charter is split and boolean refusal text, payloads and endings. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Moved from HONEWORD to CLEAVETAIL on 2026-11-20, by `git mv`, when HONEWORD merged into CLEAVETAIL: HONEWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CLEAVETAIL carries.

## What is left (2026-12-24)

The Boolean's seam keeps the arm's rung now (`MustCarryRung::Arm` in `boolean/ops.rs`), and the split's `SliverSector` carries a `SectorReading`. The split's readers still build it as `SectorReading::Escalated(diag)`, without the rung, and `BooleanError::of_lever` still hands on only the rung and the diagnostic, so a collapsed arm is still told as an undecided one.
