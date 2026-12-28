---
id: a-conic-roots-bracket-end-reads-another-sign-over-a-box-than-at-a-member
kind: issue
title: A conic root's stored bracket reads its end's sign otherwise over a box than at any member, so a certified box parts from its witness
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [a-spline-crossings-stored-bracket-is-asked-its-sign-where-f64-has-only-rounding-left]
---


Found by the review of PR 11972 (`rec 1e-10 21`). Measured on main at 963c9442c06,
ε 1e-9.

A rod of radius 1 about `y`, from 1 to `3 + h`, its lower rim on a ball of radius √2
about the origin; `h` a parameter over ±1e-10, at `Sym<Interval>`. Of the five
operations run, the union with the ball first and the ball less the rod part from
their members, and the union with the rod first, the intersection and the rod less
the ball do not. In the two, all five members agree with each other and the box
builds the same body. The records are as long (2,721 and 2,421 verdicts) and part at
verdict 26: `StoredRootRead::ConicBracket` is `Positive` over the box and `Zero` at
each member, `h = 0` among them.

The row asks the residual's sign at the two ends of the bracket that the bisection
left (`changes_sign`, `Held::Bisected`, `crates/geom-brep/src/certify.rs`), and
takes a `Zero` end as closed. How near the root an end stands is the bisection's
stopping point, which is read at the scalar, so its sign is no fact of the bodies.
That is read in the code; why the box stops farther out was not traced.

**What to build.** The bracket's end is asked nothing that its search's stopping
point decides, or the box and its members hold one bracket.

**Done** when the records of the five operations are their members' over ±1e-10.
