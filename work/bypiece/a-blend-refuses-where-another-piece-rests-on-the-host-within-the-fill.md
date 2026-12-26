---
id: a-blend-refuses-where-another-piece-rests-on-the-host-within-the-fill
kind: issue
title: A blend refuses where another piece of the assembly rests on the blended one within the fill
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: H
branch: bypiece/blend-rest-within-fill
---


## Finding

An operation acts on an assembly piece by piece, and what its added material
does to another piece refuses nothing (`docs/DESIGN.md` `[topology.tiers]`,
`[operations.operators]`). A blend holds that where the other piece stands off
the blended one, and not where the two were already in contact within the
fill: `fillet(p ⊔ q)` refuses, and `fillet(p) ⊔ q` builds and says the
overlap.

- The two are recorded touching over a face, an edge or a point that lies in
  the material the band adds. The fill covers that part of the support, so the
  carry of the record finds the touch no longer standing, or cannot read it:
  `BlendError::Carry` with `Stale` or `Unread`.
- Where the carry passes, the gate finds the two in each other at that contact:
  `BlendError::NotFinished` with a `TouchInterference`.

The record's contact is now part of the overlap that the fill makes. The
overlap answers for it, as an old overlap answers for a wall cut inside it.

Found by both reviews of PR 11151, on its branch and before it. The probes are
on `bypiece/review-11151-kx7q` (`crates/editor-core/review-11151/probes.rs`)
and `bypiece/review-11151-295fb1c4`
(`crates/editor-core/tests/review_11151_probes.rs`).

## Owed

The blend builds, the record that the fill swallows is retired with the overlap
as its cause, and the part of the contact outside the fill keeps its record. The
carry and the records are HELDRECORDS's and the gate is EMBEDGATE's, so the row
is worked with them. A row with a block standing on the floor of the L in the
fill, one whose foot is half in it, and one that only meets the fill's edge.

## Built (BYPIECE, 2026-12-26)

The blend's lineage names what each carve cuts off, in the body that the carve
cut it in: the strip of each support, and the piece of each side edge
(`crates/sweep/src/blend/strips.rs`). The carry already used up a record whose
touch it reads on a named removed part, so a touch wholly in the fill goes, and
one that lies on nothing still refuses `Stale`. A touch on a strip that the
fill covers is a certain overlap, said once with whatever the clearance reads.

`TouchInterference` had another cause: the trimline that crosses the rest took
a record beside the two faces' own. Where a piece rests over an area of a face
its rest holds its bound too, so a cell made there takes no second record, in
every operation's carry. Beside a touch along a line it keeps its own.

Pinned in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`:
`a_piece_resting_where_a_fill_goes_is_in_the_fill`,
`a_piece_resting_on_what_a_blend_takes_off_rests_there_no_longer`,
`a_block_resting_in_the_fill_round_a_foot_is_in_the_fill`; in
`crates/sweep/tests/blend_carries_records.rs`:
`a_corner_resting_where_a_fill_goes_is_in_the_fill`,
`a_minted_edge_beside_a_line_touch_keeps_its_record`; in
`crates/topo/tests/one_record_carry.rs`:
`a_removed_member_is_read_where_the_op_names_it`; and in
`crates/topo/tests/vertex_on_edge_records.rs`:
`a_cell_minted_on_a_resting_pieces_bound_takes_no_record_of_its_own`.
