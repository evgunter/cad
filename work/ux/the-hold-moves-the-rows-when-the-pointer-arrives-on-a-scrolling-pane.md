---
id: the-hold-moves-the-rows-when-the-pointer-arrives-on-a-scrolling-pane
kind: issue
title: The hold's give-back is painted a frame late, so the rows move as the pointer arrives
status: closed
opened: 2026-12-14
priority: P1
cost: M
branch: ux/hold-on-scroll
closed: 2026-12-14
pr: 9262
---


Found driving `app::properties_pane_tests::a_row_shown_as_written_offers_the_doors_of_its_slot`
on PR 9164, whose Draw on row makes a profile's inspector taller than the
test window, so the pane scrolls.

The row opens `range…` from a step's handle menu (the pointer on the menu's
door), moves the pointer off the pane, and then onto the proving step's
`stop`. Measured, `stop`'s top in each frame:

- after the `range…` click, the pointer on the door: 382;
- the pointer off the pane: 382;
- the frame the pointer arrives on `stop`: 418;
- the press frame: 418.

Every row of the inspector moves down by the same 36 (the two lines the
proving block drew: its sentence and `stop`). No run arrived or left
between the second and third frames: the painted runs are the same. So the
hold (`crates/viewer/src/pane/hold.rs` `settle`, from line 202) judged the
blocks above the pointer to have shrunk by 36 on the pointer's arrival and
reserved that room. The rows under a person's pointer move as it arrives,
which is what the hold exists to prevent.

The premise above, that this needs a pane taller than its window, is
wrong: in this sequence the pane's content is 207–613 in a 207–1157
clip, and the same defect is driven on short and tall panes alike. The
base `settle` judges against was right. As the pointer left the pane,
`settle`'s give-back (the `pointer.is_none()` arm) scrolled the 36 back
without asking for the pass to be drawn again, so the leaving frame
painted the held layout (`stop` at 382) and the next frame, the
pointer's arrival, the given-back one (418). The finding is a give-back
painted a frame late, on any pane.

PR 9262 gives the room back on the leaving frame, and the written
row presses `stop` where the frame before the pointer's arrival drew it,
asserting it is still there as the pointer arrives.
