---
id: two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots
kind: issue
title: Two meetings the ends find at one root are taken for both roots: a line through an arc's narrow gap crosses the arc again and the crossing goes unsaid
status: review
opened: 2026-12-23
priority: P0
cost: M
branch: boxfinish/a-found-meeting-accounts-for-one-root
pr: 10287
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

## Owed

Two found meetings leave nothing owed only where they are told apart *as
roots*, as `reflected` asks of one. Where the two lie at one root, the other
is still owed.

What the cure would take, read and not tried: `owed` offers the mirror of a
found root unless another found angle is nearer that mirror than the root. A
found end stands up to the zero off its root, which a shallow crossing makes
many `ε` along the conic, so the angles are compared with each other and not
with a ring. An offer that is a found meeting already is ringed or joined, so
one too many costs a reading. Both callers, `line_conic` and
`coplanar_circles`, go through `owed`.

**Closes when** the row above is in `found_meeting_rows.rs` and green, with
its circle pair and the line that starts inside the arc.

## What the cure found

**The two roots are told apart by the residual's crest**, one to each side of
it. On a side the residual is monotone, so its points within the zero are one
arc, and hold that side's root. So `unfound` (`pose.rs`) reads which side each
found meeting stands on. Both sides are both roots. One side leaves the other's
root owed, and it is solved for. The row's own rule (another found angle nearer
the mirror than the root) is the same test in the plane. What it would offer is
not: a mirror stands as far off the other root as the found end does off its
own, 11 to 20 ε at these gaps, and the arc's two ends would offer two of them in
one stretch, which refuses.

**Where an extreme of the residual is within the zero**, the two sides are one
stretch, and nothing is owed.

**What now refuses that used to answer.** On 27,000 random near-closed arcs at
`f64`, main left a crossing unsaid in 1,092, and the
cure in none. 357 of 11,112 draws that were right now refuse: in each the two
curves are nowhere more than about 12 ε apart between the roots. In 127 of them
both crossings are on the spans, and are one stretch with two meetings (C5). In
230 the owed root is off a span, and its stretch reaches back onto it, so there
main's answer was right and whole. At `Interval` and ε 1e-12 some shallow roots
refuse too
(`an-owed-roots-enclosure-is-as-wide-as-the-band-at-the-tightest-one`).
