---
id: a-thin-outline-makes-add-loop-search-an-unbounded-grid
kind: issue
title: Add … loop searches a grid whose size is the outline's aspect ratio, so a sliver outline freezes the window
status: open
opened: 2026-12-25
priority: P3
cost: E
---


`template_steps` (`crates/viewer/src/drafts.rs:2969`) steps its grid by
`round_step(w.min(h) / 16.0, …)`, a sixteenth of the outline's SHORTER
side, and `free_spot` (`crates/viewer/src/drafts.rs:3079`) visits every
grid point of the whole box, testing each against every segment of every
drawn loop. The number of points is about `16·16·(longer / shorter)` and
up to about six times that where the step rounds down, with no cap. It
runs on the UI thread, in the click on `Add … loop`
(`pane/profile.rs`, `new_loop`).

Input: `drawn = [[0,0], [1,0], [1,1e-9], [0,1e-9]]` with the unit at
metres. The step is 5e-11, so the grid is 2e10 by 20 points and the click
does not return. An outline that only rounding keeps from being flat is
worse: `placed_among` hands over a loop not closed yet as it is drawn
alone, so three nearly collinear points a rounding apart give a step near
1e-18. The filter in `template_steps` asks only for three points, and
`round_step` guards only a side of exactly zero.

Wanted: a bound on the grid's points, for example a separate count along
each side (a fixed number of rows and columns, each rounded in the unit),
or `None` ("no room") where the shorter side is below what the unit can
say. `crates/viewer/src/drafts.rs`'s template tests are where a row with
a sliver outline goes; it must come back, with a loop or with `None`.

Read from the code, not run. Not checked: which verbs draw an unclosed
loop that is flat but for rounding.

## Read 2026-12-26 (nothing run)

Still so: `template_steps` and `free_spot` (`crates/viewer/src/drafts.rs`) have no cap.
Which outlines reach it? Any drawn loop of three points or more: `placed_among` returns the
preview's loops as they are, closed or not, and otherwise `drawn_alone`'s, which asks only for
three points (`crates/viewer/src/pane/profile.rs`). Neither asks for an area.
An outline flat exactly along x or y does not hang by this route: its shorter side is 0, and
`round_step` answers one whole unit. It is a flat one off by a rounding that does.
A `None` from `template_steps` already has its words: the `Add … loop` click then says "there is no
room inside the outline for a new … loop". So the `None` cure needs no new message.
