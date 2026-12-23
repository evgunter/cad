# Solids to ask beside the census tests

For the V-THROUGH group (two plane faces, both read on through a vertex they
share alone), from the merge lane, 2026-12-23. Both use the helpers of
`crates/sweep/tests/rim_star_nodes.rs` (seams off the nodes, `PHI = 0.4`), at
the default eps, f64. Main and the gate refuse each `Uncertified`, Departure,
plane against plane at the node vertex (1, 0, 0), in 1 to 2 s.

1. foot less half rod: `subtract(fin(foot()), fin(across(&rod(0.0, 4.0))))`.
   The end disc's rim circle and the cap's arc and ruling all run along one
   line at the node, so both faces hold 180 degrees there.
2. mouth with half rod: `union(fin(square_mouth()), fin(across(&rod(0.0, 4.0))))`.
   Its edges at the node were not read, so whether it is this shape is open.
