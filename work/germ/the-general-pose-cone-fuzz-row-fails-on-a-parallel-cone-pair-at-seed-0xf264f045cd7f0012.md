---
id: the-general-pose-cone-fuzz-row-fails-on-a-parallel-cone-pair-at-seed-0xf264f045cd7f0012
kind: issue
title: topo: the_general_pose_cone_rows_agree_with_the_traced_section fails on a parallel-cone pair at seed 0xf264f045cd7f0012, on main
status: open
opened: 2026-12-07
---

## Finding

Found by EMBED's `embed/framed-support` lane (PR 8643) on 2026-12-07 in
a run of the topo suite (default ε, gate profile), and reproduced on
clean main `6c19ea4bba` alone:

    CAD_FUZZ_SEED=0xf264f045cd7f0012 CAD_FUZZ_EFFORT=1 cargo test -p topo --lib \
      boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section

"1 mismatches", on a "parallel cone" pair (cone apex near
`(36.1, 224.9, −244.2)`, α 1.4209, scale 981.8, against a parallel cone).
The closed row `general-pose-cone-fuzz-row-fails-on-parallel-cone-pairs`
(PR 4886) fixed another seed's parallel pairs. Not traced; PR 8643 does
not reach `section_cert`.
