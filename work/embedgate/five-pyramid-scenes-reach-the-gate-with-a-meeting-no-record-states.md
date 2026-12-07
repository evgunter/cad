---
id: five-pyramid-scenes-reach-the-gate-with-a-meeting-no-record-states
kind: issue
title: Five a_vertex_read_by_two_sector_passes scenes reach the at-rest gate holding a point meeting inside one solid and no record of it, and refuse
status: open
opened: 2026-12-07
---


## Finding

Unit `the-gate-has-no-tie-reading-for-a-vertex-on-a-face-inside-a-solid` (branch `embedgate/vertex-face-ties`) reads a confirmed vertex–face record as a tie. With that in place, five tests of `crates/topo/tests/a_vertex_read_by_two_sector_passes.rs` get past the scenes that used to refuse `SelfContactUnread { VertexFace }`. Each now reaches a later scene whose Boolean result refuses at the gate. In each refusing result, `census::self_ties` finds **no record between two cells of one solid**. This was checked with a local `eprintln!` of its own records, not committed. So no tie reading runs there: the refusal is the question's own, on a body that holds no tie. It was masked before, not caused by the tie reading.

- `a_touching_vertex_paired_on_the_face_builds_sound_in_every_op`, `every_scene_builds_sound_or_refuses_typed_at_every_pose`: "a hanging pyramid across the cavity, at rest, y − x" refuses `BoundaryMeetsItself` at `MEET` (1.5, 1, 1), between faces 1v1 and 7v3. The one vertex there (4v1) has five faces, and 7v3 is not one of them, so face 7v3 meets that point with no vertex and no record.
- `a_vertex_in_several_pairs_or_beside_nested_partners_reads_each_edge_once`: "two hanging pyramids beside the void, at rest, x ∪ y" refuses `BoundaryMeetsItself` at `MEET`.
- `a_partner_tipped_off_the_face_still_ends_the_cut`, `a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose`: "flush − y" with the pyramid lying 100ε off the top refuses `EmbeddingUncertified { Budget(Depth 40) }` between faces 4v1 and 5v5.

Either the Boolean leaves a meeting at `MEET` unrecorded (a door's dropped record, `boundary-meets-itself-cannot-tell-an-unrecorded-touch-from-a-crossing`), or the question misreads a meeting it should certify. The first step is to dump each result's cells at `MEET` against its record list.
