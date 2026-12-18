---
id: main-red-a-shell-whose-tori-meet-along-circles-reads-b5-pads-past-its-pin
kind: issue
title: Main red (slow set): a_shell_whose_tori_meet_along_circles_keeps_each_torus_a_region reads B5 pads 8.55e-5 against its 3.35e-5 pin at 1e-9
status: closed
opened: 2026-12-17
priority: P1
cost: E
closed: 2026-12-18
pr: 9576
branch: green/torus-shell-pads
---


Found by SPLICE lane I while gating PR 9508, on 2026-12-17. The row is in `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs:501`, `a_shell_whose_tori_meet_along_circles_keeps_each_torus_a_region`, and is in sweep's slow set.

At ε 1e-9 it fails on its B5 pad pin: the widest pad reads 8.55e-5, and the pin is 3.35e-5. Main gives identical pads, so it is not 9508's.

It has been red longer than that. `work/embed/log.md` (2026-12-06 18:27Z, EMBEDCHART's torus-carrier probe) lists it among the four sweep failures that "fail identically without the probe". No work item held it until this row.

The numbers it pins are described in `work/spiricarm/a-long-plane-face-cut-by-a-torus-reads-a-wide-pad-about-a-point-off-its-plane.md`. That row names this test as the guard of the region partition, "not this item's row". Nobody has bisected it yet. The first step is to find whether the pads widened, which means re-pinning against a cause, or whether the partition itself moved.

## Closed

(GREEN, lane B, PR 9576, 2026-12-18) Re-blessed, not a partition move. A first-parent bisect at ε 1e-9 from cb4ff30253 (green) to bba0fa71a1 (red) lands on 93f574113e, PR 7884's merge (quad, one budget per question spent widest first, resolution read over the whole surface). That PR reads the pinned resolution over the whole measured surface, the bar's planar faces included, where it was read per curved face, and it did not run the slow set. The row is now pinned at main's readings: 2.52× and 8.55e-5 at 1e-6 and 1e-9, 10.5× and 1.01e-5 at 1e-12 (it was 2.83×, 3.35e-5 and 80.8×, 8.53e-7 at 1e-9 and 1e-12). The cause is in the test's doc. Probes at the final pins: default eps 50249853003 and 1e-12 50250896706 pass.
