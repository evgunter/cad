# Round 26: every body with the clause and the possible span

**Superseded: run with a switch that named the edge past the joint. The notch refused for that reason. A new run is owed.**

One lane's run, assertions only, probe `oneround/corner-readings-probe-r24` @ `9ef854d0c7`; the last column is the landing.

| body | with both | landing |
|---|---|---|
| bar, `f64` and Interval, default and 1e-6 | pass | refuses |
| bar, 1e-12 and tighter | refuses, further on (turned or mirrored pose) | refuses |
| coaxial seam at Interval, on and off the grid, default and 1e-6 | pass | refuses |
| the same at 1e-12 and 2e-13 | red | refuses |
| coaxial seam at `f64`, four ε | pass | pass |
| vertex, default and 1e-6 | pass | pass |
| vertex, 1e-12 and tighter | refuses | refuses |
| **notched half donut at `f64`** | **refuses (new)** | passes |
| notched half donut at Interval | refuses (main's pin) | same |
| nodes; wedge, every pose and scale; cone top; cut rod; cone wedge; topo 702; three ball guards | pass | pass |

Mutant: the possible span widened to the whole cell turns nothing red. Not yet shown to fire.
