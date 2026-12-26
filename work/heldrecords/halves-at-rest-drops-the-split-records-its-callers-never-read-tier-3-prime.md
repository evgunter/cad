---
id: halves-at-rest-drops-the-split-records-its-callers-never-read-tier-3-prime
kind: issue
title: halves_at_rest re-finishes a split's halves without their records, so five test files never read tier 3′ on them, and unrecorded_shared_segments is vacuous beside a 3′ Ok
status: open
opened: 2026-12-07
priority: P3
cost: M
---


Found by the review of PR 8721 (`heldrecords/exemption-out`), 2026-12-07, at S1 and S3.

## What

- **`halves_at_rest` drops each half's records.** PR 8721 added `finished_halves` beside it, which returns the split's `AtRestBody`. `halves_at_rest` itself still re-finishes each half bare. Five test files still call it:
  - `split_section_rings`;
  - `split_across_a_revolve_seam`;
  - `a_curved_keel_in_the_plane`;
  - `a_keel_tree_in_the_plane`;
  - `a_tied_vertex_is_kept_as_a_fact`.

  Three of them never read tier 3′ on the halves. That blindness hid `keeled_round`'s record drop: the fixture calls `into_body` at `a_curved_keel_in_the_plane.rs:254` and then `finished()`. When the reviewer made `halves_at_rest` assert 3′ over each half's own records (47 callers, default ε), one refused on base and head alike: `a_round_keel_in_the_plane_reads_the_side_it_is_read_from`, with EdgeEdgeOverlap plus a curved CensusUndecidable.
- **`test_support::unrecorded_shared_segments` (lib.rs:407) is now vacuous where it sits beside a 3′ Ok over the same records.** Since the exemption retired (Ev's PR 5967, decision 3), tier 3′ refuses every pair it lists. There are about 12 such sites:
  - `a_keel_on_the_floor` :313 and :804;
  - `a_vertex_read_by_two_sector_passes` :194 and :522;
  - `coincident_line_wedges` :252;
  - `a_face_inside_an_edges_wedge` :173 and :259;
  - `three_solids_on_one_line` :773;
  - `a_figure_eight` :128;
  - `split_pinch_keeps` :1304 and :1596.

## Owed

- Move every `halves_at_rest` caller to `finished_halves`, or make `halves_at_rest` carry the split's records, then retire it.
- Read 3′ on each half, pinning or filing whatever refuses.
- Retire `unrecorded_shared_segments` where a 3′ read over the same records sits beside it. Keep it only where it says something 3′ does not, and say what.

## 2026-12-08 — correction: `keeled_round` drops nothing

The `keeled_round` example above is wrong. The annulus-less-V subtract returns no records in any pose the pins use, so the fixture's `into_body` plus a bare `finished()` drops nothing. The EdgeEdgeOverlap the PR 8721 review saw on base was the split's own unrecorded circle pair. PR 8743 (`heldrecords/split-records`) records that pair (checked by that lane on its head).

The class still stands. `halves_at_rest` re-finishes halves without the split's records, so its callers read no tier 3′ on what the split minted.

Re-banded P2 → P3 (2026-12-24, tracker clean-up): it is a gap in what tests read, not a wrong answer.
