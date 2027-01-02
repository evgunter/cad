---
id: cut-in-refusals-no-probe-reaches
kind: issue
title: "Two of the cut-in's refusals have no probe: a pole inside the circle, and a circle across an earlier cut of its face"
status: open
opened: 2026-10-06
priority: P3
cost: M
---

Found by the dual review of PR 4044 (`analysis/reach-dual/4044-r1`,
NOTE 2).

## What

`boolean::ops`'s `apply_cut_ins` refuses typed in four places no row
or reviewer probe reached (r1 ran ~360 ops per ε, r2 342):

- **the section circle holds a pole** (ops.rs ~3731-3735, "the section
  circle holds a pole of the face's chart"). On a revolve-charted sphere
  a pole is a vertex with seams through it, so a circle wholly inside
  one face cannot hold one; a face whose chart has a pole inside it
  (a sphere minted another way, or a re-charted one) might. Unknown
  whether any constructor reaches it.
- **a hole inside the circle** (ops.rs ~3948-3952, "the sphere face's
  boundary meets the cut's meridian inside the section circle"): the
  certificate's R-loop places the circle inside the face, so a ring
  lying wholly inside the circle's disc on the sphere is the case.
- **ends on two loops** (ops.rs ~4019-4023, "the cut's meridian joins
  two loops of the sphere face"): the nearest hit below on a ring and
  the nearest above on the outer loop, or the reverse.
- **uncertified roots** (ops.rs ~3866-3872): a boundary arc tangent to
  the meridian plane, or lying in it, near the cut.

## Asked

For each, a probe that reaches it (and a row pinning the refusal or,
better, a build), or a statement of why it is unreachable that names
the constructor-level invariant. A refusal no input reaches is dead
code to delete; one that is reachable and refuses a buildable body is
a liveness gap.

## Evidence (2026-11-23, ORBIT `orbit/one-sphere-escape-cut`, PR 7602)

The cut-in's population has widened: closed balls now take it too, with every escape cut in and no re-chart. Whether any closed-ball pose reaches these four refusals is not measured. The "a re-charted one" case in the first bullet no longer exists.

## 2026-12-23: two are left

`boolean/ops.rs` now refuses in two of the four places: the section
circle that holds a pole, and the ends on two loops. No row pins either.

## 2026-12-26: the ends on two loops are reached

A ball with a slot above a flat and one below it reaches that refusal
(`work/borders/a-flat-between-two-slots-of-a-ball-refuses.md`, with its probe). The
section circle that holds a pole is left.

## Merged from a-sphere-cut-in-circle-across-a-cut-of-its-face-refuses-in-the-voice-of-a-kernel-bug

Carried from
`a-fate-cut-end-on-an-edge-of-its-faces-division-lies-in-no-piece`,
whose `## Owed` noted it and whose fix (branch
`cleave/fate-cut-end-on-a-division-edge`) does not reach it: a
different reading, of a sphere face's pieces against a section
circle's crossings. Unmeasured.

### What

`boolean::ops`'s sphere cut-in places the section circle in the piece
of a cut sphere face that holds both its crossings (`sphere_face_region`
read at each crossing). Where no piece holds both, and no piece reads
both on its boundary (the circle across an earlier cut's meridian), or
where one piece holds them while another reads them on its boundary, it
refuses `corrupt("cut-in: the section circle lies in no one piece of
its face")` (`ops.rs`, the cut-in's `holder` / `across_a_cut` match,
~7397): the voice of a kernel bug, for a placement the reading does not
part.

### Owed

Whether any input reaches it (a probe, as
`work/cleavetail/cut-in-refusals-no-probe-reaches.md` asks of its four
siblings). If one does, read the placement or refuse in a typed voice
that names it; if none can, say why and make it the invariant it
claims to be.

## 2026-12-28: a pose that reaches the hole inside the circle

The unit ball poled on `z`, less two balls of radius 0.2 about
`(−0.48, ±0.8, 0.36)`, then cut across `y` three times: the part above −0.5,
of that the part below 0.5, of that the part above −0.2. The last meet
refuses `FallbackExtentUnsupported`, "the sphere face's boundary meets the
cut's meridian inside the section", at ε 1e-6, 1e-9 and 1.37e-12. The rim at
−0.5 is the hole inside the circle: the two circles run about one axis, and
the meridian through the middle of the second crosses the first. The solid is
plain (a slice of the ball between two planes), so the refusal is a
buildable body's. Poled on `x` and on `y` it builds.
