# MEASUREMENT ONLY — the census buckets rebuilt (embedchart/reflex-unshared-clip)

Lane C's per-test census lists were not committed. These are rebuilt from
`editor-core::all` and `topo::all` ONLY (sweep, mesh, step-import and the
rest not run), on this branch (embedgate/gate-measure + departure-planar-edge
trace + main at 896c1f5ffc), gate on, dev profile at opt-level 1, f64.

- `cargo nextest run -p <crate> --test all` with TMP_TRACE=1, 600 s cap:
  editor-core::all 3487 run, 101 failed + 1 timed out (2644 s);
  topo::all 1288 run, 119 failed (595 s).
- Each failure whose output carries an engine-refusal trace (35 + 24) was
  run again alone with CAD_GATE_LOG, as is and under TMP_REFLEX;
  `buckets.tsv` gives the face kinds and refusal of each test's first
  refusing gate row in both runs.

Buckets of the brief: Cylinder/Plane 12, Plane/Cylinder 10, Cylinder/Cylinder
1, all in editor-core::all (topo::all holds none). Under TMP_REFLEX none turns
Embedded; two move from `Uncertified Departure at edge` to
`Budget Depth` (the distance walk beside the tangent ruling).
