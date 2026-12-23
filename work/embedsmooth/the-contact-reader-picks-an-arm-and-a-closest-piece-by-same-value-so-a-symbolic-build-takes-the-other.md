---
id: the-contact-reader-picks-an-arm-and-a-closest-piece-by-same-value-so-a-symbolic-build-takes-the-other
kind: issue
title: The contact reader picks a ruling's arm and a verdict's closest piece by Real::same_value, so a symbolic build takes the other one
status: closed
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-23
pr: 10178
branch: embedsmooth/contact-asks-the-tier-once
---


Found by the review of PR 9898, which swept `Real::same_value`'s callers.
`same_value` answers `false` at `Sym` and at the recording scalar for any
two values, one and itself included. Two sites in
`crates/geom-brep/src/contact.rs` take the greater or lesser of two values
and then ask `same_value` which of the two it was, so at `Sym` both take
the second whatever the values are.

**A ruling's arm** (`ruling`, contact.rs:1565). It takes
`far = ra.max(rb)` over the radii at a cone ruling's two ends, and reads
the lever arm at `if far.same_value(ra) { a } else { b }`. Measured by the
row below on a ruling of a 45° cone:

| the ruling's radii | arm at `f64` | arm at `Sym<Interval>` |
|---|---|---|
| 1/2 to 1 | 1 | 1 |
| 1 to 1/2 | 1 | 1/2 |

By the same reading, a ruling that ends at the apex takes the arm 0 there
(read, not run).

**The closest piece** (`closest`, contact.rs:1221). The verdict's least
crossing or greatest touch is folded over the pieces with
`if kept.same_value(a.2) { a } else { b }`, so at `Sym` the piece kept is
the last one, not the closest (read, not run). It chooses the margin the
verdict records.

**What is wrong.** The two lanes read different numbers, and a touch read
at too short an arm could pass where the true arm would refuse. No body is
known that does.

**What would close it.** Pick by the comparison itself, not by asking which
operand the maximum equals: over a box neither radius need be the greater,
so either the arm is a reading that holds for both ends (an upper bound of
the two arms), or the pick is a decision that escalates where it is not
decided. The same choice serves `closest`.

The row that measured the table, for `contact.rs`'s own `tests` module, red
on main:

```rust
/// A ruling's arm is its greater end's at every scalar.
#[test]
fn a_rulings_arm_is_its_greater_ends_at_every_scalar() {
    fn arm<T: Decide>(flip: bool) -> T {
        let cone = Surface::Cone {
            frame: geom::Frame::new(
                Point3::new(c(0.0), c(0.0), c(0.0)),
                Vec3::new(c(0.0), c(0.0), c(1.0)),
                Vec3::new(c(1.0), c(0.0), c(0.0)),
            ),
            half_angle: geom::HalfAngle::fixture(T::pi() / c(4.0)),
        };
        let (from, to) = (
            Point3::new(c(1.0), c(0.0), c(1.0)),
            Point3::new(c(0.5), c(0.0), c(0.5)),
        );
        let line = Curve3::line(from, geom_core::UnitVec3::squared(to - from));
        let whole = (T::zero(), (to - from).norm());
        let h = line_piece(&line, if flip { (whole.1, whole.0) } else { whole });
        ruling(&cone, &h, None).arm.length()
    }
    for flip in [false, true] {
        assert!((arm::<f64>(flip) - 1.0).abs() < 1e-12);
        let over = arm::<geom_core::Sym<Interval>>(flip);
        assert!(geom_core::Bounds::hi(over) > 0.99, "{over:?}");
    }
}
```

## Closed

The ruling's arm was closed by PR 9707, and the closest piece by PR 10178. `closest` compares each margin's end nearest the band on the value channel and keeps the earlier of two that tie, so a dual and a symbolic build record the piece their base does. It picks among decisions already taken and decides nothing. `the_closest_piece_is_the_closest_at_every_scalar` holds it at `f64`, `Interval`, `Dual64`, `Sym<f64>` and `Sym<Interval>`.
