---
id: a-cut-that-ends-on-the-line-where-two-of-its-tools-parts-touch-is-not-finished
kind: issue
title: A cut whose block starts on the line where two of its tool's three parts touch refuses: the result records a vertex-on-edge contact that the geometry does not have
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## What a user meets

Three blocks put together as an `Assemble`, two of them standing on the third
and touching each other along one upright line, cut from a block whose two
walls start at that line:

| | x | y | z |
|---|---|---|---|
| base | -0.2..1 | -0.3..1 | 0..0.2 |
| first | -0.3..-0.2 | -0.3..-0.2 | 0.2..0.7 |
| second | -0.2..0.1 | -0.2..0.1 | 0.2..0.5 |
| cut from | -0.2..0.3 | -0.2..0.3 | 0.1..0.4 |

"The Boolean's result is not a finished body ...: a contact disagrees with
its records (2): a recorded vertex-on-edge contact names a contact the
geometry does not have ... where an operation recorded it, this is a kernel
defect". All six member orders refuse. Uniting the three first builds.
Measured at `f64`, on main and on the fix of
`a-block-cut-by-a-bolt-assembled-on-its-plate-panics-or-refuses-its-names`.

P2: the pose is a corner on a corner, it refuses typed, and the way round
builds. The words send its author to report a defect.

## Not known

Whether the record is the tool's own (the first and the second block meet the
base's corner and each other there), carried on to a cell that the cut did
not keep, or one that the cut minted.
