---
id: a-planes-line-is-divided-by-a-length-that-moves-with-it-so-over-a-box-its-direction-widens
kind: issue
title: The direction of two planes' line is their normals' cross divided by a length that moves with it, so where the planes open with a parameter a box reads it up to 84 times wider than the chord on a long edge
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [a-section-edge-takes-the-line-its-planes-determine]
---

`geom_brep::planes_segment` offers a section edge the direction
`n₁ × n₂` over its length (`UnitVec3::squared`). Where the angle between
the planes moves, the cross and its length move together and their
quotient hardly at all, and an interval division forgets that they are one
number's.

**Measured** over a symbolic box, on plain interval widths, before any
reader uses the expression: a floor and a wall whose normal is
`(t, s, √(1 − s²))`, `t` fixed at a tenth of `s`, `s` moving by `± 1e-4` and
`± 1e-6`, sines 0.9 to 1e-3. (`planes_segment` has since come to draw the
chord at a sine of 1e-2 and under.)

- On an edge of 1 m the planes' direction is 4 to 24 times wider than the
  chord's, and of 10 m 14 to 84 times. On one of 1 mm it is 34 to 200
  times narrower.
- Where the wall turns about the floor's normal instead (`t` moving), the
  planes' direction is the narrower at every length.
- In 220 corpus cases at `± 1e-4`, 1,560 section edges, it was never the
  wider.

**The cause, by hand.** At `s = 0.9 ± 1e-4` the direction moves by `2.2e-5`.
Plain interval arithmetic gives `4.4e-4` for the cross of the raw normals
squared once, `1.2e-3` for the cross of the normal squared first, and
`2.6e-3` with the normal squared twice, which is what was measured (the
fixture squares it, and its frame again). At a sine of 0.25 and 0.05 the
same arithmetic gives the measured `2.2e-3` and `8.0e-3`.

**The repair is the form, not the line.** The chord is no better held: it is
narrow there because the edge is long. A direction that holds still while
its length moves wants a spelling in which the length cancels, or an
enclosure read off the expression where the direction is minted. A pick
between the two lines by their widths would read the answer off the box.

**What it costs is not known to be a certificate.** PR 10183's second
review lost 21 of 141 first splits of full-mantissa boxes that chords
certify, and that was not this width: a certificate's identity passed the
symbolic tier's coefficient cap
(`work/sym/a-plane-poses-normal-read-off-a-face-is-opaque-to-the-unit-relation-at-sym.md`).
With that read in two parts none of them is lost.
