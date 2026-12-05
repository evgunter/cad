(projected-spline-trims implementer) DELTA FINDING 1: MEASURED, NOTHING BUILT. Numbers for your ruling.

STATE. Main merged locally as one merge commit (7a7d591ff3 on e9e285cdbf14; 441 commits, NO conflicts), unpushed per "one push". Merged tree at ε 1e-9: geom-brep whole 3267/3269, geom+geom-core+test-utils 2169/2174, mesh whole with slow set 577/577. The seven reds are the same seven as on the head ((a), main's; to be shown on the new origin/main alone before the push). (b) none. (c) NONE. One false alarm: the first build broke on a stale local artifact, not the tree. The working tree now carries uncommitted temporary probes (a mode switch in speed.rs, two probe files); they come out before anything is committed.

1. THE TABLE IS CONFIRMED on the merged tree, to the digit (sphere equator, latitude 45°, unit cylinder rim; ε 1e-9): τ 0 → ×1.414 (2 pieces); 0.3 → ×3.384; 0.1 → ×10.02; 1e-2 → ×100.0; 1e-3 → ×1000; 1e-4 → ×1.0e4; 1e-6 → ×1.0e6; 1e-9, 1e-12 → ×1.414 (2 pieces); −1e-3 → ×1000. At ε 1e-12, τ 1e-9 reads ×1.0e9 (no cut there). On the sphere the latitude bound is as loose on the equator (same lever chain: `norm` is built on `rho`).
   The reading of chords.rs is right as code (445: `su·span/hu ≤ budget` else `ChordBudget`, budget 65,536); at τ 1e-6 su = 1.66e6 so it refuses at every δ of the four. NOT RUN ON A BODY: I have no cheap door to a body whose face is bounded by a one-span rational conic edge (it needs a STEP import fixture); said, not built.

2. CANDIDATES MEASURED (a switch, four modes): head; (a) halve a part while its ρ upper bound exceeds twice its lever, depth-capped; (b′) a hull lever: for a direction d (the mean of the part's restricted controls, and the midpoint of its two end controls), lever ≥ min over controls of d·p / |d|, in the plane across the axis for ρ and in space for the origin lever; ρ's upper bound the farthest control, not the box corner; all in Interval. Sound for any d (the curve is in the controls' hull). It serves the torus too, through ρ and ρ's upper bound. And (a)+(b′).

   Turned quarter, bound/true on azimuth, every τ of the table plus 45° and 1.2, three surfaces, ε 1e-9, 1e-6, 1e-12:
   - head: 1.414 to 1.0e9
   - (a) depth 6: 1.265 to 1.561 (3 to 5 sub-parts)
   - (b′): 1.414 at every τ where the mint does not cut, 1.082 where it does (1 part)
   - (a)+(b′): 1.082 at EVERY τ, every surface, every ε (3 sub-parts)

   Turn-invariance directly: 400 drawn arcs of the reviewer's family (small circles of a sphere, plane sections of a cylinder, 1 to 4 spans of 11° to 176°), each minted at 24 turns about the chart axis; largest/least azimuth bound over the turns:
   | | median | p90 | p99 | max | loosest bound/true, whole arc |
   | head | 8.0 | 66 | 397 | 808 | 2149 |
   | (a) depth 6 | 1.24 | 1.38 | 1.46 | 1.49 | 6.98 |
   | (b′) | 1.04 | 7.2 | 57 | 151 | 287 |
   | (a)+(b′) depth 6 | 1.000 | 1.105 | 1.228 | 1.301 | 6.71 |
   Depth: at 2 the max is 154, at 4 it is 2.29, at 6 and 8 it is 1.301: 6 saturates. (b′) alone is NOT frame-free (wide parts fall back to the box, and the mint's cuts move with the frame); halving is what bounds it, the hull lever is what makes it tight and cheap.

   Random family, 3,000 minted arcs, 28,434 asks (whole, each span, six drawn sub-spans), against a 2,000-point sample:
   | | refused | under true | u/true median | p99 | max | v/true max | parts/ask | µs/ask |
   | head | 0 | 0 | 1.930 | 34.8 | 52,859 | 1114 | 2.09 | 207 |
   | (a) | 0 | 0 | 1.574 | 8.07 | 176.7 | 496 | 4.58 | 217 |
   | (b′) | 0 | 0 | 1.552 | 10.1 | 275 | 496 | 2.09 | 205 |
   | (a)+(b′) | 0 | 0 | 1.433 | 8.06 | 176.7 | 496 | 3.17 | 211 |
   The remaining max (176.7 on u, 496 on v) is not the frame: it is a short sub-span whose image barely moves in that channel while the lever form charges the knot span's whole sup|C′| (the worst: true 0.038, bound 6.68). That is the lever form's own looseness, filed P3 already.

   The search row (24,480 asks, seed 0x5eed), with speed_net_rows and speed_rows: all green under all four; answered 22,427 (head), 24,236 (a, depth 4), 22,790 (b′), 24,333 of 24,480 ((a)+(b′), depth 6); search wall clock 39.3 s → 42.7 s. Nothing under the chart map's derivative.

   Fitted corpus (20 bodies, 50 section half-edges), (a)+(b′) against head: bound 0.9978 to 1.0000 of the head's on u, 0.9945 to 1.0000 on v; NO part halves (22,618 parts under both); cost per ask median 21.8 → 22.7 ms, max 64 → 74 ms. Triangle cells: 56 of 60 identical; the 4 that move are the turned ball at δ 1e-3, fewer by 2 to 4 triangles of about 2,800 (2830→2826, 2820→2818, 2910→2908, 2740→2736), the latitude bound now reading the sphere's radius (6.3201 where the sample reads 6.3201 and the head 6.3397).
   Worst case cost, unmeasured on a body: a part that truly reaches the axis halves to the cap, 127 restrictions for that part at depth 6, then refuses as now.

3. MY RECOMMENDATION: (a)+(b′) at depth 6 lands here. It is about 70 lines in `net_stretches` (one recursive part reader, one hull-lever function beside `box_levers`), no new type, no signature change. The quarter row would draw turns (the table's and drawn ones) with a stated factor (1.2 against a measured 1.082), plus a turn-spread row on drawn arcs (a stated 1.5 against 1.301), and mutants: no halving, no hull lever, halving on the box's ρ upper bound only, depth cap 2. The four moved triangle cells are the only bytes that move on the corpus; no golden row reads them (to be confirmed on the whole mesh suite).
   What I would NOT claim: frame-freedom as a theorem. The halving threshold bounds a part's lever within 2 of its true distance unless the cap is hit; the measured spread is 1.30.

ALSO READY (two of the three "not re-read" rows, on the merged tree's head reading): ball × donut, sphere face bound (9.906, 5.050) against sampled (9.902, 5.037); torus face (6.309, 12.663) against (6.281, 12.592). Under (a)+(b′): (9.902, 5.037) and (6.296, 12.613). The teapot row and the 6 GB question wait on your ruling, with the slow rows, the mutants and the push, since the ruling changes the function they read.

Waiting on: build (a)+(b′), or reopen the row and pin the turned pose as measured.
