---
id: topo-tests-straddle-seat-hand-copies
kind: issue
title: topo tests hand-copy straddle_seat and the crossing post beside the shared builder, and six more fixture copies say so in their own docs
status: closed
opened: 2026-09-16
priority: P4
cost: E
branch: embedsmooth/quick-topofixtures
closed: 2026-12-26
pr: 11482
---

## Finding

- **Where**: `crates/topo/tests/` — `common/mod.rs`'s `straddle_seat`,
  against `mate9_crossing_rung.rs`, `review_mate9_r1_probes.rs`,
  `review_mate9_r2_probes.rs`; and the crossing-post profile in
  `m9_c1_r1_probes.rs`, `mate4a_ef_bound_rung.rs`,
  `mate8_witness_schedule.rs`, `r1_mate8_probes.rs`,
  `review_mate4a_r2_probes.rs`.
- **Importance**: medium
- **Confidence**: sure about the copies; the right home for the second
  half is a judgement the unit has to make
- **Raised by**: the `dup-brick` lane (S-DUP), 2026-09-16, from the
  construction half of its sweep

`common::straddle_seat`'s own doc says **"ONE builder, shared … two
hand-copies would let a drift silently decouple them"**, and names
`mate4a_ef_bound_rung` and `mate9_crossing_rung` as the pair it serves.
Both of those do call it. But the post profile it builds —
`[(0.30, 0.20), (0.60, 0.20), (0.60, 0.42), (0.30, 0.42)]` — is written
out **eight more times** by hand next to a shelf
`[(0.0, 0.0), (0.9, 0.0), (0.9, 0.30), (0.0, 0.30)]`:

| file | hand copies |
| --- | --- |
| `mate9_crossing_rung.rs` | 4 (the same file that calls the shared builder elsewhere) |
| `review_mate9_r1_probes.rs` | 2 |
| `review_mate9_r2_probes.rs` | 2 |

Some of them vary the z range deliberately (`mate9_crossing_rung.rs`
lifts the post to `0.5 .. 1.0` in one row and `0.0 .. 1.0` in another),
which is exactly why they were written out — `straddle_seat()` fixes
z and returns a grafted body with four named keys, and a row that wants
the post at a different height, or wants the two prisms ungrafted,
cannot use it. So the remedy is not "call the existing builder": it is
to decide what the shared door should take, and the honest first step is
to stop `straddle_seat`'s header asserting a sharing that four files
contradict.

**The second half is a different profile with the same problem.** Five
suites spell a seven-to-eight-corner "crossing post" —
`(0.20, 0.20) A`, `(0.40, 0.30) B` on the shelf edge, `(0.60, 0.42) C1`,
`(0.70, 0.30) T` tangent, `(0.80, 0.42) C2`, … — with the SAME corner
comments copied along with it in three of them
(`m9_c1_r1_probes.rs`, `mate8_witness_schedule.rs`,
`review_mate4a_r2_probes.rs`; `r1_mate8_probes.rs` carries the corners
without the comments, `mate4a_ef_bound_rung.rs` has its own). A comment
copied by hand alongside a coordinate list is the drift hazard the
`straddle_seat` header was written to name.

**Commands.** `grep -c '(0.30, 0.20), (0.60, 0.20), (0.60, 0.42), (0.30, 0.42)' crates/topo/tests/*.rs`
and `grep -c '(0.40, 0.30)' crates/topo/tests/*.rs`, both at
`79e81be5`. **Blind spot**: both greps are coordinate-literal greps, so
a copy that rounded a corner, reordered the profile cyclically, or built
the same seat from a transform of another body does not appear in
either count.

## State (2026-12-24, tracker clean-up)

`straddle_seat` is now in `crates/topo/src/test_support_fixtures.rs`. The hand copies are still there: `mate9_crossing_rung` (5), `review_mate9_r1_probes` and `review_mate9_r2_probes` (2 each), and the crossing post in the five suites named above.

## Merged from `topo-tests-self-declared-fixture-copies-census`

That row listed fixture copies that say in their own doc that they are copies. Three of its sites are this row's (`m9_c1_r1_probes`, and two in `mate8_witness_schedule`). The others, each to be read first, since a review probe may hold its own copy on purpose:

- `r1_mate5_probe.rs`: verbatim from `mate5_cyl_eps_rung.rs`;
- `r2_probes.rs`: the mate5 suite's `wall_sheet`;
- `review_m3_pr3_bob.rs` (two);
- `issue93_nested_islands.rs`: constructions adopted from a review;
- `r1_mate8_decomp_probe.rs`: a port of `chart_region`'s private decomposition schedule, a copy of `src` in a test.

`cube_by_hand.rs` and `box_with_hole.rs` are by-hand constructions by design and stay.

## Closed

Every copy that built the identical body in the identical order now
calls one builder: `straddle_seat`, and beside it in
`crates/topo/src/test_support_fixtures.rs` the new `overhang_seat`,
`spike_overhang_seat` and `flush_seat`. The notched and mirrored
profiles that `review_m3_pr3_bob.rs` copied have one home,
`crates/topo/tests/m3_pr2_reduce.rs`, and the three other suites that
wrote them out read it too.

The rows that build another body keep their own construction: a post at
another height, a solid grafted between post and shelf, the swapped
graft order, a dual or symbolic scalar, another profile. They are named
in the PR. `r1_mate5_probe.rs` and `r2_probes.rs` already read
`probe_support`. `issue93_nested_islands.rs` names no suite that it
copies. `r1_mate8_decomp_probe.rs` stays a port of a private loop, as
its header says.
