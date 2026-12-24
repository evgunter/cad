---
id: a-leaf-that-decides-everything-is-refused-parted-on-a-candidate-list-its-halves-agree-on
kind: issue
title: A wide leaf that decides everything is refused as parted on a census candidate list, where narrower leaves over the same range certify
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Found while re-pinning
`the_gather_under_a_union_driven_certifies_its_leaves`
(`crates/editor-core/tests/a_gather_records_its_gate_once_at_every_taker.rs`),
on main at `ee46b62508` plus that re-pin.

**What happens (measured).** The row's document (a gather of a union
turned about z by a driven angle and one copy at rest 6 cm away, taken by
a union), driven with a budget of 40 leaves:

| Half-width (rad) | Read door open (shipped): certified / refused | Shut |
|---|---|---|
| 0.3 | 8 / 0 | 8 / 0 |
| 0.35 | 5 / 3 | 14 / 0 |
| 0.4 | 3 / 5 | 16 / 0 |
| 0.5 | 10 / 4 | 21 / 0 |
| 0.6 | 8 / 8 | 33 / 3 |
| 0.8 | 3 / 13 | 22 / 18 |

At 0.35 the three refused leaves, `[-0.35, -0.2625]`, `[-0.2625, -0.175]`
and `[0.2625, 0.35]`, are each `parted` in the choices at
`mark:census_flush_pairs`, step 51. The reasons at the other widths were
not read.

**Why (read, not traced).** The mark is the list of later faces whose
boxes meet a face's (`crates/topo/src/census.rs`, `FLUSH_PAIRS`). A
face's box over a wide leaf is wider than at the witness, so it can meet
more, and the lists differ with no decision turned. The drive refuses a
parted leaf at once (`crates/editor-core/src/drive.rs`, module docs) and
splits only an undecided one. With the door shut the wide leaf has
undecided readings, so it is split, and its parts, whose lists match,
certify. So a leaf that decides more ends up certifying less.

**Final state.** The shipped drive certifies at least what the drive with
the read door shut does over this document: a wide leaf is not lost to a
list of candidates that its halves agree on. Either a parting on a
candidate mark alone splits the leaf, or a list admitted by box overlap is
not on the record where every extra pair is decided to add nothing. The
first spends budget on leaves that part at every width, so measure both
over the box-lane suites and the tour before choosing.
