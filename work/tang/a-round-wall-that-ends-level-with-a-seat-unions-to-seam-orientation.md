---
id: a-round-wall-that-ends-level-with-a-seat-unions-to-seam-orientation
kind: issue
title: A union with a tool whose round wall ends tangent to a seat between two parts refuses SeamOrientation, a kernel bug's message
status: open
opened: 2026-12-30
priority: P1
cost: M
---

Found by a review of PR 12236, which does not touch the operations: main at
`ee52aedee6c` and that branch give the same answer.

**The scene.** Three prisms, each from `z = 0` to `z = 1`, no part with an arc but
the tool. `A` is `(0, 0) (0, -2) (1, -2) (1, -1.25) (1.25, -1) (2, -1) (2, 0)`.
`B` is `(1.5, 0) (1.5, 2) (0.5, 2) (0.5, 1.25) (0.25, 1) (-0.5, 1) (-0.5, 0)`, so
the two rest on each other on `y = 0`, over `x` from 0 to 1.5, with that seat on
record. The tool is `(1.5, 1) (0.5, 1) (0.5, 0.5) (1, 0) (1.5, 0)`, with a quarter
circle of radius 0.5 about `(1, 0.5)` from `(0.5, 0.5)` to `(1, 0)`. It lies in
`B`, its flat side on the seat's plane, and its round wall comes to that plane
tangent, at `x = 1`.

**What comes back.** The union of the two parts, as one body, with the tool:

> SeamOrientation: seam cycles of faces … are not antiparallel (orientation chain
> broke — kernel bug)

It is the same with the two sloped corners of `A` and `B` rounded. The
intersection builds, at the right volume. The cut is refused by its result gate,
which is another row,
`a-cut-that-leaves-a-round-wall-tangent-to-a-seat-is-refused-by-its-own-gate`.

**Why P1.** A boolean that says "kernel bug" on a legal input (`work/README.md`,
Priority). The answer wanted is `A ∪ B`, since the tool lies inside `B`.

**Where.** Not traced. The kind is raised in
`crates/topo/src/boolean/zip.rs:1068`, `:1172` and `:1181`.
`a-flat-and-a-slanted-rim-on-tangent-walls-escalate-tier-3-prime-or-refuse-seam-orientation`
(closed) had the same refusal from a germ measured against a chord where a
tangent was meant; whether this is that again at another reader is the first
thing to ask.
