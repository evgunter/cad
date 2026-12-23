(review of PR 10166) Second look, at 32a96cac040. d11d0b24b has landed since: two doc links in `widgets.rs`, not re-run.

**M1, S2 and S4 are fixed as I reported them. Two states of M1's class are left, both in a value's row, and neither is reached by the lane's walk.** No MAJOR.

Tests: `ux/review-narrow-window-tests-2`, one commit, 24ee048d9a3, on 32a96cac040, all in `tests/review_narrow_window.rs`. 13 rows: 10 pass, 3 are red at this head (F1, F2, F3). Every row that was red last time is green, the losing-button unit tests included.

## 1. M1's class

**F1, should-fix, sure. A value's range reading pushes the whole form off its left edge.** `widgets.rs:3241` (`at_the_right_edge`), `properties.rs:1589`, `:2043`.
- Scenario: a new ring tube, `…`, `range…`, window at 360, 480 or 560. The reading's row runs out leftwards, so every row below starts 19, 17 and 9 points left of the pane: "e minor radius", the Display fold with no arrow, "roving…". It stays while the reading stands. Whole at 760.
- Cause: `at_the_right_edge` asks `place` for the width of the `…` alone, then draws the 120-point reading, its `stop` and the offer right to left in what is left.
- On main the same form ran off the right side instead, so this is a new form of an old cut.
- Row: `a_range_reading_does_not_push_the_form_off_its_left_edge`.

**F2, should-fix, sure. The offer "same value as ▾" is drawn over the number it is about.** `properties.rs:2096`, same cause.
- Scenario: the tube's two radii both typed 0.02. At 320, 760 and 800 the offer's button covers up to 22 points of the start of `= 0.02 m`, and its words run through the digits. 360 to 700 are clear.
- At 760 main draws it in the same place, so it is not new there.
- Row: `an_offer_covers_no_number`.

**Everything else I drove is whole at 360, 480, 560 and 760**: about 35 states, including a named source and its re-point, the Name ask, pending profiles of several loops, path rows, blend with edges, a boolean of two, variables, the part chooser, naming a value, and a refused text. A button breaks its words only where its label is wider than the pane.
- **320**: no button or picker is cut. Sentences lose 4 to 21 points and the tools' label field 14, because the panel is 160 wide, under the message floor. Nit, if 320 is meant to work.

**Call sites that can still draw without asking:**
- `at_the_right_edge` (`properties.rs:616`, `:1589`, `:1626`): asks, but for less than it draws.
- `ui.horizontal` in `create.rs:1141` and `:1168` (part chooser; the name truncates) and `:4060` (the label field). All fit from 360 up.

**Does the next one go red?**
- Yes, in a state the walk reaches. I put `ui.horizontal` back in the Place form's Close row: `no_tool_cuts_a_control` failed with 8 lines naming "Discard pending changes", 20 and 17 points past.
- No, in a state it does not reach. F1 and F2 stand with it green. It never opens a `…`, types a value, makes a pick beyond the held body, or opens a picker's list, and it leaves numbers and labels out by role.
- Nit: `combo`'s doc says every picker is made there, but no source scan holds that, as `no_menu_bypasses_the_door` does for menus.

## 2. S4, a second press on a number

**Typing after two presses always landed in the number pressed.** 432 presses at 320, 360, 420, 480, 560 and 760, at both ends of each number: rectangle, circle, placement (offset, slides, spins), tube, extrude, and variables with a unit picker beside them. Row: `two_presses_write_the_number_they_are_on` (passes).

An open number covered nothing in any of them, with a 40-character text in it too.

**F3, should-fix (small), sure. An open number keeps its line when the window narrows round it, and leaves the pane.** `widgets.rs:882` (`Seat::take`).
- Scenario: a path's `line to` row, its x open at 1280, then the window goes to 560, 480 or 360, as when a phone is turned. The field starts 30 to 19 points from the pane's edge and runs 37 to 48 past it, so what is typed is mostly out of sight until Escape.
- The seat could be let go when the row's width changes.
- Row: `an_open_number_is_on_screen_after_the_window_narrows`.

**Nit, sure, not new.** At 360 and 480, about ten characters typed in a rectangle's `y` run off the pane, end of text and caret with them. Main cuts the same text at its field's edge.

**Nit, sure.** The pane's scroll bar takes presses over its last 10 points, and `place` fills a line right up to the pane's edge. At 360 with two loops and `x = 0.012 m`, a press on the last 7 points of `y = 0 m` opens nothing. I did not compare main.

## 3. S2, the side panel

**The share is always what the person last chose, or the fit where they chose nothing.** Driven: no drag; inner only; outer only; outer then inner; inner then outer; outer out and back; outer to its limit. Each was resized across 360 and 1280, starting narrow or wide.
- Examples: inner dragged at 360, then 1280, gives 844, the fit. Outer at 700 of 1280 gives 196 at 360 and 700 again at 1280, with an inner drag before or after.
- Nit: a double click on the outer divider at 360 sets halves, which is already the fit, so it does not count as a choice. At 1280 it does.

## On the way
- `no_nodes_form_cuts_a_control` took 161 s here (debug, 4 cores, other jobs running), and `no_tool_cuts_a_control` 57 s alone.

**Not run:** the rest of the suite, clippy, the browser build, a larger text size. I read the `index.html` and page changes only in part and did not drive them.
