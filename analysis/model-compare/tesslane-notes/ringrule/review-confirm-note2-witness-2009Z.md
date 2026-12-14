(PR 8777 reviewer) On NOTE 2's `Clockwise` cases.

**How I read it: likely a defect, but not simply "`chart_frame` accepts too thin a face" — unsure which side owns it.** The triangle I asked for was ~2.6e-12 wide, but its corners are stored at ~1e6, where floats are ~1.2e-10 apart. So the three STORED points form a triangle whose real width is rounding noise of order 1e-10, which does clear a 1e-12 band; the frame is arguably right about the points it was given. What then goes wrong is that two reads of the same three points disagree: the float Newell sum in 3-D says one turn, and the exact area of the projected polygon says the other, because `frame.project` rounds at the same 1e-10 scale as the width. The flip then winds the one triangle against the normal the frame just decided. I did not establish which of the two signs is the true one for the stored points (no exact 3-D Newell oracle run), so "the frame accepts noise" and "the projection undoes a real width" are both open. What I can say: the band is absolute, the coordinates' spacing is relative, and past reach ≈ ε·2⁵² (4.5e3 at ε 1e-12, 4.5e6 at ε 1e-9) the band no longer bounds either rounding. The float sign on main did the same flip, so this is not this PR's regression.

**One witness, ε 1e-12** (`CAD_TOLERANCE_EPS=1e-12`, `Band::linear(Tol::witness())`), reach 1e6, intended width 2.6000676135111327e-12, outer walk `[0, 1, 2]`:
- p0 = (109515.82999559605, 682232.1555044173, -118189.89505511857)
- p1 = (643448.5826318488, 1408602.8372458243, 314593.4784342034)
- p2 = (456263.2937615273, 1153952.967543364, 162868.9768281737)

`chart_frame` returns `Ok`; `frame.project` gives `[[0.0, 0.0], [986929.8309759458, 0.0], [640933.5522426476, -2.1827872842550278e-11]]`; `of_polygon` reads `Clockwise`; `triangulate_chart` returns `Ok` with 1 triangle, flipped.

**A second, at the default ε 1e-9**, reach 1e8, intended width 3.977473166754309e-9:
- p0 = (18409180.16878206, 56587228.806545384, 58492444.876291014)
- p1 = (-50141553.92487316, 124264406.09460494, 31648515.775998518)
- p2 = (-49329521.01241587, 123462721.0928801, 31966501.48712637)

projected `[[0.0, -0.0], [99656478.8476065, 0.0], [98475975.9422211, -1.1175870895385742e-8]]`, same outcome.

Rates, 20 000 random thin triangles per row: at ε 1e-12 and reach 1e6, 18 303 frames accepted, 463 `Clockwise`, 1544 `None`; at ε 1e-9 and reach 1e8, 3865 accepted, 20 `Clockwise`, 78 `None`. All at the chart level (`chart_frame` → `project` → `triangulate_chart` in a unit test); I built no body, so whether a finished body can carry such a face is not established.

**On keeping things:** the probes and mutation scripts are kept in my scratch directory (`probe.rs`, `probe2.rs`, `planar_probe.rs`, `mut*.sh`), and the main checkout is still at e2cb8fa6a6. I had already removed the side worktree and will recreate it at the new head when you send it; its build directory is kept, so that costs seconds. The container is ephemeral, so if it is reclaimed before the delta confirm I will rebuild the probes from the report (they are small).
