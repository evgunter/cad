---
id: a-shell-that-slides-one-seam-past-another-refuses
kind: issue
title: a tee does not shell where the inset slides one pipe's seam past the other's along their loop
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `shell/marched-moved-edge`.

A run of radius 10 mm with a branch of radius 6 mm, its axis 2 mm off the run's and
its seam turned 0.4 rad, shelled by 1 mm. The branch's seam meets the loop at
`y = 2 − 6·sin 0.4 = −0.34` mm, and the inset branch's at `2 − 5·sin 0.4 = +0.05`
mm. The run's own seam is at `y = 0` on both, so the loop's edge between the two
seams would run backwards, and `topo::shell` refuses
`ReplaceFaceError::ReanchorCollapse` naming it
(`crates/topo/src/replace_face.rs`, `turned_over`; pinned by
`shell_pipe_tee::a_shell_that_slides_one_seam_past_another_refuses`).

The solid is an ordinary tee. The two seams are where the charts were cut, and no
user drew them, so the recourse the refusal gives (a thinner wall) answers a
limit of the topology that the kernel chose. The poses it hits are those where a
seam's crossing lies within about the wall's thickness of the other's.

A fix lets the two vertices pass each other: the two seams then end in the other
order on the loop, which changes which face each short edge bounds.
