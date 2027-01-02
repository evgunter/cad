---
id: a-region-of-a-cut-is-read-against-every-face-of-its-merge
kind: issue
title: Each region of a cut by solids that touch is read against every tool face of its merge, and the parts of a lost region are read twice
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [a-cut-by-tools-that-touch-names-every-tool-face-of-a-merged-one]
---

**Found** by the review of PR 11914.

A cut by a tool whose solids touch reads each of its regions against the tool's own faces (`Through::read_regions`, `crates/topo/src/boolean/material.rs`). A region under a merged face is asked of every face of the merge, whether or not the two stand near each other, so the price is the regions times the faces.

The CPU of one cut of a row of posts by a row of boxes that touch, as the review measured it (dev build, opt 0), before that PR read each region once instead of twice:

| Posts | Main | The reviewed head |
|---|---|---|
| 2 | 170 ms | 231 ms |
| 8 | 1.14 s | 1.73 s |
| 30 | 7.9 s | 15.3 s |

With each region read once, measured on another box (libraries at opt 1, CPU of one cut): 17.2 ms on main at cec9c41a54
and 19.3 ms at 19e6194f88 with 2 posts, 107.8 and 159.3 ms with 8, 0.85 and 1.22 s with 30.

Two parts of it are for nothing:

- **No box is compared first.** `met_by` (`boolean/descent.rs`) calls `region_meeting` for every candidate, and that walks both boundaries. Under a row of boxes a post meets one box or two. A test of boxes ahead of it must not turn a refusal into an answer, or say so: `region_meeting` refuses a spline carrier, or two faces of opposite sense, before it reads where anything stands. It must also keep every pair within the band. It needs `Bounds` for `boxes::face_box`, which `met_by` does not ask for.
- **The parts of a lost region are read twice.** `boolean_op_given` (`boolean/ops.rs`) reads them against the material's faces, and `Through::restate` drops that and reads them against the tool's. The review measured about 2.2 s of the 15.3 s of the cut with 30 posts. The door would have to know that its reading is dropped, or leave the parts to its callers.

**Done when** a cut by a row of boxes costs close to what the same cut cost before the regions were read, with every holding and refusal as it is, or the refusals that go away are listed.
