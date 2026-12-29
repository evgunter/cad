---
id: two-lines-meeting-beside-an-end-answer-in-one-order-and-refuse-in-the-other
kind: issue
title: two skew lines that meet beside an end answer in one order of the spans and refuse in the other
status: closed
opened: 2026-12-24
priority: P3
cost: M
closed: 2026-12-27
pr: 11827
---


**The pose places a crossing on the first line** (`line_line` in
`crates/geom-brep/src/curve_pair/pose.rs`), and each span is then asked
whether it holds that one point. Where a skew line passes another within
the zero `ε` beside its end, the answer turns on which line the point is on.

**The pose**, at `ε = 1e-9`: `a` is a metre along x, and `b` passes `0.9ε`
inside `a`'s end and `0.9ε` above it, half a metre each way.

- `meet(a, b)`: the point is on `a`, `0.9ε` from its end by the chord. It
  is that end's meeting.
- `meet(b, a)`: the point is on `b`, `0.9·√2 ε = 1.27ε` from `a`'s end.
  The chord reads in the band and the pair refuses.

The end itself does not settle it: it stands `ε·√(0.9² + (0.9·sin θ)²)`
off `b`, `θ` the lines' angle, so it is in the band too for all but shallow
angles. The row `a_skew_meeting_beside_an_end_is_that_ends`
(`curve_pair/lines_beside_rows.rs`) pins both orders of five such poses at
three angles. Main read them the same way before PR 10373, which changed
neither order.

**It is loud**: the pair refuses, and never reads apart.

**Done when** the two orders answer alike. One way is to place the point on
the line whose end it is nearer to, as a choice between two sound readings
(`k_stats::choose`), as two conics across planes choose theirs.

## Closed (2026-12-27)

The crossing of two lines is read as a point of one and its foot on the other,
from the second line where the first leaves something open
(`Found::read_crossing`), and an answer of either speaks for the pair. Both orders of the five poses answer at the three angles, and at `K`
near 2, in the same row. On `boxfinish/an-on-carrier-gap-over-a-box`.
