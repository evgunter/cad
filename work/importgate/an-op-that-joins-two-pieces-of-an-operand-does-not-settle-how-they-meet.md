---
id: an-op-that-joins-two-pieces-of-an-operand-does-not-settle-how-they-meet
kind: issue
title: A Boolean makes one solid of two pieces whose touch nothing states, and says nothing
status: closed
opened: 2026-12-26
closed: 2026-12-27
priority: P0
cost: M
refs: [11653, 11129]
---

`[topology.tiers]` (Ev, PR 11653): a solid made of several pieces of an operand
is made by the op that joined them, and so is every meeting inside it. The op
settles what the operand left open between them, by a record or by reading them
apart, or it refuses and names the pieces. A Boolean asks this of a rest over an
area only (`Held::joined`, `crates/topo/src/boolean/ops.rs`). A touch along a
line or at a point passes unsaid.

**The native cases** (main `dff6e10e1`, ε 1e-9). Each builds one solid that
passes tier 3, fails tier 3′, and is not said by the evaluation:

- `[0.2, 2] × [-2, 2]² − (rod ⊔ rod)`, two rods side by side: 5 findings;
- `(p ⊔ q) ∪ bar`, two rod halves that touch at two points: 2 findings.

Both are told in full in
`work/embedgate/the-at-rest-gate-certifies-embedding.md` (2026-12-26). The same
happens to a body whose touches import could only report, so
`a-pressed-assembly-we-export-is-refused-at-import.md` waits for this row.

**What retires it:** that EMBEDGATE row, the question that every finished solid
will be asked. This one is the narrow rule until then.

**Which doors join pieces.** A result is sorted into solids at two places, the
Boolean's gate and the split (`sort_into_pieces`). The split refuses a shell that
descends from two solids of its operand (`OperandSolids::descent`,
`crates/topo/src/splitting/mod.rs`), so it joins none. By reading, blend, shell,
draft and `replace_face` keep each solid's shells in a solid of its own.

## Done when

Both cases refuse, naming the two pieces, or carry a record and pass tier 3′.
Pieces that are recorded or read apart are joined as before.

## Closed (2026-12-27)

Both cases refuse with `JoinedTouchUnsettled`, which names the two pieces
(`settles_the_pieces_it_joins`, `crates/topo/src/boolean/ops.rs`). The
rows are `crates/sweep/tests/an_op_settles_how_the_pieces_it_joins_meet.rs`.

What is still open has its own row:
`two-joined-faces-recorded-at-one-place-may-touch-unsaid-at-another`.
