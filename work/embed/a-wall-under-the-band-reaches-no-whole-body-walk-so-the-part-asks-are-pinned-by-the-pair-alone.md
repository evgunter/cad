---
id: a-wall-under-the-band-reaches-no-whole-body-walk-so-the-part-asks-are-pinned-by-the-pair-alone
kind: issue
title: Tier 3 refuses a wall no higher than the band, so the near-run bodies pin a part in band by the pair's asks and no whole-body walk
status: open
opened: 2026-12-24
priority: P3
cost: C
---

## Finding

Check 4 reads two faces' greatest parting over the shorter one's run (PR
10099), so a wall no higher than the band is no crease and tier 3 refuses
its body before the embedding question is asked of it. Four rows of
`crates/topo/src/near_run_bodies/rows.rs` pose a part in the band by such
a wall, and each used to assert the whole body's walk beside the pair's
reading:

- `a_part_within_the_band_of_the_other_face_refuses_by_name` (the tongue,
  the tongue set back, the flap over `A`, the flap cut away);
- `a_part_a_band_and_a_half_past_the_other_faces_edge_reads_clear` (the
  fringe);
- `a_notched_tongue_refuses_a_part_by_name_and_lifted_its_pair_holds`;
- `a_plane_sliver_is_refused_by_its_far_part_by_name`.

They now read the pair through its asks alone (`asks_under_the_band`), and
no row asserts that the whole-body walk names a part in band, or that a
body whose far edge is a band and a half off is `Embedded` whole.

## What it needs

A body tier 3 passes whose part stands in the band of a face it shares an
edge with: every wall a run past the band at its angle, and the near part
brought there by a face's far trim and not by its height (a tab of a wide
face that comes back over its neighbour, say). The lifted bodies of the
same rows are such and are asserted whole; they stand five bands clear.
