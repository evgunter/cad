---
id: a-substitution-row-names-a-kept-face-the-dropped-one-does-not-meet
kind: issue
title: A substitution row names a kept face that the dropped one does not meet, and the union loses its names
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: boxfinish/a-substitution-names-a-face-it-meets
---

**Found** by the lane on `which-operand-faces-a-booleans-face-holds-follows-how-the-operand-was-written`, in the drawn family `chain` (boxes and wedges on a quarter grid, united and cut in turn), seed 5223, step 10, a union, on main at f870f95e46.

The union builds, and its record says that operand B's face `4v1` is held by A's kept face `29v3` (`SubstitutedFace { operand: B, face: 4v1, by: 29v3 }`). The finished `29v3` is on x = 1, y 0 to 1.5, z 0 to 0.75, and does not meet `4v1` in area. So `Holdings::of_records` refuses `HeldRefusal::NotUnder { member_face: (1, 4v1) }`, and in a document the node fails `NamingError::HoldingsUnread`. The user loses the document, for a row.

Nothing was parted, so it is not the fault of that row, and it stands after its cure. 1 of 9,900 operations of `chain` 5000 to 5900, and none of `wlong` 0 to 2059.

**Not traced.** It may be kin to the 2 or 3 `substituted` rows that one body has under different orders of a join's segments (`arcplug/12`, `/20`, on `review/ring-goes-with-its-partner`), which was not run.

**Done when** the row names the kept face that meets the dropped one, or is not written, and the least document of the shape is a row.
