---
id: a-creases-sign-that-jumps-at-a-knot-is-unread-or-mixed-by-the-offset-between-two-knots
kind: issue
title: Where a crease's sign jumps at a knot the edge reads no class or a mixed one by the offset between the two walls' knots
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Found by the review of PR 10661. Two cases where what an edge reads turns on where a wall's knot lies, and not on the shape.

**A sign that jumps at a knot.** A wall of degree 1 along the edge can turn from one side of the other wall to the other at a knot. Where the two walls' knots are one place, the piece before and the piece after abut, and `decide_cover` (`crates/geom-brep/src/contact.rs`) answers `Contact::Crossings`, which is no class and no finding. Where the knots lie so that the cut between them is open, the two pieces do not abut, and the same jump is `Contact::Mixed`, a finding at rest (`MixedDihedral`). So the outcome changes with the offset between two knots.

**A gentle crease that closes at an end, beside a knot.** A crease whose sine grows by 0.3 a metre from nothing at the edge's end reads its sign on plain knots. With a knot 12 or 20 ε from that end the stretch before the knot is longer than the band, so it is the edge's and not the vertex's, and its sine never leaves the band, so it reads a touch beside a crossing, `Mixed`. Main reads the same (20 ε, measured by the review). At a slope of 1 it reads the crease. A knot within ε of the end is the vertex's and changes nothing (`a_breakpoint_within_the_band_of_an_end_is_the_vertexs`, `crates/geom-brep/src/contact/two_walls_rows.rs`).

**A steep crease that closes at an end, beside a knot within ε of it**, stays undecided (`ContactRead::Crossing`), on main too: at a reach of 1, a slope of 2 with the knot 0.9 ε from the end, and a slope of 4 with it at 0.45 ε. The reading starts at the knot, where the sine is already past ε, so the end is not conceded.

**Why it matters more now.** C7 gives a change of sign a vertex, and one operation is to cut the edge there (`work/loftmatch/the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam.md`). A jump read as `Crossings` is no finding, so nothing asks for the cut, and the same jump read as `Mixed` asks for it.

**What would close it.** For the first, one answer for a jump whichever way its cut is read. For the second, reading the closing end one order down over the first stretch that is long enough to decide it, and not over the first stretch.
