# PR 9299 — the first review's oracle

Laid out by the orchestrator from the reviewer's message, word for word
(the reviewer's brief forbade it to push). Not built by the
orchestrator. `Cargo.lock` is a copy of the root's at the frozen head
`94984909c1`.

An exact oracle (i128 on integer grids) sharing no code with
`mesh::read_bounds`: its own edge balance, a ray-cast winding at
points just in front of and behind sampled rational points of each
triangle, and coplanar overlap; then seven exact variants of each soup
(scales 2^120 and 2^-149, a unimodular shear to 24-bit coordinates and
the same at 2^-125, mirror, shuffle with corner rotation, a shift).

Run, from this directory:
`cargo run --release --bin fuzz -- <seed> <count> <grid> <max components>`.
The review's runs: seeds 1, 2, 3, 4 with counts 4000, 4000, 4000, 3000
and (grid, max components) (3,3), (4,4), (2,5), (5,2); then seeds 11–14
at 3000 each over the same four. About a minute a batch on one core.
A clean run prints one `TALLY` line plus `REPORT`/`ORDER` lines (the
report differs, the verdict does not); any `FALSE-PASS`, `SUSPECT`,
`KIND`, `VARIANT` or `PANIC` line is a finding.
