# Shared-edge stops: the measurement tree

MEASUREMENT ONLY, not for merging. `embedgate/merge-main-3` (0627fe6bd2) with
`embedgate/edge-on-its-surfaces` (PR 10100 in it), PR 10165's `injective.rs`
commits and PR 10151, the census lane's refusal trace, and stand-ins behind
environment variables:

- `EXP_HALF`: a convex flat face with one shared edge near, read as that
  edge's half-plane;
- `EXP_AXIS`: PR 10102's reading by height and offset, for a cone alone;
- `EXP_PIN`: a corner's vertex gap a millionth past epsilon read as within it;
- `PROBE_PINCH`: the junction lane's probe, not run here.

`CAD_GATE_LOG`, `CAD_BODY_DUMP` and `CAD_NOSEP_LOG` log findings, refused
bodies and cells no separator parts; `CAD_GATE_PASS=1` lets a body finish.
`run1.sh` runs one test under them, `an.py` prints a refused pair.
`results.tsv` is what each test read, f64, default epsilon, unoptimised build.
Trees: 1 has no PR 10151 or 10165; 2 has both; 3 is 2 with `EXP_PIN`.
