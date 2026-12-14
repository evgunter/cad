# Review probes for PR 9299 (`[mesh.boundary]`, `mesh::read_bounds`)

A reviewer's throwaway instruments, as run against head `94984909c1`.
Nothing here is a row of any suite.

- `probe/` — a standalone crate (its own `[workspace]`), path-dependent
  on this checkout's crates.
  - `src/lib.rs`: an oracle that shares no code with the read: an f64
    solid-angle winding number just behind and just in front of sampled
    points of every triangle, plus a by-coordinate edge census.
  - `fuzz N G [seed]`: N soups of 1–3 tets and boxes on the integer
    grid `0..=G`, the read against the oracle; also two calls compared,
    and a permuted copy's verdict.
  - `fuzz2 N seed`: polycube boundaries, polycube + tet, nested
    polycubes, tet pairs, exact slivers, extreme scales.
  - `cases`: hand-built edge cases, printed.
  - `perf [sphere|pole|cubes|shell|shell2|cross|book]`, `cubes K pitch
    [jitter]`, `real`: timings. `perf book` and `real` at δ 1e-6 ran
    out of memory at 15 GB.
- `exact2.py FILE…` — exact rational truth for a mesh of two outward
  tetrahedra (one `tris=[…]` literal per line): fail iff the closed
  tets meet in a set of dimension ≥ 2.
- `exact3.py FILE` — the same for a polycube boundary plus one
  tetrahedron (whole `FALSE-REFUSE` lines of `fuzz2`'s output).
- `mutants.py` — the mutant table. It expects `$PROBE_SCRATCH/wt` (a
  worktree of the head) and `$PROBE_SCRATCH/rows` (a crate whose
  `tests/` hold copies of
  `crates/mesh/tests/a_solid_mesh_bounds_a_region.rs` and
  `crates/stl/tests/a_mesh_that_bounds_no_region_is_not_written.rs`,
  dev-depending on the worktree's `mesh`, `stl`, `topo` and `sweep`
  with `test-support`, `profile`, `geom-core`, and `slotmap`).

Run, from `review-probes/pr-9299/probe`:

    cargo run --release --bin fuzz -- 100000 3
    cargo run --release --bin fuzz2 -- 40000 99 > out.log
    grep FALSE-REFUSE out.log | grep 'mode=5' | sed 's/.*tris=//' > fr.txt
    python3 ../exact2.py fr.txt
    grep FALSE-REFUSE out.log | grep 'mode=3' > fr3.txt && (cd .. && python3 exact3.py probe/fr3.txt)
    cargo run --release --bin cases

**The float oracle is reliable only on dyadic coordinates.** At scales
such as 0.1 or 1/3, f32 narrowing turns exact touches into overlaps
about 1e-9 thick that sampling steps over; every `FALSE-REFUSE` and
`FALSE-PASS` line it prints there has to go to the exact scripts
before it means anything. On the run reviewed, all 34 such lines were
the oracle's error.
