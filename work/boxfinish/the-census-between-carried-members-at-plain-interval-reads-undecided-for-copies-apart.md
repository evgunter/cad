---
id: the-census-between-carried-members-at-plain-interval-reads-undecided-for-copies-apart
kind: issue
title: The census between carried members at plain Interval reads undecided for copies that stand apart
status: closed
opened: 2026-11-28
closed: 2026-12-24
priority: P2
cost: M
refs: [a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice]
---


Found by PR 7723's review and measured by its fix pass
(`crates/editor-core/tests/a_gather_carries_its_finished_members.rs`,
`at_interval_the_census_between_carried_members_reads_undecided_in_one_place_and_apart`).

A product of two finished copies of one union of blocks, one turned by
a joint `theta` over `±0.03` rad, the other at rest, gathered (the
gather carries both, finished). At plain `Interval` over the joint's
box the product's census (`product_recorded`, `census_at_rest` over the
aggregate) reads only undecided findings, whether the copies stand in
one place or 6 cm apart: `CensusEscalated` (`pm_census_ef_residual`,
e.g. `[-0.0039, 0.0039]`; `bool_contact_vertex`, `[0, 0.083]`) and
`CensusUndecidable { reason: MayOverlap }` ("whether they lie on one
plane ... cannot be read at this tolerance"). So at this scalar the
census tells copies that overlap from copies that are apart in neither
direction. At `f64` it finds the overlap
(`two_copies_in_one_place_are_found_overlapping_at_f64`).

The residual is a margin definite at every member of the box whose
value reads the turned copy's box twice: the question
`a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice`
puts to its owner (a design question in that queue). Nothing here is
built; this row is where the census's reading over a box is recorded.
Not measured: `Sym<Interval>`'s census on the same document.
(gather-carries lane)

- 2026-12-13 — `boxfinish/plain-box-lane` (PR 8496): plain `Interval`
  no longer binds a box of width, so this reading cannot be built at
  that scalar. **At `Sym<Interval>` it reads the same**: over the
  joint's box, in a session at the shipped dials, the census holds only
  undecided findings in both places. In one place, 55 `CensusEscalated`
  and 7 `CensusUndecidable { reason: MayOverlap }`; 6 cm apart, 7
  `CensusEscalated`, on `pm_census_ee_parallel` (e.g. `[0, 0.0308]`),
  `curve_carrier_gap` and `curve_pair_pose_tilt`. The row is re-cut
  there:
  `a_gather_carries_its_finished_members::at_the_pair_the_census_between_carried_members_reads_undecided_in_one_place_and_apart` (renamed below).
- 2026-12-20 — `boxfinish/nightly-1220`: **the read door (PR 8459)
  reads this census.** Over the joint's box at `Sym<Interval>`, in a
  session at the shipped dials (read door open), on main `984fda1259`
  and at every ε row: in one place the census holds one
  `SameSideInterference` (faces `1v1`/`7v1`, the overlap `f64` finds)
  beside 6 `CensusUndecidable`. 6 cm apart it holds nothing. With the
  door shut both places read only undecided findings, as above. The
  residual the row names, a margin definite at every member whose value
  reads the box twice, is what the door reads on its expression, so the
  census now tells the two apart. The row's test is re-cut as
  `at_the_pair_the_census_between_carried_members_finds_the_overlap_in_one_place_and_none_apart`
  and pins both sessions. What is left: the 6 undecided findings beside
  the overlap in one place. Whether that is still this row is the
  orchestrator's call.
- 2026-12-23 — **6 cm apart is decided with the read door shut too**:
  the census is empty there since PR 9898, which reads a straight edge's
  length off its own line and not between two placed ends. In one place
  the shut door still reads only undecided findings. The test's
  shut-and-apart arm is re-pinned to an empty census.

## Closed (2026-12-24, tracker clean-up): fixed

The title's case is decided: with the read door open (the shipped session) the copies 6 cm apart give an empty census, and since PR 9898 with the door shut too. In one place the census names the overlap that `f64` finds. `crates/editor-core/tests/a_gather_carries_its_finished_members.rs` `at_the_pair_the_census_between_carried_members_finds_the_overlap_in_one_place_and_none_apart` pins it. The six undecided findings beside a named overlap change no outcome, since the overlap already refuses the product.
