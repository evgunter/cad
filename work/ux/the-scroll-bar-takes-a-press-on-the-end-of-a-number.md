---
id: the-scroll-bar-takes-a-press-on-the-end-of-a-number
kind: issue
title: A pane's scroll bar floats over the last 10 points of its rows and takes the press on a number that ends there
status: open
opened: 2026-12-23
priority: P2
cost: S
---

Found by the second review of PR 10166 (`ux/narrow-window`).

**What happens.** A pane that is too low for its rows shows egui's
floating scroll bar, 10 points wide, over the right-hand end of the rows
(`crates/viewer/src/app.rs:4255`, `ScrollArea::both`; the variables' own is
at `:4228`). A press there is the bar's. A number is often drawn up to that
edge, so a press on its last 10 points does not open it. In a profile of
four loops, with the window 620 points high and between 540 and 900 wide,
23 numbers ended there and 20 of them did not open.

Main makes the same scroll area with the same bar, so it is not that PR's.
Its test was not run on main, which has no way to list what is pressable.

**Two fixes were tried there and taken out.**

- *The pane's rows always end 10 points short of its edge.* It costs a
  line where a row just fits: in a window 1,400 points wide, a path's
  `line to` with `y = 12 mm` takes two, so `Add step` moves from under the
  pointer that presses it
  (`path_steps::driven::a_corner_is_one_press_and_two_numbers` goes red).
- *The bar has room of its own only while it is shown*
  (`spacing.scroll.floating_allocated_width`). The rows then wrap anew as it
  arrives, and a reading or a refusal arriving can be what brings it, under
  a pointer at rest. The tests of the panes were not all run on this one.

**What would do.** Room in the rows themselves, so that the first costs
nothing: a step's two pickers are wider than their words. Or a bar that
takes no press where a control is under it.
