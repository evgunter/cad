---
id: a-gesture-that-keeps-a-named-slide-can-move-the-copy-and-says-nothing
kind: issue
title: Adding a mate to a copy whose slides read named variables can move the copy, and the gesture reports nothing
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Filed by COINCIDE's named-edit lane (PR 9917), from its review.

**What it does.** `Recording::constrain`
(`crates/editor-core/src/edit.rs`, `rebundle_by_geometry`) keeps a value
that reads a named variable or an expression as written
(`mate::seat::keeps_as_written`), and measures a number again where the
copy stands. Beside a plane or an axis mate a slide runs along a
direction the mate carries (`[placement.values]`), so the same named
number can stand the copy elsewhere. A block on a 3-in-4 slope, slid by
`along` = 0.8 and `up` = 0.6 on the target's axes, goes from (0.8, 0.6)
to (0.64, 0.48) when its base is mated to the slope; at `along` = 1.6
and `up` = 1.2 it slides 0.4. With the slides typed as numbers it stays
put.

**What is wrong.** The gesture's words say the copy moves the least way
that makes the mate hold, and here it moves further than the mate asks.
`Maintenance` has a row for a number written again (`ValueRemeasured`)
and one for a value dropped (`ValueDropped`), and none for a named value
that is kept and now reads another way, so a person sees the part move
and is told nothing.

**Owed.** Decide whether the gesture still keeps the named value there
(rewriting it as an expression would keep both the name and the place),
and report the move where it does.

A coincidence finding names no mate whose gesture moves the copy
(`coincide::edit`), which hides this from a person who follows findings
and not from one who mates by hand.
`a-carried-turn-is-kept-by-the-viewer-and-not-by-constrain` is the same
gesture's other keep rule.
