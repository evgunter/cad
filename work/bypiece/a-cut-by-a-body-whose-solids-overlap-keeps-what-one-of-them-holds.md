---
id: a-cut-by-a-body-whose-solids-overlap-keeps-what-one-of-them-holds
kind: issue
title: The kernel Boolean cuts nothing away with a tool of two overlapping solids where the target lies inside one of them
status: dispatched
opened: 2026-12-25
priority: P0
cost: H
branch: bypiece/boolean-per-solid
---



## Finding

`B − A`, where `A` is an assembly of two pieces that overlap and `B` lies
inside one of them, returns `B` whole. The answer is empty. Nothing refuses.
The operand is valid: an overlap between the pieces of a `⊔` is a finding
and no refusal (DESIGN `[topology.tiers]`).

Run on `main` at `da474d7a6a`, at `f64` and ε 1e-9, through
`topo::boolean_op_with` (`crates/topo/src/boolean/ops.rs:818`).

**The pose.** Three right prisms from z = 0 to 1, by their profiles:

| Solid | Profile |
|---|---|
| `P1` | (0, 0), (1, 0), (1, 1), (0, 1) |
| `P2` | (0, 0), (`d`, 1), (−1, 1), (−1, 0) |
| `B` | (0, 0), (−0.2, 0.6), (−0.6, 0.2) |

`A` is `P1 ⊔ P2`, by `Assembled::graft_finished` and `finish_assembled`. The
two overlap in a wedge of width `d` at y = 1. `B` lies inside `P2`, touching
it at the edge x = y = 0 and at the caps, and its volume is 0.16.

| `d` | `B − A` | `A ∩ B` (0.16 is right) |
|---|---|---|
| 1e-8, 1.2e-8 | 0, right | 0.16, right |
| 2e-8, 3e-8 | **0.16, wrong** | refuses `TornComponent` |
| 5e-8, 1e-7, 0.5 | **0.16, wrong** | refuses `SeamOrientation` |

- Either order of the two pieces gives the same.
- With `B` from z = 0 to 0.5 it is the same from `d` = 5e-8 up (0.08), and
  right below that.
- Each piece alone is cut rightly: `B − P1` is `B`, and `B − P2` is empty.
- At `d` = 0 and 0.5 ε nothing drawn was wrong. At 3, 9 and 12 ε each of the
  18 targets drawn was right or refused.

## Cause: not found

`link::Cone::reads_tied`, which classes the edges at the shared vertices by
crossing parity, does read two answers here, by which of its references it
asks. **It is not the cause, or not alone**: with every such reading forced
to `In`, the class both edges have, the results are the same. The other
readings at the shared line were not looked at.

## Related

- `work/bypiece/a-boolean-of-a-body-whose-solids-overlap-refuses.md`: found no
  silent wrong answer in its poses. This is one.
- `work/bypiece/a-cut-by-a-tool-whose-pieces-overlap-is-cut-as-it-stands.md`
  left unchecked whether the kernel's cut classes rightly against an operand
  whose solids overlap. It does not.
- Not run: the editor, which distributes a cut over a `⊔` target's pieces, and
  whether a document reaches this.
