Three results: the two-ends cell's remaining states, the 100 controls under State 3, and (c). Measured unless marked.

TWO-ENDS CELL, all states (tube 0.1, g 1e-16 to 1e-11 m; tubes 0.005 and 0.001 at 0.99 and 1.01 × 2^-20 of the step; δ 1e9 and 1):
- main, State 3 K 16, State 3 K 1024, State 2 (1/16, K 1024) and today's arm (K 1): every built cell meshes with no round.
- Today's arm keeps the two ends as two lines from 1.5 A up. The rim piece is 3.39e-15 steps and its least dot is 1.223 at 1.5 A; 1.604 at 2 A; 1.984 at 2.5 A; 4.43 at 1e-14; 45.0 at 1e-13; 452 at 1e-12 m.
- So on this body two ends at 1.5 A do NOT refuse, unlike the division-point regression (0.948). Inferred: the third corner here is the section chord point well off the rim. The designer's prediction (K 1 alone refuses just above the allowance) holds on the far rim but not on this cell.
- State 3 (both K): one line from 1e-15 up to 0.99 frac, two lines at 1.01 frac (piece 9.6e-7 steps, nothing under 1e3).
- State 2 (K 1024): one line up to 1e-12 m; two lines at 1e-11 m (piece 1.27e-11 steps, nothing under 1e3); 0.99 frac gives two lines (9.4e-7 steps).
- g 1e-10 m: the boolean refuses the turned brick in every state, main included.

THE 100 CONTROLS UNDER STATE 3 (one-rim 50, two-rim 20, cell A 30; δ 1e9, 1, 0.3, 0.2, 0.1; removal off):
- K 1024 and K 16: all 100 mesh, with no fold or correction round. K 16 and K 1024 give identical bytes on all 100.
- Triangles, on the 28 runs where main meshes:
  - one-rim: main 2452, run-wide 2880, State 3 2808;
  - two-rim: main 1284, run-wide 1872, State 3 1816;
  - cell A: main 590, run-wide 862, State 3 842.
- Division points dropped inside a rim span: 0 on all 100. Pairs of ends merged: those one ulp apart (for example 9.764105267938343e-1 against …348e-1 on 8v1); the line is this face's own end.
- Shortest rim piece: 5.32e-3 steps. Widest rim piece: 1.000 step. Widest lattice gap: 1.000 step. So no 17/16 appears on the controls: nothing was dropped there.
- Unchecked: where State 3's 2808 differs from run-wide's 2880. Inferred, not traced: lattice lines outside the rim spans being dropped. The drop count only counts in-span points.

(c) The seven α = 1e-4 tangent cells: the boolean refuses them. `topo::boolean::subtract` returns Err(Escalated { decision: Coincidence(EdgeOnPlane, Moot), diag: Indeterminate { margin 4.9999999e-9, band zero 1e-9 / escalate 1e-8, predicate "curve_face_pose_belly_graze" } }), which my scratch unwraps. At α = 1e-4 the rim circle's sag across the box face (≈ α²/2 = 5e-9 m) falls inside the escalation band.
- α = 1e-2, 1e-6 and 1e-7 build. At α = 1e-6, face 3v1 has the rim end B2 at u 45.0001° on 5v3, with the section edge 9v1 rising from it (B22 at 49.72°, v 88.05°, …). So the kernel builds the edge and the rim's end as distinct things there.
- Inferred: graze sags in (1e-9, 1e-8] m, about α 4.5e-5 to 1.4e-4 at ring radius 1, refuse. Below that the sag is under the zero band and the kernel builds. I have not checked whether that sub-band topology is the true one.

The tangent cell under State 2 / State 3 / today is still running (about half done). Then (a), the run with a face that owns neither end; then (b), the far rim at δ 1 and 0.1 with bytes at three ε.
