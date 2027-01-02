---
id: a-ridge-filleted-on-a-nearly-flat-roof-and-cut-nearly-along-itself-does-not-re-import
kind: issue
title: a ridge filleted on a nearly flat roof and ended by a plane nearly along it does not re-import
status: open
opened: 2027-01-02
priority: P3
cost: M
---


A roof's ridge, both faces falling away at slope 0.005, 300 m each way,
is filleted at `r` and ended by a plane that leans `c` from the ridge. The
fillet's end arc is then a piece of an ellipse with a major semi-axis of
`r/c`. At ε 1e-9 each body below builds, passes its checks and exports
(`step_export::step_string`), and `import_step` refuses some:

| `r`, m | `c` | semi-axis, m | `import_step` |
|---|---|---|---|
| 2 | 2e-4 | 1e4 | imports |
| 2 | 1e-4 | 2e4 | refuses (A) |
| 20 | 1e-3 | 2e4 | imports |
| 20 | 3e-4 | 6.7e4 | refuses (A) |
| 20 | 1e-4 to 7e-6 | 2e5 to 2.9e6 | refuses (A) |
| 20 | 6e-6, 5e-6 | 3.3e6, 4e6 | refuses (B) |
| 20 | 2.9e-6 | 6.9e6 | refuses (C) |

- **(A)** four verdicts of the at-rest gate: "an edge could not be checked
  against an edge: the meeting reading of two edges did not settle: a
  residual the band cannot meter".
- **(B)** "edge 21v1's description does not certify: the start-endpoint
  residual at sample 0 escalated: margin 1.0714700238705236e-9 lies inside
  the ambiguity band (1e-9, 1e-8)".
- **(C)** "the distance of the printed curve from the curve built for it,
  certified within 3.725290298468692e-9 m and proved at least 0e0 m".

Size is not what decides (A): at slope 0.01 semi-axes of 2e5 and 2e6 m
import. (A) is the same on the main before PR 11604. The bodies of (B) and
(C) did not build there; that PR stores the end ellipse by a point of its
arc, and so they now do.

Not traced. The gate passes the body that is exported and refuses the one
that is read back, so the two differ by more than that reading allows.

## Done when

Each body above imports at the tolerance it was built at, or the fillet
refuses it. `import_step`'s doc (`crates/step-import/src/lib.rs`) lists it
among the shapes known to refuse; that goes too.
