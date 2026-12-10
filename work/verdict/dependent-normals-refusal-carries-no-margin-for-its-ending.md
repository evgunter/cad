---
id: dependent-normals-refusal-carries-no-margin-for-its-ending
kind: issue
title: blend: UnsupportedCorner(DependentNormals) carries no margin, so its band-decided Zero arm cannot offer the valued tighten its in-band sibling does
status: closed
opened: 2026-10-01
priority: P3
cost: E
parent: blend-payloads-outside-the-margin-family
rides_with: blend-payloads-outside-the-margin-family
closed: 2026-12-09
pr: 8814
branch: verdict/blend-payloads
---


(BAND implementer, from `band/recourse-tables-decide-per-tag`.)

## What

`battery::corner_config` refuses a decided-Zero
`fillet3_corner_independence` as `BlendError::UnsupportedCorner {
corner: CornerConfig::DependentNormals, .. }`, which carries the tag and
the policy and no margin. Its recourse is now the decision's own lever
(`FILLET3_CORNER_INDEPENDENCE_RECOURSE`, via `CornerConfig::recourse`),
shared with the in-band arm as D4 ¶1 (iv) asks — but the in-band arm
ends through `BlendDecision::recourse`, which on a margin inside the
zero band but nonzero adds the valued "if this spread of the face
normals is intended, tighten the tolerance below m/K", and the definite
Zero arm cannot: the margin it was decided on is not in the payload.

D4 ¶1 (i) names the decided-Zero arm of a decision that passes on a
positive sign as band-decided, so it owes the same valued conditional.

## Repair shape

Carry the `ClassifiedMargin` on the `DependentNormals` refusal (a field
on the tag, or on `UnsupportedCorner`), and end it through
`BlendDecision::CornerIndependence.recourse(margin.arm())`, as the
other definite arms now do.

- 2026-11-02 — moved from BANDRULE to BAND by `git mv` when BANDRULE merged into BAND, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and BANDRULE had fallen far under it).

## Closed

PR 8814 (`verdict/blend-payloads`). `UnbuiltEnd::DependentNormals`
carries `margin: Option<ClassifiedMargin>`. `battery::corner_independence`
fills it. The corner chart's frame raiser (`build::corner_frame_refused`)
cannot fill it, because `UnitVec3Error::Degenerate` hands back no
reading; that consumer is now evidence on SCALAR's
`unit-direction-doors-drop-the-decided-margin-of-a-zero-length`. A
decided tag ends through `BlendDecision::CornerIndependence.recourse_with`,
led by its own size-free lever, which adds the valued tighten on a
decided Zero that shows a size. `trio_corner_independence` pins this.

Fix pass (same PR): the tag now ends on the decision's own lever,
`FILLET3_CORNER_INDEPENDENCE_RECOURSE`, as the repair shape asked.
`FILLET3_DEPENDENT_NORMALS_RECOURSE` is retired, because D4 ¶1 (iv)
gives a proved zero its in-band sibling's story. `trio_corner_independence`
asserts the whole lever on both arms, and pins the reading at r = 0.5.
`recourse_tests::a_decided_dependent_corner_offers_the_tolerance_that_decides_it`
pins the offered "tighten the tolerance below 5e-13 m" beside the
floor note.
