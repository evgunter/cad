# Review probes: PR 9147, the ring composite states its enclosure (lane r1)

Frozen head `4c9c76dfd`, base `3220734c9`.

- `crates/geom-brep/src/curve_face/composite/r1_probe_rows.rs`: 480
  fixtures (the PR's eleven rebuilt from its recipe, and steep, knotted,
  near-end, near-zero-parameter, higher-degree, curved rational, in-box
  shallow and fat-interval ones). `r1_dump_*` print each fixture's data
  and the walk's brackets at `f64`, `Interval` and `Dual64`, and what
  `cross`, `decide_each` and the storing door answer. `R1_ZERO` re-runs
  the dump at another band (`R1_ZERO=1e-12`, the CI's fine row). The
  three `r1_red_*` rows are red at the frozen head.
- `oracle.py`: an exact-rational oracle (`fractions`, general de Boor,
  the residual's sign as `implicit_residual` writes it on the model's
  `f64` data). It holds every dumped bracket against the exact root,
  the stated reach against the bracket's own chord, and counts the
  floats between a bracket's ends.
- `compare.py`: the meetings of two dumps (main's and the head's).
- `mutants.py`: the mutants run, each against geom-brep's `curve_face`
  rows and the oracle (`TOPO=1` adds the topo rows the PR moves).

```
cargo nextest run -p geom-brep -E 'test(r1_dump)' --no-capture \
  | grep -E '^(FX|RUN|CROSS|DUALDIFF)\|' > dump.txt
python3 review-probes/composite-r1/oracle.py dump.txt -v
R1_ZERO=1e-12 cargo nextest run -p geom-brep -E 'test(r1_dump)' --no-capture ... > dump12.txt
R1_ZERO=1e-12 python3 review-probes/composite-r1/oracle.py dump12.txt -v
```
