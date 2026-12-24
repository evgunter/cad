---
id: a-leaning-prism-tens-of-metres-out-does-not-re-import-at-a-fine-tolerance
kind: issue
title: A leaning prism with coordinates of tens of metres, finished and exported at ε = 1e-12, refuses on re-import: a miss in band of 1.1e-12 to 2.5e-12
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the review of PR 10404 (2026-12-24). Against DESIGN
`[tolerance.boundary]`: "a file the kernel exports from a finished body
imports, at the tolerance the body was built at".

`extrude` takes a profile of lines along any vector out of its sketch plane.
Of 393 random leaning prisms built at ε = 1e-12 (concave outlines, up to two
holes, planes turned about three axes), 8 finish, pass tiers 2, 3 and 3′,
export, and then refuse on import: `MissInBand`
(`crates/step-import/src/interpret.rs`), the misses 1.1e-12 to 2.5e-12. All 8
lean at least 11 times their height and have coordinates of tens of metres or
more. None of 2 788 did it at 1e-9, nor of 393 at 1e-6.

The review records no single prism's vector and profile, and not which
reading missed.

## What to find out

No cause is established. A guess: an `f64` at tens of metres is placed to
about 4e-15 m, and a crossing read off two planes that meet at a shallow
angle divides that rounding by the angle's sine, so the rebuilt vertex or
edge stands a few ε off the printed one. Whether a straight prism of the same
size does it was not run, and would tell the size from the lean.

The neighbouring row
`an-extruded-prism-folded-just-past-the-band-does-not-re-import` is another
pose: two planes a few ε apart, at 1 m and ε = 1e-9.
