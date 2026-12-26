---
id: doors-carrying-a-shared-row-have-no-row-at-rest
kind: issue
title: Four doors that carry a shared-row selector (split, edge join, re-anchor, offset) have no row through a body
status: open
opened: 2026-10-28
priority: P2
cost: M
refs: [the-boolean-recovers-no-structural-selector-for-a-rim-known-in-advance]
---

Filed by SPLICE's structural-rim lane.

## What

An `Intersection` under `CurveSelector::Structural(SharedRow)` travels through
these doors with its row images verbatim, and its re-run certificate
decides whether the rows still hold:

- `topo/src/transform.rs` `map_isometry`: each wall's row maps as a
  chart image does (`mapped_image`, reflected under an improper map);
- `geom-brep/src/certify.rs` `with_remapped_surfaces`, and
  `topo/src/boolean/combine.rs`'s graft and
  `topo/src/replace_face.rs` `remap_description`: keys re-mapped through
  `CurveSelector::remapped`, which re-orders the images when the pair's order
  flips;
- `geom-brep/src/certify.rs` `split_specs`, `topo/src/boolean/edge_join.rs`
  `joined_spec`, `topo/src/replace_face.rs`'s re-anchor and `read_ends`,
  and `topo/src/offset_restate.rs` `restate`: the rows kept over the new
  interval, through `CurveSelector::repinned`.

A shared row will usually not survive an offset or a face replacement.
The moved wall's surface is new, and the carrier leaves the unmoved
wall's row, so the re-run certificate refuses `Row { refusal: Image(..) }` where a witness
edge could have been re-minted and certified. That is loud, not wrong,
and it is SELECT unit 7's to re-ask D2's question at those doors.

The remap's re-ordering is guarded at `geom-brep`
(`a_shared_row_is_symmetric_in_its_pair`).

## 2026-12-23: bodies at rest do carry one

This item was filed when the boolean's recovery was the only producer and
its one witness stopped at the interior-loop guard. Two verbs now
finish bodies whose edges are stated as shared rows:

- a path sweep's joints (`sweep::path_sweep`), held by
  `crates/sweep/tests/a_profile_swept_along_a_chain_is_one_body.rs`
  (`assert_joints`);
- a fillet's strip edges: all sixteen findings on each filleted plate's
  mirror (`tier-3-refuses-a-filleted-plates-mirror-image-with-its-rows-completed`)
  were on them.

So a missing row here was a hole and not a precaution. `Body::revert`,
which the list above leaves out, kept a shared row's image on a plane
unrestated when it turned that plane's chart. The mirror and every
boolean that reverses an operand run through it.

What has a row now, on the swept bodies:

- the rigid map, a stretched line included:
  `crates/sweep/tests/a_jogged_shared_row_line_is_restated.rs`;
- the reversal, the improper map, and the graft's re-keying under a
  subtraction and a union:
  `crates/sweep/tests/a_reversed_bodys_stated_images_are_its_own.rs`.

The maps read one walk over the images a description states
(`geom_brep::EdgeDescription::try_map_stated_images`), so a new form
does not compile until it answers there.

- the chord lane, which the list above leaves out: a segment's chord
  copies the edge it runs along (`topo/src/chord_join.rs`
  `along_edge_spec`), and the copy run back restates the row
  (`geom_brep::Pcurve::run_back`):
  `crates/sweep/tests/two_loft_walls_on_one_net_read_as_one.rs`
  (`lofts_sharing_a_wall_unite_subtract_and_do_not_overlap`).

## What would close it

A row per door that is left, on a swept or filleted body: a split of a
shared-row edge, a join of two, a re-anchored end, and an offset of one
wall, each certifying or refusing typed. The offset doors
(`topo/src/offset_restate.rs` `restate`, `topo/src/replace_face.rs`) keep
the row's images where a chart image on a moved cone is shifted with its
chart, so a refusal is the likely answer there.
