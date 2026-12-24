---
id: an-end-past-an-arcs-gap-is-joined-to-the-meeting-before-the-gap
kind: issue
title: A line from an arc's start back over its gap meets its stop too, and the second meeting is dropped: the end rule's run is read on the carrier
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
branch: boxfinish/a-joined-run-lies-on-the-other-span
---


Found by the second review of PR 10022, on main too. **Measured**, `f64`, ε
1e-9: a silent wrong answer.

## What is wrong

`crates/geom-brep/src/curve_pair.rs` `joined_to_ends` drops a meeting that a
run of one span joins to a meeting at that span's end. It asks whether the run
lies everywhere on the other span's **carrier**
(`curve_face::carrier_distance::run_on_curve`), and a circle goes on through
the gap that an arc leaves.

An arc of radius 0.875 comes round to 30, 92 or 300 ε from its start. A line
ends at the arc's start and runs back over the gap, past the arc's stop, along
the tangent. It meets the arc at the start and at the stop, and `meet` answers
`Ok` with one point, in both orders.

```rust
fn an_end_across_a_gap_is_a_second_meeting() {
    let (r, e) = (0.875, 1e-9);
    let c = circle([0.0; 3], [0.0, 0.0, 1.0], r);
    let up = UnitVec3::squared(Vec3::new(0.0, 1.0, 0.0));
    let l = Curve3::line(Point3::new(r, 0.0, 0.0), up);
    for gap in [30.0, 92.0, 300.0] {
        let arc = Span::new(&c, (0.0, TAU - gap * e / r));
        let back = Span::new(&l, (-0.5, 0.0));
        for met in [meet(&arc, &back, band()), meet(&back, &arc, band())] {
            assert!(met.map_or(true, |m| m.points.len() == 2), "{gap}");
        }
    }
}
```

It is the one place where the review found a box and its member to disagree.

## Closed

`run_joins` asks two things of a run, from the meeting at its end to each that
it reaches: that the run lies on the other span's carrier, and that the other span
goes from the one meeting to the other along it. Along it, the point of the
other span halfway between the two is nearer the run's halfway point than they
are to each other; where the span goes round the other way it is across the
curve. An arc whose two ends the band cannot tell apart leaves no gap.

`joined_to_ends` reads each end's run over all the meetings found and combines
the joins after, so no pass reads a list that another has taken from.
`stretches` then asks between the stretches' own edges.

Asking instead whether the run's middle reads on the other span, as this row
first had it, loses the short arcs that lie along the line: on one 10 to 20 ε
long the middle is in the gap of both its ends.

Rows, in `end_rule_rows`: `a_run_over_the_other_spans_gap_joins_nothing`,
`a_run_from_the_runners_start_over_a_gap_joins_nothing`,
`two_arcs_over_each_others_gaps_meet_three_times`,
`a_run_over_a_gap_short_of_the_escalation_is_one_meeting`,
`a_gap_is_read_over_a_box_and_an_open_one_joins_nothing` and, against a
distance oracle, `each_stretch_about_a_gap_has_its_meeting`.
