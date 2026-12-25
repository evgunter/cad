---
id: the-checks-window-clips-its-findings-in-a-narrow-window
kind: issue
title: in a phone-wide window the Checks window cuts its findings off at the right edge
status: closed
opened: 2026-12-13
priority: P3
cost: E
refs: [the-checks-window-covers-the-toolbar]
branch: ux/narrow-window
pr: 10166
closed: 2026-12-23
---

## Finding

This predates PR 9146; that PR's STYLE review noticed it. Driven at
`window 360 800` on `die_tool`, then `click "checks: *"`: each
finding's sentence wraps at a width wider than the window. Every
line loses its last few characters at the window's right edge
("check unproven-coincidenc…", "shares one point with the seam
meric…"). The Checks window (`ViewerApp::checks_window`,
`crates/viewer/src/app.rs`) asks for `default_width(420.0)` and lays
each row out `horizontal_top` (severity, the subject button, then the
sentence). At 360 points the 420 default no longer fits, and the
sentence wraps at the width the row was laid out for, not the width
on screen.

No open row covers this. The closed
`work/chrome/an-auto-sized-window-makes-available-width-last-frames-content`
is the same family (a window's `available_width` ratchets). Wanted:
the window is never wider than its room (`floating_window_room`), and
a finding's sentence wraps at the width actually shown, as the Add
part chooser's `part_window` pins its width to its opener.

The product door's button is cut too, in that window and in Properties.
Measured in the review of PR 9989 at `window 400 800`, on a body whose
name is 60 letters long. In the Checks window the button's first line
ends at "mounting plate int", so what goes off screen is that the press
puts the body into the world. In Properties the right 25 to 32 points of
the button are clipped, as the controls beside it are. At 760 points and
over both are read whole
(`a_long_label_is_read_whole_in_half_a_window`,
`crates/viewer/tests/product_door_words.rs`).

## Closed (2026-12-23)

PR 10166. The window takes the width that it has, and a finding is laid out in it.
