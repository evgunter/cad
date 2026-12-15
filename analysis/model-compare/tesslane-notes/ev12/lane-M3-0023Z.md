M3, measured.

(1) r 0.1 c 0.9 and r 0.05 c 0.95 do not panic inside topo. `topo::boolean::subtract` returns a typed refusal, `Err(CurvedBooleanUnsupported { operand: A, face: FaceKey(3v1), kind: Torus })`. My scratch helper (`torus_less`, probe-only, trimmed.rs:8220) calls `.unwrap()` on it inside a catch_unwind and prints "boolean panics". So the boolean refuses the torus-less-a-box at those two cells, typed. Not checked: which branch of the boolean picks this refusal.

(2) The pole map's cells come from the row on main `a_circle_beside_a_pole_meshes_across_the_delta_sweep_where_the_fold_cure_converges`, crates/sweep/tests/spheres_crossing_off_every_edge.rs:485 (origin/main).
- The geometry is the unit ball against the radius-0.01 ball, `toward(r, 1.0, dir at θ + off)` with θ = acos(1 − r²/2), off ∈ {1e-3, 1e-5, 1e-7}. The ops are a ∪ b, b ∪ a and a ∖ b, at δ ∈ {0.2, 0.1, 0.07, 0.05, 0.02, 0.005, 0.001, 2e-4}.
- 1e-5 refuses its departure (`refuses_its_departure`).
- The row already pins the nine refusing cells: `meshes = off > 1e-6 || ![5e-2, 2e-2, 5e-3].contains(&delta)`, otherwise it asserts FoldedTriangle. The nine are off 1e-7 × δ {0.05, 0.02, 0.005} × {a ∪ b, b ∪ a, a ∖ b}.
- The tracker item it cites is work/tesslane/the-sphere-arm-triangulates-in-one-affine-image-of-its-chart.md.
- My lane_pole_map (probe only, the same file at line 908) is a copy of that loop without the 1e-5 leg, plus labels.

Running now: the tangent cell (main done, all mesh; the four states in progress), the small far rim (main, S3 K1024, S3 K16, S2, S1, today), and the two-ends cell. The switches are built on the probe as LANE_TAU (1/16, or R2 = the same threshold as part 2) and LANE_R2 (K1/K16/K1024, F1/F16/F1024 = max(2^-20 step, K allowances)); not yet committed. The deciding cells come first, as they land.
