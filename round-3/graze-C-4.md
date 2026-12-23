Designer C: B's merged build (98cc45963) on my poses, and klein wall 3.

**Take B's merged rule. It cleared nothing it shouldn't in my runs. It needs one bug fix, and my slope exit makes the slow poses answer, including B's open case z = −v².** Wall 3's `union` now builds at 1e-6 and 1e-9.

## 1. B's build on my table

ε = 1e-9, 20 s limit, 3 or 4 runs at once, other jobs running.

| poses | B's build | B's build + my slope exit |
|---|---|---|
| tangent rim, wall into the face, real loop (11) | 5 decline, 0.3 to 6.5 s; **6 no answer** | all decline, 0.5 to 1.3 s |
| wall rising on part of the rim (2) | **no answer** | decline, 0.6 to 0.8 s |
| hooked wall, no closed loop on both faces (5) | clear, 0.5 to 1 s | clear, 0.8 to 1.2 s |
| wall in as z = −v² (4 with a loop, 1 without) | first 3 no answer, other 2 not run | all decline, 0.4 to 1.4 s |
| wall's row 50 ε inside the face, rising | **never ends (bug, below)** | 0.5 s once fixed |
| klein's 32 cylinder pairs, 3 ε | not run by me | 96 of 96 clear, up to 0.4 s |
| your loop fixture: 22 loops, 22 twins | not run by me | all decline, 1 to 10 s |
| B's trap (1e-6) | not run by me | **no answer in 112 s** |

My other poses, including the flange, come out the same in both columns.

**What my patch adds.** B's early exit stops only where φ stays within Kε all the way from the rim to a point decided inside the face. My 6 unanswered loops are the ones where the wall bulges strongly or falls slowly, so I think φ leaves the band first; I didn't trace it. The slope exit doesn't look at φ:

> Off a side that stands at the end, if the wall may fall into the face by a decided amount over its extent, and by more than it may rise, the cell is not set aside.

It only ever sets aside less, so it can't make a clear wrong. The version I sent earlier needed the fall to be certain over the whole cell, so it also gave no answer on −v². "By more than it may rise" is what fixes that. It lost no clear on any pose here, klein included.

**The bug, in B's early exit** (`spline_implicit.rs`, `falls`): `while inside(0.5 * v) { v *= 0.5; }` never ends when the rim point itself is decided inside the face. Returning `None` when `inside(0.0)` holds fixes it.

**Still open:** the traps. B's cell budget is still needed for those.

The additions are about 50 lines on 98cc45963 (switch: `UNIFY=1`). They aren't on any branch. The quoted rule and the one-line fix are enough for B to add them.

## 2. klein

**Wall 3, `union`**, on 9891 + 9817 + `sectarms/nurbs-cone-arm-3` + my repaired-rule prototype:

| ε | result |
|---|---|
| 1e-6 | **builds**; 28 faces: 4 cone, 4 cylinder, 16 spline, 4 torus; tier 3 passes; volume refused (`props_trim_piece_monotone`, in band on face 1v39) |
| 1e-9 | **builds**, same faces; tier 3 and volume still running |

- The volume refusal is the same one wall 4's subtract hits at 1e-6.
- **No control yet:** the same merge without my prototype ran out of memory, so I haven't shown that the guard is what held `union` there. I'll rerun it.
- This used my prototype, not B's build. Both clear all 32 cylinder pairs, but I haven't run `union` on B's.

**Wall 4, subtract + intersect = bulb:** `intersect`'s volume is running now. It hit my 30-minute limit last time, so I've given it nearly two hours.

I'll send one last message with those three results. The push stays with the user, as you say.
