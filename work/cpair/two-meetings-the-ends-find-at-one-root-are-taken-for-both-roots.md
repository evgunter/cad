---
id: two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots
kind: issue
title: Two meetings the ends find at one root are taken for both roots: a line through an arc's narrow gap crosses the arc again and the crossing goes unsaid
status: closed
opened: 2026-12-23
closed: 2026-12-23
branch: boxfinish/a-found-meeting-accounts-for-one-root
priority: P0
cost: M
---


Found by the first review of PR 10022, on main too. **Measured**, at `f64`: a
silent wrong answer.

## What is wrong

`crates/geom-brep/src/curve_pair/pose.rs` `owed` takes two found meetings
for a first harmonic's two roots and offers nothing more
(`_ => Harmonic::Cross(Vec::new())`), for a line and a conic in one plane and
for two circles in one plane. Two span ends can both meet the other span at
*one* root: an arc comes round to a narrow gap, and a line through the
gap's middle is within the zero of both ends. What bounds the gap is that:
gap × sin(turn) within about ε, `turn` the line's angle off the tangent. At
7e-4 rad a gap of 1,000 ε does it.

An arc of radius 0.5, and the line through the gap's middle turned in from the
tangent there by 0.01 to 0.05 rad: the line crosses the arc again 10 to 50 mm
away, and `meet` answers `Ok` with the arc's two ends. **So do two circles in
one plane**, one touching the other from outside or from inside: radius 0.375
against 1.5 and 0.5, turned by 7e-4 and 0.01 rad, at gaps of 25 to 1,000 ε
(the second review's `rw_two_ends_at_one_root_…`, `review/open-ring-2`).

```rust
fn two_ends_at_one_root_leave_the_other_crossing_owed() {
    let r = 0.5;
    let c = circle([0.0; 3], [0.0, 0.0, 1.0], r);
    for turn in [0.01_f64, 0.03, 0.05] {
        for gap in [22.0, 30.0, 40.0] {
            let half = 0.5 * gap * 1e-9 / r;
            let l = Curve3::line(
                Point3::new(r, 0.0, 0.0),
                UnitVec3::squared(Vec3::new(-turn.sin(), turn.cos(), 0.0)),
            );
            let again = l.eval(2.0 * r * turn.sin());
            let (a, b) = (Span::new(&c, (half, TAU - half)), Span::new(&l, (-0.2, 0.2)));
            for met in [meet(&a, &b, band()), meet(&b, &a, band())].into_iter().flatten() {
                assert!(met.points.iter().any(|m| (m.point - again).norm() < 1e-8));
            }
        }
    }
}
```

## Not only a narrow gap

The two ends at one root need not both be the arc's. An arc of radius 3.854
that comes round to 0.9 mm of its start, and a line in the plane, turned
7.1e-4 rad from the tangent, that starts 22.9 ε inside the arc and runs back
out through the arc's start: the line's end and the arc's start are both found
at that root, nothing more is owed, and the crossing 5.47 mm away, on the arc
past its gap, goes unsaid. `Ok` with one, in both orders. So at 12 and 200 ε;
at 1,300 it refuses, and where the line starts at the arc's own start both
meetings are read. **Measured.**

So it takes a span end some 10 to 1,000 ε from another's, and an arc that comes
round nearer its start than the line's chord is long. A sketch draws such a gap.
That is a live wrong answer of `meet`, and P0 for it, though no body has been
driven to it.

## What is not known

Whether a Boolean can leave such an arc. A sketch refuses it
(`NearFullArc`).

## Closed

`pose.rs` `owed`: a found meeting accounts for one root, the one on its side of
the residual's extremes, and a root is owed unless some meeting accounts for
it. A side that a box leaves open accounts for none, so its root is offered.

Two offers would refuse where the pair is decided, and are not made: at a touch,
where the distance at an extreme is within the zero and every found meeting is
on its one stretch; and a reflection in the zero and decided past a span's end,
which that end's own reading answers for.

Of the 17,000 draws of PR 10191's review, 78 answered in one order or both with
a crossing unsaid, all of this kind. None does now.

Of the 34,000 reads, 78 that answered now refuse. For 50 the curves between the
two crossings read in the band's gap, so one meeting or two is undecided: 44
have a bulge there by the turn drawn, and for the other 6 it was not worked out
why. For 28, a line leans out of the conic's plane and the near miss at the
reflection is left open. No body is known to reach either.

Rows, in `found_meeting_rows.rs`:
`two_ends_at_one_root_leave_the_other_crossing_owed`,
`a_line_from_inside_an_arcs_start_meets_it_again_past_its_gap`,
`two_circles_through_a_gap_leave_their_other_crossing_owed`,
`a_root_of_an_open_side_is_offered_over_a_box`,
`a_touch_beside_two_found_ends_leaves_nothing_owed`,
`a_reflection_past_a_lines_end_is_not_owed`,
`two_ends_at_two_roots_leave_none_owed` and
`two_roots_with_the_gap_between_them_refuse`.
