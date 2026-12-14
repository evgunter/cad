---
id: the-hold-moves-the-rows-when-the-pointer-arrives-on-a-scrolling-pane
kind: issue
title: The hold moves the rows when the pointer arrives on a pane taller than its window
status: dispatched
opened: 2026-12-14
priority: P1
cost: M
branch: ux/hold-on-scroll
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

With the same document and no Draw on row (the pane shorter than its
window) the rows stay put. That suggests the base `settle` judges against
(`hold.base`, from `hold.last` moved by `hold.last_moves`) is off by the
proving block's height once the pane scrolls. It may come from the block
arriving while the pointer was in the menu, and the room being given back
when the pointer left. Not traced further.

The row now clicks `stop` where it stands once the pointer is on it, so it
does not depend on this. A row for this defect would drive the same
sequence in a window shorter than the pane, and assert that `stop`'s top is
the same before and after the pointer arrives.
