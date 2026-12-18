---
id: a-whole-rim-reads-its-chord-a-turn-on-in-every-loop-vector-area
kind: issue
title: A whole rim's chord, read from its end a turn on, leaves eps R times the lever in every loop_vector_area reader but the cylinder's
status: open
opened: 2026-12-18
priority: P3
cost: E
---


Filed by the cylinder-shape lane (PR 9570) on review.

## What

`loop_vector_area`'s arc term (`arc_vector_area`,
`crates/geom-brep/src/props/loop_area.rs:107`) is
`(p0 − ref)×(p1 − p0) + arc_segment_term`, `p1` the carrier's point at
`t1`. A whole rim's `p1` is evaluated a turn on and rounds about
`ε·R` off `p0`, so the chord term leaves `ε·R·|p0 − ref|` in the
vector area where a closed rim's chord is zero. PR 9570 reads the
cylinder's rims from their end a turn back (`rim_end`, bit-equal to the
start where the span is `τ`), which took the needle drum's wall
(`r = 10.5e-12`) from `2.2e-8` of its flux to its last bit. The other
readers keep the residue: the cone (`curved.rs:2868`, about its apex),
the sphere (line 4774, about its centre) and the torus (line 6830,
about its centre). There the lever is the datum's distance from the
rim, so the residue is `ε·R·d`; it matters where it is not swamped by
the rim's own rounding, records near the origin with small radii, as
the needle was.

## Cure

The closed-loops lane (PR 9529) joins each carrier end to its
vertex's stored point by a closing segment, which closes a whole rim
through its vertex for every reader at once: the residue becomes the
triangle `p0, p1, v`, of order `(ε·R)²`. The cylinder's `rim_end`
then reads an end the closing segments would already have closed, and
should give way to them. So this row closes with PR 9529, once a
needle cone (apex at the origin, radius `10.5e-12` at its base) and a
needle torus reading their mpmath references to the bit show it.
