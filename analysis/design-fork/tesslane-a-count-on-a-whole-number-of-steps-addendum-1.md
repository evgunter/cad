# Addendum 1 to the problem statement (sent to every designer alike, 2026-12-07)

The unit's implementer lane was asked to diagnose the three bodies on the frozen head. Its message follows whole. It is that lane's reading, from local prints it has since reverted; the orchestrator has not checked it, and it is evidence to weigh, not a finding. It proposes nothing, and nothing in it is an instruction to you. Two things in it bear on the statement: the thin lemon wedge is NOT this cause, and it carries a list of the count sites and a reading of what the certificate rests on.

---

    unit 6 DIAGNOSIS (frozen head, local prints at trimmed.rs's sizing site; prints and scratch test reverted, nothing pushed).
    
    1 HEMISPHERE BOSS (block 4×4×1 ∪ ball_poled_z(0.5,(2,2,1))), sphere face 9v5, δ 0.1 and 1 alike:
    - Polygon box: u [−2π, 0], v [−2.220446049250313e-16, π/2]. dv = 1.5707963267948968 (π/2 + 1 ulp); hv = π/4 (the sphere cap).
    - dv/hv = 2.0000000000000004, and rows_at_steps' `ceil_count(v1 − v0, hv)` asks 3 gaps → rows at π/6 and π/3. On an exact π/2 it asks 2 gaps, one row at π/4.
    - Columns: du/hu = 8.0 exactly; nu 8, same as the curved lane's `grid_counts` (ceil(uspan/hu)). repeat_columns does not move it (nu_raw 8 = nu 8). One-row floor off. No correction, no fold.
    - Lattice nodes 14 (7 interior columns × 2 rows) against 7 → 2·7 = 14 more triangles: 26 → 40.
    - Curved `grid_counts` on the same face: nv = ceil(vspan/hv) with its own vspan, which gave 2.
    - CAUSE (a): YES, the one-ulp window over the cap. The v0 of −2.2e-16 comes from a polygon point the lift places a hair below the equator.
    
    2 DONUT LESS SLAB, two torus faces:
    - 2v3: v [π, 3π/2], dv exactly π/2 → 2 gaps, 1 row, 34 triangles, equal to the base.
    - 5v1: v [−π/2, 2.220446049250313e-16], dv/hv 2.0000000000000004 → 3 gaps, 2 rows. 48 triangles at δ 1 (66 at 0.3, where hu 0.576 → nu 11, still exact for both faces).
    - CAUSE (b): the SAME one-ulp ceiling, not the floor or the pole guard.
    
    3 LEMON WEDGE (Partial(π+0.5), bulge 0.02, δ 3), spindle face 3v1:
    - Window u [0, 3.6416], v ±0.0399947, dv/hv 0.696 → 1 gap, no row. Floor off (onemer false); nu 5, but with no row no column lays a node: 0 lattice nodes.
    - 6 polygon points (each pole's two copies plus one chord point per meridian). Folds 1, corrections 0 → 6 triangles.
    - NOT the ceiling: the extra triangles are the fold cure's point.
    - Whether the base's 2-triangle mesh folds under the corner read was NOT measured: the probe vouches for it as wound, so as far as I know no promise requires it. Open, to measure.
    
    4 DOES THE PAGE REQUIRE THE LARGER COUNT (1, 2)? No.
    - The extra row comes from an ulp in the window. A two-gap lattice there is cells π/4 + 1 ulp tall, and every triangle is certified on its own corners (below).
    - The base meshes were certified within δ. These are greater counts with NO promise behind them.
    
    5 FEWER CLASS:
    - The fillet quarter-bands are the same mechanism pointed the other way: the curved lane read π/2 + 5.6e-14 → 3 gaps; the stored lift reads exactly π/2 → 2.
    - HYPOTHESIS, not measured on your probe's bodies: your oblique, coarse-δ fewer rows are the same. The curved lane read its window off placed points, ulps over a multiple; the chart lane reads the stored row.
    
    6 (c) HIT LIST — `ceil_count(window, step)` with a window from geometry:
    - chart_table::rows_at_steps, sphere/torus/spindle arm `ceil_count(v1−v0, hv)`: REACHED (above).
    - chart_table::rows_at_steps, cone arm `ceil_count(2(√v1−√v0)√v_w, hv)`: reachable in principle, not seen.
    - trimmed::tessellate_trimmed `ceil_count(u1−u0, hu)` (nu, then repeat_columns): reachable when a u corner sits an ulp off a multiple of hu. Full turns read exactly 2π here; not seen.
    - chords.rs:134/138/145 (circle/ellipse/spiric spans over sagitta-type steps), 321 (curvature_step), 442 (tighten, `s·span`), 1092/1101: edge spans from stored or computed intervals. Reachable; an extra chord point on a shared edge.
    - nurbs_cert.rs:1089/1090: per-knot-cell counts over knot spans. Exact knots in practice; reachable only with inexact knots.
    - trimmed.rs:2370 (reach_graded, log-ratio pieces) and 3484 (pieces along a collapsed side): computed windows, reachable.
    - Not exposed: trimmed.rs:2769 (repeat_columns' next count), trimmed_collapsed_rows.rs:436 (window 1.0, constant). sizing.rs:1169/1191/1419 are under cfg(test).
    
    7 (d) CERTIFICATE:
    - Nothing rests on a cell being ≤ the step. Each emitted triangle is certified from its own corners (`row.cert(tri, uv, singular)` → `verdict.read`, trimmed's emit and `join::held`), and a triangle reading over δ is corrected or refused.
    - The step is the first guess (trimmed module docs, "the certificate decides"). So a cell one ulp wider than its cap is held honestly by that per-triangle read. The cap's only role is the guess.
    - Not checked: whether any certificate bound inside `cert` assumes an angular span ≤ MAX_ANGULAR_STEP for its own validity (e.g. a small-angle expansion). That is the one place an ulp over the cap could matter.
