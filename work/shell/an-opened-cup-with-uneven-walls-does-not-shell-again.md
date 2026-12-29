---
id: an-opened-cup-with-uneven-walls-does-not-shell-again
kind: issue
title: A cup opened square refuses a second shell where four planes meet at a corner of its mouth, or where two of its faces run smoothly together there
status: open
opened: 2026-12-29
priority: P1
cost: M
---

What `shell_open` opens square is a finished body, and a user can shell it
again. Two kinds refuse (`ShellError::Face`), pinned in
`an_opened_body_is_cut_and_shelled_again`
(`crates/sweep/tests/shell_square_ends.rs`), with a wall of 0.3 and then one
of 0.05:

- **A cup whose walls lean by different angles** (tangents -0.3, -0.1, 0.2 and
  0 on a foot of 6 by 4, 3 high). The ends of two walls and the walls' own
  faces are four planes at a corner of the mouth, in general position, and the
  move of a corner takes four only where they stay in one point. In an evenly
  drafted cup they do, and it shells again.
- **The block of 6 by 4 by 3 with all its edges rounded by 0.4, opened at its
  flat top.** Two of the faces at the mouth run smoothly together, and the move
  of the corner on their common edge is not read. A cup with drafted walls and
  rounded corners has the same.

The same sharp cups opened flat have three planes at each corner of the mouth
and shell again. The smooth half may go with
`work/shell/a-smooth-joints-corner-refuses-on-a-gap-of-one-rounding.md`. The
first wants a corner of four planes that part when they move to become an edge,
or the ends of the second shell to be laid out as the first's are.
