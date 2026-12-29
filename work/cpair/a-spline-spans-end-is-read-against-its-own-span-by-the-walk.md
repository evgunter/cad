---
id: a-spline-spans-end-is-read-against-its-own-span-by-the-walk
kind: issue
title: The walk reads a span's end against its own span, so a boxed end leaves its own point open
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by both reviews of PR 11769, by reading.

`walked` (`crates/geom-brep/src/curve_pair/walk.rs`) offers each span's ends first, and reads
each on both spans: `read_both((a, &[t]), (b, &feet), q, band)`. The first of the two is the
end's own span. Over a box an end is as far from itself as the box is wide, so whether it is on
its own span is open at every width past about the tolerance.

The closed forms had the same reading and no longer do: `Found::read_end`
(`crates/geom-brep/src/curve_pair.rs`) names the end on its own span (`Span::own_end`).

**Not measured:** no spline pair has been run over a box to see what the reading costs an answer.
The walk has other readings that a box leaves open
(`a-bent-rails-abutting-spans-over-a-box-leave-the-walks-window-undecided`).

**Done when** a boxed spline span clear of another by far more than the box's width leaves no
reading of its own ends open, or a measured pair shows that this reading is never what is left.
