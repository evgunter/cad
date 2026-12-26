---
id: a-boolean-of-a-body-whose-solids-overlap-refuses
kind: issue
title: The kernel Boolean of a body whose two solids overlap (a split side of an overlapping assembly) refuses JoinDesync or SectionLoopMixed, even with the tool clear of the overlap
status: closed
opened: 2026-12-06
closed: 2026-12-25
priority: P1
cost: H
branch: bypiece/boolean-per-solid-2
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

## After `bypiece/boolean-per-solid` (2026-12-25)

- The side − the slab through `x`'s piece alone **builds** (4.65, three
  solids): its section was placed by a point asked of both pieces at once.
- A cut's target, and either operand of a `∩`, whose solids overlap where the
  other operand reaches refuses `SolidsOverlap` before the run
  (`crates/topo/README.md`, `[topo.one-run]`). Some of these built, and
  wrongly: the shared material once, where the rule holds it once with each
  piece. The n-ary cut and meet refuse the same.
- A `∪` that makes one solid of two overlapping pieces refuses the same, once
  it has run. Main built it, crossing itself, wherever `t` joined the two away
  from where they overlap: an L against the far ends of two crossed bars gave
  one solid of 70 where the material is 69, and a document reaches it. One that
  joins `t` to one of the two, or to neither, builds.
- Still refusing past that: a cut or a union that leaves two crossing outers
  (`Pieces(Overlapping)`), a tool that reaches the pieces and not their
  overlap among them; and a union whose `t` covers the overlap, in the join.
- **What the refusal costs.** It asks boxes, so it refuses some poses that one
  run gets right. Over a reviewer's drawn bricks: 33 of about 7,090 cuts and
  23 of about 1,830 meets that built rightly before, and 8 of 2,500 with two
  pieces a few ε into or off each other. A run for each solid
  (`bypiece/boolean-per-solid-2`) asks no pair for these: each piece is cut or
  met by itself. Of drawn unions, 84 that main built with the right material
  refuse: each makes one solid of two pieces that overlap.

One run cannot answer for two overlapping pieces: a wall of `t` inside both
is in the result twice, once with each, and a run keeps each cell of `t`
once. So the target's side needs a run per operand solid.

## Closed (2026-12-25, `bypiece/boolean-per-solid-2`)

`topo::boolean_by_solid` runs once for each solid of an operand whose solids
may overlap, and assembles what the runs leave (`crates/topo/README.md`,
`[topo.by-solid]`). Each run names the solids it read. A union that would
fuse two overlapping solids of one operand refuses `SolidsOverlap`, at this
door, at the pair Boolean's and in the n-ary fold, so a document's union of
the crossed bars with a tool through both names the two bars.

Held to the rule over drawn bricks
(`crates/topo/tests/a_boolean_of_overlapping_solids.rs`): every draw in
general position builds, and is right solid by solid.

What stays: the pair Boolean still takes one run, so it still refuses where
it did, and a document's cut of a split side goes there:
`a-split-sides-cut-takes-one-run-over-pieces-that-overlap`.
