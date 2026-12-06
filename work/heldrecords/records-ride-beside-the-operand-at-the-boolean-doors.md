---
id: records-ride-beside-the-operand-at-the-boolean-doors
kind: issue
title: boolean_op_with, boolean_placed and nary_boolean take records beside the operand, and a caller can hand fewer than the operand holds
status: dispatched
opened: 2026-11-23
priority: P1
cost: M
branch: heldrecords/records-on-operand
---


Left open by PR 7124 (`embed/records`, 2026-11-23), whose unit
(`a-finished-body-holds-its-contact-records-at-every-door`) lists it
and closes at merge without it.

`BooleanInputs { records_a, records_b }`
(`crates/topo/src/boolean/mod.rs`) and `MemberInputs { records, rank }`
(`crates/topo/src/boolean/nary.rs`) carry an operand's records into
`boolean_op_with`, `boolean_placed` and `nary_boolean` beside the
operand, which is a finished body that already holds them. A caller can
hand `BooleanInputs::default()` for an operand that holds records and
the op carries none; nothing in the types refuses it. The plain doors
(`union`, `subtract`, `intersect`), the evaluator's cut and fold, the
verbs runner, the fold's pairwise judgement and the interference
check's intersection hand the operands' own (`BooleanInputs::of`), and
a mutant that hands default inputs reddens 28 rows; that is a pin, not
a type.

**Owed.** The op reads each operand's records off the operand
(`FinishedBody::records`), and the two structs keep only what is not
the operand's (a member's rank). The slow set's
`three_solids_on_one_line` spells an uncarried fold on purpose
(`boolean_op_with` and default inputs) and needs a spelling of its own
then.

## 2026-12-06 — the doors read records off the operand

Branch `heldrecords/records-on-operand`. `boolean_op_with` and
`boolean_placed` take no records: each reads its operands' own
(`BooleanInputs::of`, now crate-private, at `boolean_placed`).
`MemberInputs` is gone: `NaryMember` and `NaryPlaced` carry `rank`
beside the body, and the fold reads the accumulation's and each
member's records off them. `verbs::Boolean` is `{ op }` and
`verbs::Members` carries `ranks`. The one channel that still carries
records beside a body is internal: the cut by a tool's material hands
the material's list beside its fused body (`nary::cut_by_material`),
which `work/onecopy/a-fold-and-a-scene-keep-a-working-copy-of-records-beside-the-body.md`
already owns.

The uncarried folds (`three_solids_on_one_line::fold`,
`union_flush_onto_edge_contact::fold` with `carry` false, and
`records_cite_their_decision`'s shortest-chain row) are spelled as the
accumulation finished again holding no record
(`topo::finish(Built::of(body.into_body()))`): no new method, since the
public finish already says it. A caller that means an operand holding a
subset of its records finishes it again holding that subset
(`Built::recording`, which its gate confirms). A test that hands a
record no gate confirms (a dangling key, a forged or bookkeeping record,
a curved seat no census records yet) plants it with
`topo::test_support::unconfirmed::holding`, the test-only door that
already existed for that.
