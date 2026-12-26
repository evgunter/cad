---
id: ssi-march-reports-a-collapsed-arm-as-too-close-to-call
kind: issue
title: geom-brep: the SSI march reports a transversality arm decided collapsed as SsiError::Escalated, 'too close to call'
status: closed
opened: 2026-10-08
priority: P3
cost: E
closed: 2026-12-26
pr: 11490
---

(Filed by ENCL, PR 3431: the residue of the SSI half of
`work/encl/certify-collapsed-arm-gates-route-as-the-decision-they-guard.md`,
whose ending half landed there.)

## What

`geom_brep::ssi::march`'s `decide_transversality`
(`crates/geom-brep/src/ssi/march.rs:928-929`) gates the point arm with
`decide_positive("ssi_transversality_arm", ..)` and maps every refusal
to `TraceDecision::TransversalityArm.escalated(cause)`, so an arm the
gate DECIDED zero or negative (a point arm of no length) is an
`SsiError::Escalated`. Its `Display` (`crates/geom-brep/src/ssi.rs:1147-1152`)
reads "ssi: whether the crossing angle's lever arm … is a positive
length is undecided", which is false for a decided arm: the
question was answered, and the answer is that there is no arm.

PR 3431 routed the ENDING: `TraceDecision::ending` now ends
`TransversalityArm` by `CertCheck::TransversalityArm` (a length, through
`geom_brep::DIHEDRAL_ARM`), and the gate's escalation already carries
the decided margin tagged with the refused sign. What is left is the
payload's story.

## Shape

In `decide_transversality`, read the gate's own verdict with
`geom_brep::recourse::Refused::rejected(&cause)` (the march's cause is
the gate's own escalation, never re-quoted, so the tag is the gate's
verdict) and give a decided arm a definite `SsiError` variant that ends
through `CertCheck::TransversalityArm` on `verdict.arm()`, as
certification's `CertifyError::ArmCollapsed` does. A reader that
re-quotes the arm's margin first must keep the gate's verdict instead,
through `geom_brep::LeverEscalation::quoting_reading`, the one re-quote
door, which keeps the verdict and quotes only a reading it pairs with.


## The question's shape (ENCL, PR 4366)

Every other door of the dihedral's arm decision asks it in one clause,
`geom_brep::DIHEDRAL_ARM_CLAUSE` ("long enough, for how its faces
curve, to measure their angle", spelled once and composed by each
door), or answers it definitely in the same words (D4 ¶1 (iv)):
`topo::validate`'s `certify_undecided`, `classify_certify` (for
`CertifyError::ArmCollapsed`) and `WedgeCheck::Arm`'s lead;
`ValidationError::NoDihedralArm`; `CertifyError::ArmCollapsed`'s
`Display`; the boolean's `LeverArm::Seam` subject; and
`MergeCoplanarError::KeptBoundaryUndecided`'s arm reading.
`CertCheck::TransversalityArm`'s word stays a noun for the length ("the
length its faces' angle is measured over"). `topo::validate`'s
`the_dihedral_arm_is_told_in_one_shape` pins them.

`TraceDecision::question`'s `TransversalityArm` arm is the one telling
outside that shape: "the crossing angle's lever arm (the surfaces'
curvature radius, or the feature extent) is a positive length", beside
the shared `DIHEDRAL_ARM` ending. The same test holds it apart, and goes
red when it joins, so the move is one row there. When the definite
variant above lands, ask its question in the shared clause (the march
has a crossing curve rather than a stored edge, so the subject noun may
differ; the clause after it should not), and keep the rendered refusal
within the 75-word budget.

## Note 2026-10-20 (ENCL, PR 5437)

The section above quotes `CertCheck::TransversalityArm`'s word as "the length its faces' angle is measured over", and the clause as "long enough, for how its faces curve". Both have moved. The clause is now "between faces wide enough, for how they curve, to measure their angle". The word is now `geom_brep::DIHEDRAL_ARM_NOUN`, "the width the faces' angle is measured across". `DIHEDRAL_ARM`'s size word, which the ending quotes, is now "width or the gap its faces open". The SSI march's question should take the arm as a width too.

- 2026-11-02 — moved from SSIMARCH to SSIARITH by `git mv` when SSIMARCH merged into SSIARITH, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SSIMARCH had fallen far under it).

**2026-12-24 (tracker clean-up): banded P3.** The refusal is right and its sentence is wrong.

## Closed (PR 11490, 2026-12-26)

`SsiError::ArmCollapsed` tells the decided arm, and it and the escalation
compose `DIHEDRAL_ARM_CLAUSE`; `topo::validate`'s
`the_dihedral_arm_is_told_in_one_shape` holds both.
