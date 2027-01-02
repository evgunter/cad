---
id: a-solid-along-a-line-that-a-face-holds-refuses-at-most-poses
kind: issue
title: A solid along a line that the other's face holds refuses at most drawn poses
status: open
opened: 2027-01-02
priority: P2
cost: H
refs: [a-corner-is-divided-by-a-direction-that-the-kernel-draws, a-pair-reads-a-solid-by-one-of-its-vertices-at-a-point]
---

An edge of `a` lies inside one of `a`'s own faces, and `b` has an edge on the
same line. `Pose` in
`crates/sweep/tests/a_boolean_where_a_face_touches_itself.rs` draws it: the
slope of the line, how far `a`'s edge runs, which of its two ends a wall of `a`
parts, and `b`'s two sides there. Of 7,200 operations drawn
(`a_solid_drawn_along_a_line_that_a_face_holds_builds_right_or_refuses`), 2,413
build and are right, none builds wrongly, and the others refuse:

| Count | Refusal | Where it comes |
|---|---|---|
| 2,378 | `VertexReadTwice` | never with both of `b`'s sides on one side of the face |
| 1,702 | `PartnerAlongFace` | never with `b`'s sides on both sides of the face |
| 408 | `ClassificationInvariant`, "odd number of surviving crossing records at a vertex pair" | only with the line off the way that the kernel divides the face's half-turn, `b`'s sides on both sides of the face, and a wall at an end. [The P0's](a-corner-is-divided-by-a-direction-that-the-kernel-draws.md), by reading: the face is read about the line only where the divider lies on it |
| 81 | `CoincidentWedges` | 78 of them `b − a` |
| 81 | `SharedVertexCrossings` | never with a wall at both ends |
| 67 | `CarryRefused` | only with a wall at both ends |
| 31 | `CrossingsAlongAContactLine` | only with the line on the divider |
| 19 | `JoinDesync` | only `b − a`, with one side of `b` flush under the box |
| 13 | `EdgeInFace`, `Unplaced` | only `a − b`. 6 of them from a touch that one end of the line reads wrongly (`a-pair-reads-a-solid-by-one-of-its-vertices-at-a-point`) |
| 5 | `PairingMismatch` | unions, with one side of `b` flush under the box |
| 2 | `ClassificationInvariant`, "germ record without a clean In/Out transition after rewrite" | a wall at both ends, the line off the divider |

None is traced. The invariants, `JoinDesync` and `PairingMismatch` read to a user
as the kernel's fault.

**To take the counts again**: print each outcome in that test, and run it with
`CAD_FUZZ_SEED=0x21 CAD_FUZZ_EFFORT=150`.
