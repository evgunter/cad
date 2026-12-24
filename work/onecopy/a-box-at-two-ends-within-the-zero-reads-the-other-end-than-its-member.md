---
id: a-box-at-two-ends-within-the-zero-reads-the-other-end-than-its-member
kind: issue
title: Where a span's two ends lie within the zero of each other, a box reads End(Stop) and a member End(Start)
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found by the review of PR 10213; main has it too. By reading and the review's
grid, with no body driven to it.

`Span::end_rule` (`crates/geom-brep/src/curve_pair/span.rs`) reads the point's
chord to the start and then to the stop, and the first that decides zero is the
end the point is at. Where the two ends lie within the zero of each other (a
closed carrier's whole turn, or a gap shorter than the zero), a member of a box
is within the zero of both and reads `End(Start)`. Over the box the start's
chord can be undecided while the stop's decides zero, and then the box reads
`End(Stop)`. Both are true, and the record tells them apart.

**Closes when** a point within the zero of both ends reads one end, or both, in
every lane, or a reason is given at `end_rule` why no answer turns on which.
