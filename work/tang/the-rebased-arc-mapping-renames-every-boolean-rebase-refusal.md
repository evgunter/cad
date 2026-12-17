---
id: the-rebased-arc-mapping-renames-every-boolean-rebase-refusal
kind: issue
title: The Boolean's moved-edge transversality mapping covers every operator refusal, not only the finish's zip and merge
status: open
opened: 2026-11-30
priority: P3
cost: E
---


## Finding

`impl From<EulerOpError> for BooleanError` (`crates/topo/src/boolean/mod.rs:5476`) reads `chord_join::rebased_arc_tangent` for every `EulerOpError` that a Boolean step raises through `?`. So any `RebasedCarrier` whose certification fails on transversality becomes `JoinError::SectionArcTangent { arc: TangentArc::Moved(edge) }`, whichever step raised it. The doc, and the PR 7906 design, mean only the finish's zip and merge. The same applies to `join_lift`'s conversion (`mod.rs:9684`).

This is latent: the PR 7906 delta check found no pose that reaches it, because operand edges certify when they are built. If one did, the refusal would name a section arc for an edge whose two faces belong to one operand. Since the last pass, the sentence says "two faces" rather than "the parts' faces", so the text stays true. Only the variant's meaning is wider than its doc.

## Done when

The mapping is applied at the finish's zip and merge call sites alone, and the blanket `From` passes `RebasedCarrier` through unchanged. A row pins that one rebase refusal outside those sites keeps its own variant. Alternatively, the doc of `TangentArc::Moved` is widened to say that it names any moved edge.

Found by the PR 7906 delta check (follow-up (b); not done before merge because the lane ran out of budget).
