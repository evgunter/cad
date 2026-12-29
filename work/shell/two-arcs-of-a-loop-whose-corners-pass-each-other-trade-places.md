---
id: two-arcs-of-a-loop-whose-corners-pass-each-other-trade-places
kind: issue
title: where the two corners of a loop pass each other and no cut comes off, each arc keeps its name and stands where the other did
status: open
opened: 2026-12-29
---

Found by `shell/seam-slides`, which left it as it was on main.

A loop round two walls of one seam each has two corners and two arcs. Where an
inset slides one seam past the other, each arc of the moved loop still runs from
the corner it ran from to the corner it ran to, so nothing refuses and every cell
keeps its key. But the short arc is now most of the turn, and the long one is what
was the short one. A name put on the short arc finds the long one on the cavity.

A frustum about `z`, 10 mm at `z = 0` and half a millimetre less for each up, its
seam 1.429 rad round; a rod of 6 mm out of its top, tilted 0.1 rad toward `x`, its
seam at a right angle to the tilt. Shelled by 1 mm, the seams pass, the shell is
sound, and the arc of 0.4 mm is said to be one whose middle is 11 mm from it.

Where a line of cuts of that loop comes off for another reason, the pass is read
(`cuts::TakenOff::passed`) and each arc is a part of the two
(`shell_pipe_tee::two_seams_that_pass_on_a_loop_round_both_walls_shell`). A fix
asks the same on a move that took nothing off: whether two corners of one loop
passed each other, and what the arcs between them then are.
