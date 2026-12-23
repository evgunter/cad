---
id: two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots
kind: issue
title: Two meetings the ends find at one root are taken for both roots: a line through an arc's narrow gap crosses the arc again and the crossing goes unsaid
status: open
opened: 2026-12-23
priority: P1
cost: E
---


Found by the first review of PR 10022, on main too. **Measured**, at `f64`: a
silent wrong answer.

## What is wrong

`crates/geom-brep/src/curve_pair/pose.rs:2929` `owed` takes two found meetings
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

## What is not known

Whether a Boolean can leave such an arc. A sketch refuses it
(`NearFullArc`).

## Owed

Two found meetings leave nothing owed only where they are told apart *as
roots*, as `reflected` asks of one. Where the two lie at one root, the other
is still owed.

**Closes when** the row above is in `found_meeting_rows.rs` and green, with
its circle pair.
