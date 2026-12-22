---
id: a-split-of-an-overlapping-assemble-refuses-its-pieces-as-overlapping
kind: issue
title: A split of an assembly whose piece's end lies inside its neighbour refuses Split(Pieces(Overlapping)), at f64 and Interval
status: closed
opened: 2026-12-06
priority: P1
cost: M
closed: 2026-12-21
branch: bypiece/split-of-overlapping-assemble
pr: 9739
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

## Closed

Re-measured on main `2a127ebccad` (2026-12-21): the tee still refused
`Split(Pieces(Overlapping))` across y and across z, at f64 and at
Interval. The ruling decides the answer: DESIGN `[operations.operators]`
says a one-input operation over an assembly "acts on its pieces the same
way and keeps them pieces". Nothing about it was open.

What landed (`crates/topo/src/splitting/mod.rs` `OperandSolids`): the
split still reads an operand of two or more solids as one, but it now
keeps each shell's operand solid and uses it in two places.

- **Each side's piece sort.** The solid each side shell descends from is
  read through the split's lineage (`OperandSolids::descent`).
  `topo::pieces::sort_into_pieces` takes that descent
  (`pieces::Descent`), and its screen never probes two shells of
  different operand solids against each other. One piece's outer inside
  another's is then not `Overlapping`, and a piece in another's cavity
  is not an island of it. A side shell whose faces descend from two
  operand solids, or from none, refuses
  `Split(Pieces(Descent { shell, solids }))` rather than being sorted
  as one piece.
- **The section nesting.** One holder rule, `section_loops::may_hold`:
  a section outline holds a hole or a slit only of its own operand
  solid. Two nestings read it, and both were answering wrongly on main
  **without saying so**:
  - the holes (`section_loops::nest` at `finish::nest_hole_sections`).
    A tube 4 × 4 × 4 with a 2 × 2 bore, assembled with a rod 3 × 3 × 2
    that fills the bore and reaches into the wall, was split across
    z = 2. On main each side built one solid with one 16-face shell
    crossing itself: the rod's section had taken the tube's bore as a
    ring. The volume was right (33), and both the f64 and the Interval
    gates passed it. Now each side builds two solids, 9 and 24, at both
    scalars, with the `⊔`'s one finding.
  - the slits (`finish::nest_slit`). The block 4 × 4 × 4 less a blind
    pocket 1 × 1 from z 2, assembled with a rod 1 × 2 × 2 through the
    pocket's floor, split by the plane x + z = 3.5, which holds the
    floor edge: a slit trace of the block's section inside the rod's
    section outline. With only the holes fixed, side 0 built at f64 one
    solid of one 18-face shell, 39.5, and `finished()` passed it: the
    slit had been ringed into the rod's section. Now each side builds
    two solids at f64, 37.5 and 2 above, 24.5 and 2 below, with the
    `⊔`'s one finding. At Interval this split refuses in its join
    (`OrderEscalated`) with the rod through the floor edge, clear of it,
    or apart from the block, while the holed block alone builds: filed
    as `a-split-of-two-solids-by-a-turned-plane-refuses-its-join-order-at-interval`.
    That refusal comes before any nesting, and this unit leaves it
    pinned.

An operand of one solid takes none of this (`OperandSolids::of` is
`None`), so its path is unchanged. A key the rules must resolve and do
not refuses typed (`Unresolved`), and a shell of the working body that
is not the operand's panics: the split mints shells only when it parts
them (`movefac`), after both nestings.

Pinned in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`,
each solid's volume asserted (`solid_volumes`, checked against the
certified total):
`a_split_of_a_tee_whose_end_lies_inside_its_neighbour_splits_each_piece`
(across y, z and x, both sides, at f64 and Interval, one finding each),
`a_split_leaving_one_piece_buried_in_the_other_keeps_both`,
`a_split_of_a_rod_filling_a_tubes_bore_keeps_each_section_its_own`, and
`a_split_through_a_pockets_floor_edge_inside_a_rod_keeps_the_slit_its_own`.
In topo: `pieces::tests::a_descent_keeps_each_operand_solids_shells_its_own_piece`
and `splitting::section_loops::operand_solids_row::an_outline_never_holds_a_loop_of_another_operand_solid`.
A mutant run with no descent passed to the split's sort turned the tee,
buried and tube editor tests red, each refusing `Overlapping`. Without
the holes' rule, the tube and rod built one solid; without the slits',
the pocket's floor edge did.

Sweep, by shape (an operand's solids merged under one solid, then read
across solids):
- `merge_all_solids` in production code: only `splitting::split`. Fixed.
- `sort_into_pieces` callers: the split's (fixed); the Boolean's
  `boolean/ops.rs` exit passes no descent. That is
  `a-boolean-of-a-body-whose-solids-overlap-refuses`, this slate's
  plan step 1, which the Boolean's solid descent closes. Not this unit.
- Readers of the section's loops across the working body:
  `finish::nest_hole_sections` and `finish::nest_slit` (fixed, one rule);
  `finish::record_islands`, which writes naming only, over side bodies
  whose shells are re-minted after the cut, so no operand shell is read
  there: filed as `a-splits-island-naming-reads-rings-across-operand-solids`.
  `section::section`, the body's section door, not the split: its
  operand is never merged. The promotion's ring and outer reads
  (`split_finish`) read one null face's two loops, which lie on one
  shell.
- The other rows of the test file, re-run on this branch, are unchanged:
  the cut and meet count two findings (TALLY); the union refuses
  `JoinDesync` (pin 4); the centre cut, the shell and the clear fillet
  hold; the fillet reaching its neighbour refuses `FaceClearance`
  (BAND); the whole-body Boolean of a crossed side refuses (step 1).
- Blind spots: the `Descent` refusal has no fixture that reaches it (no
  valid input found that joins two operand solids' shells: a section
  face lies on one shell, and the join of two pieces' points on the
  plane refuses first, as above). Curved overlapping pieces were not
  probed: `a-split-of-curved-overlapping-pieces-is-unprobed`.
- The gate gap both wrong answers went through (one shell crossing
  itself, passed by `finished()`: the tube and rod at f64 and at
  Interval, the floor edge at f64) is evidence
  added to `an-op-over-an-assembly-answers-only-for-what-it-made`
  (rule 3) and `work/atrest/a-solids-own-pierce-blocking-its-pair-has-no-fixture-tier-3-passes.md`.
