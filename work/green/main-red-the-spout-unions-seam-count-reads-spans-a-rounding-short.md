---
id: main-red-the-spout-unions-seam-count-reads-spans-a-rounding-short
kind: issue
title: main-red: the spout union's seam row counts ten section curves that end a rounding short of their domain
status: closed
opened: 2026-12-25
closed: 2026-12-26
pr: 11611
priority: P2
cost: E
---


`demo-tour`'s `teapot::spout_union_runs::the_spout_unions_seams_run_from_their_whole_carriers`
(`demos/tour/tests/teapot.rs`) fails on main at `9553aac6b` and at
`33f0eec76`, at ε 1e-9:

```
assertion `left == right` failed: seams short of their domain, and over-read by the arc
  left: (52, 8)
 right: (32, 8)
```

**Nothing is wrong with the body.** The row counts, twice each (once a face),
the seams whose span is not exactly their curve's domain. Printed one by one on
`9553aac6b`:

| Edges | Between | Span against domain |
|---|---|---|
| 16 | two of the spout's walls | an arc, a quarter to two thirds of the curve |
| 10 | the belly's sphere and a wall | the whole curve, one end or both 2e-32 to 4e-16 short |

The 16 are the seams that the row is about, and are the 32 it pins. The 10 are
section curves of the join. None is a cut at a change of the crease, and no
wall is split. Each of the 52 passes the row's own check of its run, and the
count of 8 over-read by the arc stands.

So what moved is the last digit of where a section curve's edge ends. Which
change moved it was not looked for.

**Cure**: count a seam where its span is short of the domain by a length, and
not by any difference. The row's doc says that a span one ulp short turns it
red on purpose; that part is what no longer holds.

Reproduce, 12 minutes:
`cd demos/tour && cargo nextest run -E 'test(the_spout_unions_seams_run)'`.

**Closed 2026-12-26.** The row counts a seam where an end of its span is a
length short of its domain's, and pins (32, 8). It is
`teapot::the_spouts_seams_run_from_their_whole_curves`.
