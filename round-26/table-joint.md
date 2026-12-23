# Round 26: every body with the clause and the edge named within the joint

One lane's run, assertions only, probe `oneround/corner-readings-probe-r24` @ `2d054a5c5e`. "Landing" is equality alone; "main" is what main's rows pin.

| body | candidate | landing | main |
|---|---|---|---|
| bar at `f64`, four ε | pass | refuses | builds |
| bar at Interval, default and 1e-6 | pass | refuses | builds |
| bar at Interval, 1e-12, as built | refuses | refuses | pins only the mirrored pose |
| coaxial seam at Interval, on and off the grid, default and 1e-6 | pass | refuses | builds |
| the same, 1e-12 | refuses, turned | refuses | pins that pose refusing |
| notched half donut at `f64`, default and 1e-6 | pass | pass | builds |
| notched half donut at Interval, default and 1e-6 | **pass** | refuses | pins it refusing |
| notched half donut, 1e-12 and tighter | refuses | refuses | pins it refusing |
| vertex, `f64` and Interval, default and 1e-6 | pass | pass | builds |
| vertex at Interval, 1e-12, as built | refuses | refuses | pins only the mirrored pose |
| **vertex at `f64`, 1e-12 and tighter, turned** | **refuses** | refuses | **builds** |
| wedge through the collar, five poses | pass | pass | refuses |
| cone top; nodes; cut rod; cone wedge; topo 702 | pass | pass | |

Guards: the three ball guards hold; the wedge goes red with far-end's "past" put back; the notch goes red where the edge is named past the joint. No row yet catches a false certificate from an edge named where it is not.
