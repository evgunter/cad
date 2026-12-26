---
id: a-cut-by-a-tool-whose-pieces-overlap-is-cut-as-it-stands
kind: issue
title: A cut whose tool is an assembly of overlapping pieces is cut as the tool stands, leaving one solid whose cavity walls cross: silent today, a refusal once the gate asks each solid's embedding
status: closed
opened: 2026-11-18
closed: 2026-12-25
priority: P2
cost: M
---


## Finding

From EMBED, 2026-11-18, out of the designers' work on PR 7068
(fork `embed-records`). **Read in the code and in DESIGN, not run.**

`[topo.cut-material]` has a cut unite its tool's pieces before cutting
only where they rest on each other; "a solid no verdict joins stands as
it is". `cut_by_material` (`crates/topo/src/boolean/nary.rs`) returns
`None` where the tool's solids do not rest on each other. So for a tool
that is an assembly of two pieces whose material overlaps (allowed, as
an interference finding), `t − (p ⊔ q)` cuts each piece out as it
stands, and the result is one solid whose two cavity walls cross inside
it.

That body ships silently today. With the at-rest gate asking each
solid's embedding (Ev's yes to PR 7068's first decision), it refuses at
the cut. The point set `t − (p ∪ q)` is well defined, so the refusal is
the kernel's limit, not the model's.

## What a fix needs

- First a row that builds it and reads the result (two overlapping
  cylinders as one tool, cut from a block), to confirm the crossing
  walls.
- Then the cut reads an overlapping tool as its material, as it
  already does for pieces that rest on each other.
- Beside it, also unchecked: whether the kernel's `∪` and cut classify
  correctly against an *operand* whose solids overlap. The containment
  door is a signed count, not parity (`solid_contain`'s module doc), so
  a point inside both pieces should read In; the seamed path classifies
  by sections and was not read.

## The result gate sees such a pair and does not ask it (2026-12-25)

Where an op makes one solid of two pieces of an operand, the gate asks whether
their flat faces rest on each other (`crates/topo/src/boolean/ops.rs`,
`Held::joined`; `crates/topo/src/census.rs`, `joined_rest`). It asks pairs that face
each other. Two pieces that overlap can also leave two faces in one plane that face
the **same** way and share an area, and the same search meets them: `opposed_rest`
passes them by as aligned. Read in the code, not run. That would be a cheap refusal
of the overlaps that show so, and not of one whose walls only cross.

## Closed (2026-12-25, `bypiece/boolean-per-solid`)

**Confirmed by a run, and not only a refusal.** On main a cut by two
crossing bricks builds one solid of volume 2.405 where 5.752 is right, or
refuses in the join. The tool's overlapping solids are now united first, as
its resting ones are (`crates/topo/README.md`, `[topo.cut-material]`). How two
of them stand is read, and not taken from the records between them.

**The result gate's question (above) is answered, and not by its search.** Where
an op makes one solid of two pieces of an operand, a union now asks whether the
two overlap (`fuses_no_overlap`, `crates/topo/src/boolean/ops.rs`), by the one
reader of that question, which finds an overlap whose walls only cross too. It
asks the pairs that the gate found joined. A cut's tool has its overlapping
pieces united before the run, and a target's or a meet's refuse before it.

A document's cut whose result keeps a vertex where the pieces' skins cross
still refuses, in its names:
`a-vertex-where-a-cuts-tool-pieces-cross-has-no-name`.
