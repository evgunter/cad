---
id: the-general-pose-cone-fuzz-row-fails-at-seed-0xadc3f60beda619bb
kind: issue
title: The general-pose cone fuzz row fails at seed 0xadc3f60beda619bb, on a probe of EMBEDWALK's loft-cut head that does not reach section_cert
status: closed
opened: 2026-12-16
closed: 2026-12-24
priority: P2
---


## Finding

From EMBEDWALK's `loft-cut` lane (PR 9448), 2026-12-16. The random
`topo` fuzz row
`section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section`
failed at seed `0xadc3f60beda619bb` in a `topo` slow-set probe (run
49717612990, `slow=true`, default ε). The probe ran on a branch carrying
PR 9448's `split_axis` change with PR 8991's `joins` guard switched off.
Neither change is on any path this fuzz row calls (it does not reach
the clearance walk). The failure was a mismatch against the traced
section. Its detail is in the run's log; the lane did not trace it.

Reproduce with the seed. Whether it is one of this program's open
general-pose cone rows at a new seed was not checked.

## Closed (2026-12-24, tracker clean-up): merged into `the-general-pose-cone-fuzzer-refuses-a-ruling-straddle-far-from-every-degeneracy-at-1e-12`

An untraced seed of the same fuzz row. The survivor carries the seed.
