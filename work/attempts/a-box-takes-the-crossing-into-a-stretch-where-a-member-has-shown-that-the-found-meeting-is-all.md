---
id: a-box-takes-the-crossing-into-a-stretch-where-a-member-has-shown-that-the-found-meeting-is-all
kind: issue
title: Over a box, a line across a conic's plane can take its crossing into the found meeting's stretch where a member takes in none
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P2
---

**The site**: `one_stretch`, asked by `line_conic`
(`crates/geom-brep/src/curve_pair/pose.rs`). A line across a conic's plane has been
met at an end. `EdgePairPose::FoundOne` proves that all of the two within the band is
one stretch. Shown, no crossing is offered. Not shown, it is offered, and an undecided
reading is dropped.

The proof is that there is no second meeting. It does not say where the crossing
stands: at a shallow lean `ν` the end can be on the conic by up to ε and the crossing
`ε/ν` along from it, past its ring. So where it is offered it is a place that the
meeting's stretch took in, and where it is not, `Meetings::took_in` is empty.

**A failing pose**, at ε 1e-9: a circle of radius 1 about the origin, on [0, 1.5], and
a line through (1, 0, −0.3 ε), leaning out of the plane by `λ` and turned 1e-9 off the
tangent, from 0.005 short of that point to 0.005 past it. With `λ` over 1 % either way
of 0.00341995, the box answers the one meeting with the crossing taken in. The member
at 0.1 % over the middle answers the same meeting with nothing taken in. The middle
agrees with the box, record and all.

**Drawn at `meet`** (`zz_space`, `attempts/touch-draws`, `b5a85af09b1`), `Interval` against 41 `f64` members, 90,000 lines through a point
of a circle with their lean about the threshold: of 430 boxes that answer with nothing
undecided and hold members on both sides of it, 67 hold a member that answers
otherwise, and each of the 67 has its middle's answer and record. The meetings listed
are the same in all of them.

**Who reads it.** `took_in` is read by `profile`, of pairs given in one plane, where
this arm is not asked. No reader of it in space was found.

**The cure looks small**: keep the reading as `in_zero` keeps its own. What that costs
in leaves is not measured.

**Done when** such a box leaves the reading undecided, or takes in what each member does.

## Closed (2026-12-29)

`one_stretch` keeps an undecided reading, as `in_zero` does (`proved_or_parted`). The pose is
`found_meeting_rows::a_box_across_the_crossings_threshold_is_left_open`.

The draw above again, 90,000 lines: 16,958 boxes answer with nothing open without the
cure, and 68 hold a member that answers otherwise. With it 16,555 do and none does. In
draws that are not aimed at the threshold (9,043 silent boxes of a line and a circle or
an ellipse, at three tolerances) no box is opened by it.
