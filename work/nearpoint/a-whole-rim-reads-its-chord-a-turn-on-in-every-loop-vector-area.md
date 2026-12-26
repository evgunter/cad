---
id: a-whole-rim-reads-its-chord-a-turn-on-in-every-loop-vector-area
kind: issue
title: A whole rim in a loop stated without vertex points reads its chord from its end a turn on, leaving eps R times the lever in loop_vector_area
status: open
opened: 2026-12-18
priority: P3
cost: E
---


Filed by the cylinder-shape lane (PR 9570) on review.

## What

Since PR 9529 this holds only for loops stated without vertex points (hand-built loops; every loop topo hands the closed forms states them, see Cure). Before it, it held for every loop.


`loop_vector_area`'s arc term (`arc_vector_area`,
`crates/geom-brep/src/props/loop_area.rs:144`) is
`(p0 − ref)×(p1 − p0) + arc_segment_term`, `p1` the carrier's point at
`t1`. A whole rim's `p1` is evaluated a turn on and rounds about
`ε·R` off `p0`, so the chord term leaves `ε·R·|p0 − ref|` in the
vector area where a closed rim's chord is zero. PR 9570 reads the
cylinder's rims from their end a turn back (`rim_end`, bit-equal to the
start where the span is `τ`), which took the needle drum's wall
(`r = 10.5e-12`) from `2.2e-8` of its flux to its last bit. The other
readers keep the residue: the cone (`curved.rs:2891`, about its apex),
the sphere (line 4825, about its centre) and the torus (line 6938,
about its centre). There the lever is the datum's distance from the
rim, so the residue is `ε·R·d`; it matters where it is not swamped by
the rim's own rounding, records near the origin with small radii, as
the needle was.

## Cure

PR 9529 (closed loops, merged at `361a528204`) joins each carrier end
to its vertex's stored point by a closing segment, which closes a whole
rim through its vertex for every reader at once: the residue becomes
`(p0 − v)×(p1 − v)`, of order `(ε·R)²`. Every loop topo hands the
closed forms states its vertex points (`topo::props`' loop flattening),
so for a body's faces this is cured. Since its merge into PR 9570 the
cylinder reads its rims through `loop_vector_area` wherever the loop
states vertex points, and the needle wall's row reads the same loops
closed through their vertices to the same last bits as through
`rim_end`.

What is left is a loop stated without vertex points (a hand-built
loop), which has no closing segments: there the cylinder keeps
`rim_end`, and so does the cone, which now sums its vector area as the
cylinder does (`curved.rs`, `loops_vector_area`, about its anchor's
lever); the sphere and torus keep the residue. So this row
closes once that case is judged worth curing or not; a needle torus
read hand-built against its mpmath reference would show its size.
