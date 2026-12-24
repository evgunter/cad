---
id: a-meeting-is-passed-over-where-an-arc-stops-between-an-ends-partner-and-its-nearest-point
kind: issue
title: A meeting could be passed over where the arc stops between a line's end's own partner and its nearest point, the end's gap in the last half percent of the escalation
status: closed
opened: 2026-12-24
closed: 2026-12-24
branch: boxfinish/a-short-arcs-two-ends
priority: P2
cost: E
---

Found in PR 10287's last pass, by the proof. **No pose is known.** It would be a
wrong answer: a silent miss, however narrow.

`crates/geom-brep/src/curve_pair/pose.rs`, "A root past a span's end", drops a root
where every end is proved within the escalation `e` of the other curve or past the
way out. "Within `e`" is asked of the other CARRIER, and the end's own reading is
taken against its SPAN. Under the bound by the bend, the end `E` can be within `e`
of its nearest point `N` on the carrier while its own partner `Q`, on the arc, is
just past `e`, and the arc stops between the two. `E` then reads clear, and what the
walk comes from is passed over. A meeting comes to `Q` with `|R| ≤ z`, so `E`'s gap
has to be past `√(e² − z²)`, the last half percent of `e` at `e = 10z`. (By the lean's
bound a near miss alone is passed over.)

## Owed

Under the bend's bound, an end near enough and not merely within `e`: `n = (√(e² −
z²) − σz)/√(1 + σ²)`, `σ` the sine of the line's lean. Then `Q` of a meeting is within
`e` of `E`, and `E` is on the list or held.

**Counted** on 76,000 reads of a review's lines and conics, against `e`: `√(e² − z²)`,
which `n` is to within `σ`, changes none, and `e − z` turns 26 answers into refusals.
Asking whether the end is near the span turns 2,180. Asking it of the root's gap,
`√(z² + g²) + t ≤ e`, is not the same question: it keeps every root farther off than
`e`, whatever the end reads.

**Closes when** the page's last paragraph proves that no meeting is passed over, by
either bound.

## 2026-12-24: cured

An end answers within `n` where the bend's bound alone holds (`Slant::way_out`,
`WayOut::near`), and the page has the proof for both bounds. The row is
`found_meeting_rows`' `an_end_just_within_the_escalation_does_not_answer_by_the_bend`.
