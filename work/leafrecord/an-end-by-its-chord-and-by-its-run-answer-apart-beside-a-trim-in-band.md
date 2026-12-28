---
id: an-end-by-its-chord-and-by-its-run-answer-apart-beside-a-trim-in-band
kind: issue
title: A crossing at an edge's end is the end's by its chord, and by its run is refused beside a trim edge in the band's gap
status: open
opened: 2026-12-28
priority: P3
---

**Nothing is known to reach it.** It was measured on the reader alone.

An edge's crossing with a surface that stands at the edge's end is `OnSpan::End` where the chord from the root to the end
is within the zero, and `OnSpan::Joined` where the run between them is on the surface (`Span::place_root`,
`crates/geom-brep/src/curve_pair/span.rs`). `face_crossings` (`crates/topo/src/boolean/face_reading.rs`) reads the face's
trim over a joined run and not beside a chord. A box may show the run where a member shows the chord.

**Measured** on main `1f24470c457`, ε 1e-9: a ruling of a wall that ends `off` under the wall's rim, its root `long` inside that end, the
one crossing handed to `face_crossings` once each way. Lengths are in zeros, K is 10.

| the rim from the end | the run | by its chord | by its run |
|---|---|---|---|
| within half a zero, or 20 and past the run | 0 to 1e6 | the end's | the end's |
| 3 either way, and 1 below the end | 0 to 1e6 | the end's | refused beside the trim |
| 20 below the end | 11 and longer | the end's | a crossing of the trim |

A chord that reads zero has no run as long as the last line's. So where both can be shown the run's answer agrees or
refuses.

**Done** when a crossing at an end is read by one question that both ways answer, or a document is found that needs it
and this row is ranked by it.
