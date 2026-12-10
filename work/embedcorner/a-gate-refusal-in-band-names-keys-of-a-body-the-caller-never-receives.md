---
id: a-gate-refusal-in-band-names-keys-of-a-body-the-caller-never-receives
kind: issue
title: A boolean's gate refusal in band names keys of the refused result, not the operand cells the caller holds
status: open
opened: 2026-12-04
priority: P2
cost: M
---


Found by `embedcorner/gate-standing` (item 3 of its brief).

**What holds today.** A boolean whose result's finished-body gate
refuses returns `BooleanError::ResultInvalid { findings }`, and since
`embedcorner/gate-standing` its standing is its findings'
(`NotFinished::refusal`, `ValidationError::refusal` in
`crates/topo/src/finish.rs`): a finding in band refuses typed, as the
operands' ill-conditioning. But every finding names keys of the result
(`VertexKey`, `EdgeKey`, `FaceKey`), a body the caller never receives,
so the recourse ("move the geometry") cannot say which of the
caller's operand cells to move.

**Why the lineage cannot name them today.** The naming that maps result
cells to operand cells (`BooleanNaming`, assembled into a `Lineage`) is
built after the gate runs: in `crates/topo/src/boolean/ops.rs`
(`boolean_pipeline`'s tail) the call
`gate(finished, &Held::of(&contacts, decls), band, tol)?` precedes
`graft_rows`, `pass.face_divisions`, `name_parted` and the
`BooleanNaming` literal; `boolean/material.rs` and `boolean/nary.rs`
gate their results the same way. The rows those steps read
(`fin.graft`, the fragments, `parted`) exist before the gate, so the
naming could be built first, but it is fallible
(`BooleanError::LineageRow`) and a refusal of its own would then mask
the gate's.

**What closing it takes.**
1. Build the naming (or the part of it that maps cells back) before
   each of the three gates, and keep its refusal from masking the
   gate's.
2. One map from a finding to the result cells it names (each
   `ValidationError` arm's keys).
3. A typed refusal that carries the operand cells behind each in-band
   or Zero-unbuilt finding, where the lineage settles them, and says so
   where it does not (a minted section vertex has two parents).

**Witness:** `crates/sweep/tests/bisector_nodes.rs`
`a_rim_near_a_node_answers_alike_in_either_operand_order`, one cap at
15 zeros: `A ∪ B` refuses `TiedVertexUnread { vertex: VertexKey(9v1),
… }`, a vertex of the refused union; the caller holds `A` and `B`.
