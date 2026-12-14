---
id: a-split-of-an-overlapping-assemble-refuses-its-pieces-as-overlapping
kind: issue
title: A split of an assembly whose piece's end lies inside its neighbour refuses Split(Pieces(Overlapping)), at f64 and Interval
status: open
opened: 2026-12-06
priority: P1
cost: M
---


## Finding

Measured by EMBEDGATE's probe lane (piece F of
`an-op-over-an-assembly-answers-only-for-what-it-made`), 2026-12-06, on
main `17b3fbf42f`; pinned in
`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`
(`a_split_of_a_tee_whose_end_lies_inside_its_neighbour_refuses_today`).

The document: bar `x` 4 × 1 × 1, bar `y` 1 × 2.3 × 1 from z 0.25 whose
near end (y = −0.3) lies inside `x`, assembled `x ⊔ y` (one interference
finding at the `⊔`, as ruled). `Node::Split` of the `⊔` across y = 0 or
across z = 0.5 refuses, at f64 and at Interval:

    Split(Pieces(Overlapping { shell: ShellKey(4v1) }))

Across x = 0.25 the same `⊔` splits (two solids each side, right
volumes); so does the crossed pair (`y` 1 × 4, no vertex of one inside
the other) across x and across z.

## Where

`split` files every shell under one solid and
`topo::pieces::sort_into_pieces` (`crates/topo/src/pieces.rs`) re-sorts:
an `Outer` whose innermost encloser is another `Outer` refuses
`PieceSortError::Overlapping` ("overlapping material, which no piece is
bounded by"). That is right for one solid and wrong for an assembly's
pieces, whose overlap is a finding at the `⊔`, never a refusal. The
crossed pair passes only because no `y` vertex reads inside `x`.

## The rule

Each side is the `⊔`'s pieces cut by the plane: one solid per piece cut,
the overlap kept as the `⊔`'s one finding. This needs the split's solid
descent (the row's piece (A)): which operand solid each result shell
came from, so two `Outer`s of different pieces are never nested.
