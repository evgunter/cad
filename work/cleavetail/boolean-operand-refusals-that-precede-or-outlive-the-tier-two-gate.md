---
id: boolean-operand-refusals-that-precede-or-outlive-the-tier-two-gate
kind: issue
title: Boolean refusals that run before the tier-2 operand gate, and operand-blaming raises whose premise the gate may now rule out
status: closed
opened: 2026-10-02
closed: 2026-12-24
priority: P3
cost: M
---


Found by the style review of PR 3860
(`a-strut-bearing-operand-passes-the-boolean-gates-and-refuses-at-the-join`),
which gates every Boolean operand in `reduce::gate_operand_pairs` on the
validator's own verdict: tier 1 → `CorruptOperand { corruption:
Structure }`, tier 2 → `ScaffoldingOperand`. Two halves, both
**unmeasured**:

**1. Refusals that reach an operand before that gate.** A slit or torn
operand can refuse as something other than what it is when a check that
reads its geometry runs first:

- `crates/topo/src/boolean/ops.rs` `boolean_op_with` (≈:481): the ∖/∩
  front door's `reduce::first_unsupported_pair` (`RevertRoster` →
  `CurvedPairUnsupported`) ran on the raw operands before
  `gate_operand_pairs`. SPLICE's PR 6476 (2026-11-03) deleted that
  front door, so this ordering is gone and the item below is the half
  that remains.
- `crates/topo/src/boolean/mod.rs` `boolean_reduce_declared_strategy`
  (≈:3029-3031): `validate_declarations`, `verify_declared_contacts` and
  `DeclaredPairs::build` read carriers and face extents of undeclared-
  valid operands before the gate.

Neither ordering is pinned. Whether a real input (a slit operand with a
torus face, or one carrying a declaration) lands there is not measured.
The repair candidate is to run the tier gate first at both doors.

**2. Operand-blaming raises whose premise the gate may now rule out.**
With tier 1 and tier 2 enforced at the gate, these may no longer be
reachable on an operand, or be reachable only on a body the pipeline
itself modified (after null-edge insertion), in which case blaming the
operand is wrong:

- `CorruptOperand` (`Corruption::Vertex`) raises:
  `crates/topo/src/boolean/insert.rs` (≈:480, :483, the strut-site
  successor walk), `crates/topo/src/boolean/sectors.rs` `corrupt`
  (≈:144), `crates/topo/src/boolean/vtxfac.rs` (≈:118, :121, :568,
  :571, :672, :675).
- `crates/topo/src/boolean/reduce.rs` `ContainError::Corrupt` mapping
  (≈:3182): raises `CorruptOperand` with `VertexKey::default()`, a
  vertex the refusal does not have.
- `crates/topo/src/boolean/reduce.rs` `gate_maximal_faces` (≈:586):
  `let Ok(sides) = edge_sides(..) else { continue; }` silently skips an
  edge whose sides do not read; on a tier-1-valid operand that may now
  be impossible and should say so.

Each needs tracing: which body it reads (a gated operand, or a
pipeline-modified one), then either an invariant or a refusal that names
the real cause.

**Half 2 is settled** (`lane-c-boolean-graft`): `CorruptOperand` and
`Corruption` are gone. A tier-1 finding at the gate, and every raise
listed above, panic naming the record (D2 row 4): each reads a gated
operand or the pipeline's working copy of one, and both are bodies every
door keeps tier-1-valid. The `ContainError::Corrupt` mapping refuses
`ClassificationInvariant`, as `ops.rs`'s does, naming no vertex
(`work/inside/corrupt-operand-means-two-things-and-one-site-fabricates-a-vertex.md`
keeps what that arm means). `gate_maximal_faces` reads sides through
`readback::edge_sides_of`, which panics on a torn edge. Half 1 stands
for a scaffolding (tier-2) operand; a torn one panics whichever check
reads it first.

## Slate triage (2026-10-26, CLEAVE)

- Moved to CLEAVETAIL (`work/cleavetail/`) by `git mv`, id and body unchanged: the track opened for CLEAVE's P3 and P4 tail: refusal stories, guards that cannot go red, latent soundness and hygiene. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Note, 2026-11-08 (PR 6584): `BooleanError::ScaffoldingOperand` and `reduce::gate_operand` are deleted, along with `validate::operand_scaffolding` and `topo::SCAFFOLDING_REFUSAL`. A Boolean operand is a finished body (`T::Finished`), whose finish runs tiers 1 and 2. Nothing in the reduce re-reads tier 2. The sphere re-cut's derived operands `debug_assert` tiers 1 and 2 instead (`boolean/ops.rs`, `through_the_join`). A citation of these symbols above names code that is gone.

## Closed (2026-12-24, tracker clean-up): moot

The gate this row orders reads against is deleted (PR 6584). A Boolean operand is a finished body, so tiers 1 and 2 have run before any read of it, and `validate_declarations` reads only the kernel's own glue. The second half was already settled above.
