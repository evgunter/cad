---
id: the-notched-blocks-split-rows-read-tier-3-prime-without-their-halves-records
kind: issue
title: The notched block's split rows read tier 3′ with no records where the split half holds its tip's edge–edge record
status: closed
opened: 2026-12-07
priority: P1
cost: E
refs: [the-doubled-lines-slit-rows-read-tier-3-prime-without-their-bodies-records]
closed: 2026-12-07
---

Found by the `heldrecords/doubled-line` lane (PR 8679), running topo,
sweep and editor-core's `ci` profile with the census's shared-bounds
exemption off (`crates/topo/src/census.rs` `ee_collinear_lane`, the
`(low, high) == (Shared, Shared) ||` term dropped; scratch branch
`heldrecords/doubled-line-exemption-off`, probe run 47758959431).

## What

Four rows split the notched block (`NOTCHED`, plane `y = 1`) and read
the pinch half at tier 3′ against `ContactRecords::default()`. With the
exemption off each refuses
`UnrecordedContact { EdgeEdgeOverlap { a: EdgeKey(34v3), b: EdgeKey(43v3) } }`,
witness `(4.0, 1.0, 0.5)` (`0.45…` after the offset):

- `crates/topo/tests/m3_pr3_split.rs`
  `notched_block_halves_pass_the_pseudomanifold_door_with_no_records`
  (`pseudomanifold_door`, :446),
  `an_offset_that_moves_neither_tip_copy_keeps_them_on_one_point`
  (:1330) and
  `an_offset_that_moves_both_tip_copies_together_keeps_them_touching`
  (:1370);
- `crates/sweep/tests/bool1_r1_probes.rs`
  `coplanar_split_e2e_volume_and_watertight` (:250), whose comment
  says the census clears the touch "with no records".

The record is there: the split's `above` holds
`[Edge(34v3), Edge(43v3)] cites [Decided(2)]`, and tier 3′ over its own
`records()` passes with the exemption off (measured 2026-12-07 on main
`c001ef00e0`). A test gap, not a door gap.

## Owed (before HELDRECORDS step 3 removes the exemption)

Each row reads the half's own `records()` (the two offset rows carry
them onto the offset clone, whose tip keys the offset keeps), and the
row names and comments that say "with no records" say what they read.
The pattern is PR 8679's split row in
`crates/topo/tests/a_doubled_line_does_not_revert.rs`.

## 2026-12-07 — closed by PR 8721 (`heldrecords/exemption-out`)

The four rows read the half's own `records()`: `m3_pr3_split`'s
`pseudomanifold_door` takes the records (the two offset rows carry the
split's records onto the offset clone), and the first row is renamed
`notched_block_halves_pass_the_pseudomanifold_door_over_their_records`;
`bool1_r1_probes::coplanar_split_e2e_volume_and_watertight` reads
`b.records()`. They pass with the exemption out.
