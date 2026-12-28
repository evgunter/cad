---
id: a-crossing-beside-a-whole-turns-seam-is-refused
kind: issue
title: A conic whose span is a whole turn is refused against a curve that crosses it beside its seam
status: closed
opened: 2026-12-25
priority: P1
cost: E
refs: [which-conic-is-read-across-the-other-parts-a-box-from-its-members]
closed: 2026-12-25
pr: 11154
---


**Two whole circles that cross, or a whole circle and a line, are refused at `f64` where
the crossing stands beside the seam** (`MeetRead::Window`), and answered with the seam
anywhere else. Found by the review of PR 11110.

`Polish::closest` (`crates/geom-brep/src/curve_pair/pose.rs`) searches for the closest
pair from the place where the first curve meets the other's plane, and holds the search to
the spans' ends. Where the two curves pass a little off each other, that place is off the
crossing by the miss over the planes' angle: 5e-14 m at 1e-6 rad is 5e-8 m. Beside the
seam it can lie across it. The search then stops at the seam, though the span goes on at
its other end, and the gap there is not in the band.

**The review's pair:** two circles of radius 3.4, their planes 1e-6 rad apart, the seam
2.3e-7 m from the crossing. Of 61 places a few picometres apart, 49 are refused. A box
over them answers, since it starts from another parameter, so a certified box can hold
members that do not build.

**The cure** holds the search to no end of a whole turn (`Span::search_run`) and names the
place found on the span's own turn (`Span::found_at`).
