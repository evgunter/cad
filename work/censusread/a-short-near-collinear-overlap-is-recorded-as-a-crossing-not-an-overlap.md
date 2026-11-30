---
id: a-short-near-collinear-overlap-is-recorded-as-a-crossing-not-an-overlap
kind: issue
title: Census: two near-collinear line edges overlapping over a short stretch within the band are given a crossing at a point, not an overlap
status: open
opened: 2026-11-30
design: true
priority: P3
cost: M
---


Found by `oneround/reach-from-the-read-point` (PR 7661, fix-pass item X8) while reading `crates/topo/src/census.rs` `parallel_reading`'s consumers. **Nothing is known wrong.** This is a question of which class a pair is owed, not a defect shown.

**The pose** is the row `census::parallel_reading_rows::the_parallel_screens_definite_sign_reads_the_shorter_span`:
- one line span 10 long on `x̂`;
- a second, 1 long, from `(9.95, 0, 0)`, tilted off it at the sine `2·10⁻⁸`, so the two overlap over the last `0.05` of the long one;
- the band `(10⁻⁹, 10⁻⁸)`.

Over the overlap the two stand within `10⁻⁹` of each other.

**What the pair is given today.**
- `parallel_reading` (`pm_census_ee_parallel`) levers the sine at the shorter span's length (1) and reads it definite (`2·10⁻⁸`). That routes the pair away from the overlap reading:
  - `ee_meeting` sends it to `crossing_reading`, which reads the lines' closest point and its gap, and on a Zero gap gives `Meeting::Cross`: a crossing at one point;
  - `parallel_overlap` answers "no overlap" (`Some(None)`).
- Their consumers record that meeting as an `EdgeEdgeCross` (an `UnrecordedContact` unless a declared pair backs it, `sweep_edge_edge` / pass 5), not as an `EdgeEdgeOverlap` along the stretch.
- The stretch is one the overlap reading (`collinear_overlap`) would have read as a collinear overlap within the band, had the screen read Zero.

**Why the lever is not the question.** The crossing reading's question is over both whole spans (`settle_in_band`'s argument is made at the shorter span's length). Levering the screen at the overlap's length instead would read every square crossing parallel, since two spans crossing square have projections that overlap over a point. PR 7661 pins that with a second assertion in the same row.

**The question.** Is a pair that stands within the band over a short partial overlap, and diverges past it over the shorter span, owed a crossing (today) or an overlap record over the stretch? If an overlap:
- which reading decides it (a second screen over the overlap after a definite first one, or `crossing_reading` reporting its in-band run);
- what the records' consumers (the census findings, the declared-pair backing) read of a short overlap.

That choice binds the census's classes, so it is a design item.

**Band and price:** P3, since no wrong verdict is known and the pose is a sliver. M: a second screen and its rows, and a read of each consumer of `Meeting::Cross` against `Meeting::Overlap`.
