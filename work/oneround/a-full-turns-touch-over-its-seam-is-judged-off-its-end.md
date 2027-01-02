---
id: a-full-turns-touch-over-its-seam-is-judged-off-its-end
kind: issue
title: The conic judge calls a right answer wrong where a full-turn arc's seam lies inside a touch
status: closed
opened: 2027-01-02
closed: 2027-01-02
branch: oneround/conic-distance-pose
priority: P3
---

**`curve_face::conic_oracle::settled_outside` refuses some right answers of `cross` on a full-turn arc.** Where both true roots lie in one touch and the arc's seam lies inside it, `cross` gives one meeting, held at the start and named a turn on, or joined to both ends. The judge's end arm compares the end with the root's copy nearest the middle of the arc (`place`), which is the one at the other end, and reads the run the long way round. Its count of the true roots does the same. `joined`, which reads the copy nearest the end, is there, and is used only for an end that holds no meeting.

**The answers are right**, as far as printed: 9 answers, on arcs `(0.3, 0.3 + 2π)` at ε 1e-6, over conics of 6 to 50 µm. In each the run from the end through the seam to the root stays within 6e-7 m of the cone. Over about 40,500 full-turn draws the judge calls 1 to 10 wrong a round of 13,500, on main's form of a cone and on the one of `oneround/cone-conic-form-about-the-held-point`.

One pose: a cone of half-angle 0.9859932228976293 with the circle's point 3.6781549458358557e-3 m from its apex, an ellipse of semi-axes 1.4142503742278743e-5 and 2.800386516346738e-6, true roots 0.1331 and 6.28319, met at 6.349 and held at the start. The draw's frame is not in this record.

**Closed by `oneround/conic-distance-pose`.** The end arm and its count of the true roots both read the copy nearest the end, and `conic_quadric::distance_rows::a_full_turn_seamed_inside_a_touch_is_read` holds five seams inside one touch at the three ε.

**Done when** the judge reads an end and its roots by the copies nearest that end, and a row of a full-turn arc seamed inside a touch is judged right.
