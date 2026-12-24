---
id: a-straight-edges-height-over-a-plane-and-its-end-are-read-at-a-point
kind: issue
title: A straight edge's height over a plane, and its end, are read at a point, and 14 draws in 1,455 stay undecided over a box that its start and rise would decide
status: open
opened: 2026-12-24
priority: P2
cost: M
---

The certificate reads a straight edge against a plane at a point of it,
`(o + d·t − p)·n`, and an end by its distance from the vertex. Over a box both
show their zero only where the box is narrow. PR 10113 read them by parts, and
is closed: it was written for a line that edges no longer keep, and the deletion
of the box-scalar leaf switch needs none of it.

- **The height over a plane** is the height that the line starts at and its
  rise, `(o − p)·n + (n·d)·t`, met with the point's own.
- **The witness, a line's incidence with its chart and its two ends** are read
  the same way, the incidence where the line stands as well as in its own frame.
- **An end** is read across the line and along it, `|(w × d) + d·(t − w·d)|`.

**What they are worth**, over `Sym<Interval>` on 1,455 random splits and
booleans of a box-like block, each over a box on one of its dimensions, with
every edge the chord between its vertices:

| read by parts | certify | against main |
|---|---|---|
| nothing (main) | 1,168 | |
| all of them | 1,182 | none lost, 14 gained |
| all but the height at the certificate's samples | 1,170 | none lost, 2 gained |
| all but the witness, the incidence and the plane ends | 1,175 | none lost, 7 gained |
| all but the end | 1,180 | none lost, 12 gained |

**Start from what PR 10346 leaves.** It asks whether a line lies on a plane at
its two ends, and by itself certifies 4 of 11 draws that these gained on another
family of 1,289. A follow-up of it asks a line and a plane at the line's two
ends and nowhere else, which is this row's height over a plane: take that up
there, so that it is not built twice.

**Where the code is**: `boxfinish/an-edge-keeps-its-line`, at `01754d724d`. Each
reading can be switched off on `boxfinish/probe-held-line-readings` at
`e8edcba51b` (a probe, never to merge), which has the draws too.

**Done** when a draw that they gain is a row and the reading that gains it is
in, or when nothing is left to gain after PR 10346.
