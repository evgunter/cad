---
id: a-box-at-two-ends-within-the-zero-reads-the-other-end-than-its-member
kind: issue
title: Where a span's two ends lie within the zero of each other, a box reads End(Stop) and a member End(Start)
status: closed
opened: 2026-12-23
priority: P3
cost: E
closed: 2026-12-24
pr: 10746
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

## Closed (PR 10746, 2026-12-24)

By the second of the two ends: the reason is at `Span::end_rule`. Where the box reads the stop for want of the start's chord, that undecided chord stays on the log beside the answer, so no leaf certifies on it. `a_box_at_two_near_ends_leaves_the_starts_chord_on_the_log` holds that for each reader of a span. topo's readers that take the record off use the end as a cut or as its vertex.
