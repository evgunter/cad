# Reflex corners on curved charts at the gate, diagnosed

Measurement only, for EMBEDGATE (2026-12-23). Tree: `embedgate/merge-main-2`
at `3e8f99a675` with PR 10100 (`97eea442b8`), PR 9967 (`e4dca70fb7`) and PR
10028 (`4df73ac156`) merged in, `f64`, default ε. Neither 1e-6 nor 1e-12 was
run, nor `Interval`.

`trace-and-switches.patch` applies to that merge. Its `CAD_PROTO` is a sum of
trial switches. **They are trials, not fixes**: no soundness argument and no
must-refuse rows. The `probe_*`, `ps_*`, `pc*` and `pa*` tests ask one
operation each.

- 16: a cone's convex corner at a vertex alone as a quadrant (from
  `embedgate/cones-measure`).
- 128, 256: PR 10100's cut on a cylinder, on a cone.
- 512: `held_to_ties` takes tier 3's side of an edge along a face
  (`Tier3Facts::edges_along`) where the edge has no tie.
- 1024: a pair stuck together is not refused where cells the band's width
  about the vertex certify it.
- 2048: `arc_pencil` takes the same fact for a tie, and is asked though the
  face whose surface is the separator is not presented.
- 4096: `present_notch` read on a cylinder, a cone and a plane.

`runs.tsv` has what each switch sum did. `stopped` is a run cut off, with no
verdict.
