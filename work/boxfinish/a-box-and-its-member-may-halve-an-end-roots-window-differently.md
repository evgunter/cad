---
id: a-box-and-its-member-may-halve-an-end-roots-window-differently
kind: issue
title: A box and its member may halve an end root's window differently, and then record differently with nothing open
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`geom_brep::curve_face::end_root::end_window` halves its window until a test is shown, and
tries a higher pivot where none is. A box may halve once more than a member of it, or take
another pivot. Each window is certified, and no root lies between the two ends, so no answer on
the roots changes. But the verdicts do, and `curve_face::cross` reads the rest of the span from
another place. Where nothing is left open the leaf parts, and is refused and not split.

**Measured** over 2,800 drawn poses a width (a flare's arc, an elbow's arc and a ball's meridian
on a wall; a wall's ruling on a torus and on a ball), sizes 0.05 to 20, every size and angle
boxed apart, each box against a member:

| relative width | both answer | halved differently | parted, nothing open |
|---|---|---|---|
| 1e-9 | 2,147 | 0 | 0 |
| 1e-6 | 1,643 | 0 | 0 |
| 1e-3 | 1,514 | 111 | 102 |

Of the 111, 100 took another pivot.

**Owed**, the first thing to try. "The largest halving that passes" is true of a member where a
step is shown and the one before it is shown to fail. Where the one before is undecided over the
box, leave that one reading open, so that the leaf splits and does not part.
