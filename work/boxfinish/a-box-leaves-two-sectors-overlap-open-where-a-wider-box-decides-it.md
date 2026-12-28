---
id: a-box-leaves-two-sectors-overlap-open-where-a-wider-box-decides-it
kind: issue
title: A box leaves SectorPairRead::Overlap open, and refuses the operation, where a wider box builds
status: open
opened: 2026-12-28
priority: P2
cost: S
---

**Found** choosing a box for `a_box_whose_second_run_is_undecided_is_not_refused_for_its_members`
(`crates/sweep/tests/two_lines_of_one_solid_over_a_box.rs`). A slab, less three wedges on one line in
its top. One end of one wedge moves by `s`, and nothing passes anything: every member builds one body,
with one record.

Over s = 0 ± h, `Sym<Interval>` (forms of 64 terms, degree 8), at seventeen widths from 2e-5 to 8e-3:

| ε | builds | open, h | builds again | open, h |
|---|---|---|---|---|
| 1.37e-12 | to 7e-5 | 1e-4 to 2e-4 | 2.8e-4 to 4e-3 | from 5.6e-3 |
| 1e-9 | to 2.8e-4 | 4e-4 to 1e-3 | 1.4e-3 to 4e-3 | from 5.6e-3 |
| 1e-6 | to 2e-3 | from 2.8e-3 | | |

Where it is open, `topo::SectorPairRead::Overlap` is left so (`sector_overlap`,
`crates/topo/src/boolean/sectors.rs`); at 1e-9 and ± 1e-3 of a pose beside this one its margin is
[-7.2e-4, 7.2e-4]. The operation then refuses, by that reading or by the first run's refusal beside it.
No box answers wrongly. A box so refused is split, and its halves decide.

**Not traced.** The widths go with ε, so some reading before it turns over in the box where a gap of
the box's own width comes near the band, and a wider box reads the same place by another way.

**Done when** it is known which reading that is, and the box of each of these widths either builds or
says why no box of its width can.
