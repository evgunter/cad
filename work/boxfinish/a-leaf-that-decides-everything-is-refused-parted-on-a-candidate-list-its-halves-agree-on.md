---
id: a-leaf-that-decides-everything-is-refused-parted-on-a-candidate-list-its-halves-agree-on
kind: issue
title: A wide leaf that decides everything is refused as parted on a census candidate list, where narrower leaves over the same range certify
status: closed
branch: boxfinish/a-pair-read-apart-leaves-no-record
pr: 10267
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-24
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

**Why (traced, 2026-12-23, main `dbfc5f9a0b`).** The mark only names the
first difference: marks are left out of the comparison
(`docs/ERROR-DESIGN.md` E6). The decisions differ. Over
`[-0.35, -0.2625]` the leaf holds 313 against the witness's 293, 20 more
and none missing. Its boxes hand the census 4 more edge-edge and 4 more
edge-face pairs, and each is decided apart: 8 `pm_census_ef_residual`,
and two parallel pairs with a gap. The flush pass adds none. With the read
door shut one of those pairs is undecided, so the leaf is split first.
The narrowest leaf found that parts is 0.06 rad wide, at -0.35 (17
centres tried; none at 0.05).

**What it is.** The census's pair passes are a search over the pairs the
boxes hand on. A pair the boxes pass by leaves no record, and one the
pass decided apart did, so a wide leaf's record held rows its witness
cannot have. Splitting a parted leaf is no answer: a parting is a kernel
defect (Ev, PR 7700).

**Final state (PR 10267).** The record holds what each search came to on
each of its candidates (`geom_core::k_stats::read_candidate`). One decided
clear leaves nothing, in both lanes. Any other keeps its whole record under
its name, which says whether it was found or left unread, and the
certificate compares the names. A pair another record answers is no
candidate. A leaf that leaves unread what its witness did not is split.
