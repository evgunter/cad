---
id: a-touch-that-is-only-rounding-is-told-by-a-test-whose-open-reading-is-dropped
kind: issue
title: Whether two curves have no root but their rounding's is dropped where a box leaves it open, on a draw and no proof
status: open
opened: 2026-12-29
priority: P2
---

**The site**: `Range::rootless` (`crates/geom-brep/src/curve_pair/pose.rs`). Two
arcs, or an arc and a line, given in one plane, whose ends have met and which come
nearest within the zero: it asks whether the extreme passes zero by no more than
the rounding of its terms (`EdgePairPose::RootSide`). Shown, no touch is offered
beside the found meeting. Not shown, the touch is offered. An undecided reading is
dropped, so nothing on the record says that members go both ways.

**What a member shows.** The two ways can answer otherwise. A line that starts on
an arc of radius 1 m, 32 µm short of where the two touch, and runs on past it, at
ε 1e-9: moved 1e-11 m into the arc, `Meetings::took_in` holds two places; moved
1e-15 m, it holds one.

**What a box does.** Drawn at `meet`, `Interval` against `f64`, with the reading
kept so that the boxes at stake are seen. Of the boxes aimed at a touch, 1,776 held
a member with another answer, and each of them left `PairWalkRead::Crosses` open
too, which asks what the offered touch is. Of some 3,500 with `RootSide` open and
that not, none held one. That is a draw, some of its poses repeated, and no proof.
No body or profile was looked for.

**Why it is not simply kept.** A tangent joint touches at every member, so the
reading straddles its rounding over any box, and no smaller box settles it. By
reading, a leaf with such a joint would never certify.

**Done when** there is a proof that `Crosses` is open wherever the members part, or
the two ways are made to answer alike.
