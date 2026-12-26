---
id: a-boolean-of-a-body-whose-solids-overlap-refuses
kind: issue
title: The kernel Boolean of a body whose two solids overlap (a split side of an overlapping assembly) refuses JoinDesync or SectionLoopMixed, even with the tool clear of the overlap
status: dispatched
opened: 2026-12-06
priority: P1
cost: H
branch: bypiece/boolean-per-solid
---


## Finding

Measured by EMBEDGATE's probe lane (piece F of
`an-op-over-an-assembly-answers-only-for-what-it-made`), 2026-12-06;
pinned in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`
(`a_whole_body_boolean_of_a_side_holding_both_crossed_bars_refuses`).

Crossed bars `x ⊔ y` (interiors overlapping at the centre) split across
x = 0.25: the side below holds one piece of each bar as an ordinary
two-solid body. The editor distributes a Boolean only over a `⊔`'s
pieces (`subtract_from` / `combine_members` in
`crates/editor-core/src/eval/wire.rs`, the `pieces` carry), so a Boolean
of that side goes to the kernel whole. At f64 and at Interval:

| A | tool | result |
|---|---|---|
| crossed side | `t` 3 × 3 × 2 through both pieces, `−`/`∪`/`∩` | `JoinDesync { what: "null half starts at a vertex of both side sets" }` |
| crossed side | a slab through `x`'s piece only, far from the overlap | `Join(BooleanJoin(SectionLoopMixed { face }))` |
| crossed side | a slab through `y`'s piece only | builds, 3 solids, 4.8 (right) |
| side of `x` alone | the slab through `x` | builds, 2 solids, 1.65 (right) |
| side of an apart `⊔` | the slab through `x` | builds, 3 solids, 2.4 (right) |

So the refusal follows A's solids overlapping, not the tool's reach.
No silent wrong answer was found: every build had the right volume.

## Where

`boolean::join` (`crates/topo/src/boolean/join.rs`): the section loops
of a face of one A-solid that lies partly inside the other A-solid mix
material sides. The kernel Boolean has never been handed overlapping
solids in one operand: its in/out reads are per body, not per solid.

## The rule

A Boolean over an assembly's pieces answers piece by piece (the cut and
the meet; a `∪` fusing both is pin 4's refusal). This is the kernel
side of the row's piece (A) (solid descent for the Boolean) and the
ground TALLY's
`the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean`
needs before the editor's distribution can retire: retired today, the
`⊔` cut would refuse like this.
