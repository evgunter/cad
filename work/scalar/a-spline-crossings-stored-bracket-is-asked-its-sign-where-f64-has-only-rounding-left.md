---
id: a-spline-crossings-stored-bracket-is-asked-its-sign-where-f64-has-only-rounding-left
kind: issue
title: A spline crossing's stored bracket is asked its sign again where f64 has only rounding left, so the lanes log it differently and a leaf at its own witness cannot certify
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found by a sweep in PR 10148 (2026-12-23), and not caused by it.

`NurbsLane::admit_stored` (`crates/geom-brep/src/certify.rs`, `changes_sign`)
reads the residual's sign again at the two ends of the bracket that a spline
crossing's search closed on, under `spline_composite_stored_root_bracket`. The
question is the body's: the door stores the root on it. What differs between
the lanes is its sign.

**One pose.** A clamped cubic of one span with control points at `x` -1, -1/3,
1/3 and 1, and `y` -0.2, `b`, `b`, -0.2, where `b` is set so that it crosses
`y = 0` at `x = ±0.02`. Its first crossing with that plane:

| | bracket's ends | residual at the first | residual at the second | logged |
|---|---|---|---|---|
| `f64` | 0.4900000000000001, 0.49000000000000016 | 3.5e-18 | 0 | `Positive`, `Zero` |
| `Interval`, a point | 7.3e-14 apart | [3.5e-18, 1.1e-15] | [-1.1e-15, -4.2e-17] | `Positive`, `Negative` |

**The margin against its band.** There is no band here to be near: the
bracket was closed on proved signs, so its ends are asked by `prove`, whose
only threshold is zero. The bracket at `f64` has closed to adjacent
parameters, so the residual at its ends is what rounding leaves: nine orders
under the run's 1e-9. **The signs at `f64` are rounding.** The enclosure's
bracket is wider, stops where both signs are still proved, and always logs
the change.

**How often.** 2 of the 8 cubics that the sweep read at both scalars: the
curve above, straight and slid along `z`. The sweep asked each at 12 places
of a trim edge, all alike, since the question is asked before the trim is
read. The other three spacings of the crossings logged the same at both.

**What it costs.** No answer moves: `changes_sign` admits a proved `Zero`. A
driver compares the two records exactly, though, so a leaf at its own witness
could not certify a body that stores such a root. That is read off the
driver's rule, and no document was driven to it.

**A repair to weigh.** The door asks whether the bracket still brackets, which
is one question. Logging that one answer, and not each end's sign, would say
the same at both scalars. It moves what is logged for every stored spline root
(and `conic_stored_root_bracket` goes through the same code), so it owes its
own argument.
