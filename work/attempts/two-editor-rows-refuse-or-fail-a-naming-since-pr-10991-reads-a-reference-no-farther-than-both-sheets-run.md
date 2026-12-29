---
id: two-editor-rows-refuse-or-fail-a-naming-since-pr-10991-reads-a-reference-no-farther-than-both-sheets-run
kind: issue
title: Two editor-core rows refuse or fail a naming since PR 10991 reads a reference's side no farther than both sheets run
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P2
cost: M
---


## What

Two editor-core rows are red at every ε on main `586a3724ca6` (run locally at 1e-9, 1e-6 and
1.37e-12), and both passed in the 12-26 nightly (`8ac85a28f1`):

- `a_ring_through_a_wall_unites_and_names::an_arc_two_skirts_share_with_a_rod_loses_no_row_in_any_order`
  (`crates/editor-core/tests/a_ring_through_a_wall_unites_and_names.rs:768`):

      it builds and names: the Boolean op refused: one line runs along the boundary of both solids at a point where they meet, and one solid's faces about it lie within ε_input of each other or of the other solid's, so which side of the other solid a face there leaves on is unread.

- `coincidence_door::a_half_turns_kept_plane_is_one_plane_only_at_the_half_turn`
  (`crates/editor-core/tests/coincidence_door.rs:5068`, slow set): one node fails, where the row wants none:

      FAILED: NodeError { .. kind: Naming(PartnerUnread { vertex: VertexKey(8v1), partner: VertexKey(8v1), unread: UnreadPartner { operand: B, .. in_band: EdgeInBand { edge: HalfEdgeKey(19v1), .. predicate: None } } }) }

Both bisected to ATTEMPTS's PR 10991 (`7fea6952022`, "A long edge across two blocks that touch within
the band is named as it is across flush ones"; both green at `14920fd1f99` just before it), locally
and on hosted probes. That PR reads a reference's side of another sheet no farther out than both
sheets run along it (`link/shared_run.rs`). Both are pinned at every ε at main's reading, on GREEN's
`main-red-two-skirts-and-a-rod-refuse-their-shared-line` and
`main-red-a-half-turns-kept-plane-refuses-partner-unread`.

## Fix

Read why the shorter reference leaves the skirts' shared line, and the half turn's partner, unread:
whether a reference that both sheets run along for too short a span should fall back to another
reference rather than read nothing. Mend it and unpin both.

## Reproduce

    cargo test -p editor-core --test all -- --exact \
      a_ring_through_a_wall_unites_and_names::an_arc_two_skirts_share_with_a_rod_loses_no_row_in_any_order \
      coincidence_door::a_half_turns_kept_plane_is_one_plane_only_at_the_half_turn

## Closed

Both pass at ε 1e-9, 1e-6 and 1.37e-12 on main `f31636a283`, and are unpinned. They pass at PR 12082's
merge (`8a08b29009`) as well, at 1e-9. That PR gives a cone one more reference to fall back to, the ray
between two wedges, and ends a face's run on the side that the vertex sees.
