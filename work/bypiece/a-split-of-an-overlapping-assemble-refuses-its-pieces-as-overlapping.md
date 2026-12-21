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

What landed (`crates/topo/src/splitting/mod.rs` `Pieces`): the split
still reads an operand of two or more solids as one, but it now keeps
each shell's operand solid and uses it in two places.

- **Each side's piece sort.** The solid each side shell descends from is
  read through the split's lineage. `topo::pieces::sort_into_pieces`
  takes that descent (`pieces::Descent`), and its screen never probes two
  shells of different operand solids against each other. One piece's
  outer inside another's is then not `Overlapping`, and a piece in
  another's cavity is not an island of it.
- **The section nesting** (`section_loops::nest`, at
  `finish::nest_hole_sections`). An outline never takes as a ring a hole
  of another operand solid's section. The sweep found that main
  answered wrongly here **without saying so**. A tube 4 × 4 × 4 with a
  2 × 2 bore, assembled with a rod 3 × 3 × 2 that fills the bore and
  reaches into the wall, was split across z = 2. On main each side
  built one solid with one 16-face shell crossing itself: the rod's
  section had taken the tube's bore as a ring. The volume was right
  (33), and both the f64 and the Interval gates passed it. Now each side
  builds two solids, at both scalars, with the `⊔`'s one finding.

An operand of one solid takes none of this, so its path is unchanged.

Pinned in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`:
`a_split_of_a_tee_whose_end_lies_inside_its_neighbour_splits_each_piece`
(across y, z and x, both sides, at f64 and Interval, one finding each),
`a_split_leaving_one_piece_buried_in_the_other_keeps_both`, and
`a_split_of_a_rod_filling_a_tubes_bore_keeps_each_section_its_own`. In
topo: `pieces::tests::a_descent_keeps_each_operand_solids_shells_its_own_piece`.
A mutant run with no descent passed to the split's sort turned all three
editor tests red, each refusing `Overlapping`. Without the nesting
predicate, the tube and rod built one solid.

Sweep, by shape (an operand's solids merged under one solid, then read
across solids):
- `merge_all_solids` in production code: only `splitting::split`. Fixed.
- `sort_into_pieces` callers: the split's (fixed); the Boolean's
  `boolean/ops.rs` exit passes no descent. That is
  `a-boolean-of-a-body-whose-solids-overlap-refuses`, this slate's
  plan step 1, which the Boolean's solid descent closes. Not this unit.
- `section_loops::nest` callers: `finish::nest_hole_sections` (fixed);
  `finish::record_islands`, which writes naming only, over side pieces
  whose shells are re-minted after the cut, so no operand solid is read
  there. It passes no predicate, and the lineage-held descent could
  give it one. `section::section`, the body's section, not the split, has
  a one-solid operand. Neither is a topology fault here.
- The other rows of the test file, re-run on this branch, are unchanged:
  the cut and meet count two findings (TALLY); the union refuses
  `JoinDesync` (pin 4); the centre cut, the shell and the clear fillet
  hold; the fillet reaching its neighbour refuses `FaceClearance`
  (BAND); the whole-body Boolean of a crossed side refuses (step 1).
- Blind spot: a split side shell whose faces descend from two operand
  solids. The split never makes one, since the cut joins shells only
  through a section face and the nesting now stops that across solids.
  It would be probed against every shell, today's behaviour, rather
  than refused. Curved overlapping pieces were not probed.

