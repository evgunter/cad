# The finished fit's figures, and the box check, for round 3

Taken by the orchestrator, 2026-12-24, release, `f64`, one thread, on a 4-core box. "Fit" is `sect/fitted-spans` at
`a3562ee921e` (quintic, spans placed by measured miss, one rule for loops, arcs and wall images; its suites are not yet
all run). "Main" is its merge base `cc0d757cf6c`. Instructions are callgrind's for the whole process. Seconds are two runs.

| union | main, 10⁹ (s) | fit, 10⁹ (s) | loops |
|---|---|---|---|
| ball, rod off its axis | 27.1 (2.0–2.3) | 3.5 (0.25–0.31) | 2 |
| ball, stub | 21.4 (1.8) | 5.1 (0.44–0.50) | 1 loop and more |
| two crossing cylinders, radii 0.5 and 0.3 | 36.8 (2.8–3.2) | 8.3 (0.57–0.71) | 2 |
| ball, torus | 33.7 (2.5–2.7) | 7.9 (0.63–0.64) | – |
| ball, rod near tangency | 29.3 (2.5) | 8.1 (0.68–0.70) | – |
| torus, block parallel to the axis (`Spiric`) | 0.76 (0.07) | 0.76 (0.07) | 4 |
| torus, block tilted by 1e-4 rad | 94.7 (7.6–8.0) | 14.8 (1.24–1.26) | 4 |
| torus, block tilted by 0.05 rad | 95.0 (7.2–7.7) | 15.0 (1.26–1.29) | 4 |
| ball, rod, at ε = 1e-11 | 80.8 (6.6–7.1) | 6.5 (0.57–0.64) | 2 |

The box check (`box-check-C.md`): at `Sym<Interval>` no curved pose, closed form or fitted, builds over a box wider than
ε in a radius today. The stops come before any section. A fitted section has no lane at that scalar at any width, a
`Spiric` and a circle have one, and build at a point and at 1e-10. Planar work builds to 1e-3.
