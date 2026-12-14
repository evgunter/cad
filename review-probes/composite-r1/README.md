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

## Delta review (head `ad27299cd`, after the fix pass and the F1 build)

- `r1_probe_rows.rs` is adapted to the new `Bracket` (steep / band / end)
  and gains `r1_dump_delta_fixtures`: a kind × sine grid near and far
  from the world's origin (sines `10⁻¹` to `10⁻⁸`, surfaces to 1000 km),
  and 240 random steep crossings of degrees 2 to 9. It also reads
  `own_place` on every meeting `cross` joins.
- `oracle.py` now holds a band bracket to exact containment and a steep
  one to `16·u·L÷s` (`ratio` is the miss over `u·L÷s`).
- `census.py <dump> <scalar>`: what the walk answers over the grid.
- `mutants-delta.py`, `mutants-delta.txt`: fifteen mutants at this head.
- Red at this head:
  - topo `boolean::reduce::end_rule_rows::r1_a_joined_end_through_the_trim_keeps_its_pierce_wherever_the_part_stands`
    (green at the pre-F1 merge `716eb3b89`);
  - geom-brep `r1_red_a_knot_crossing_posed_shallow_is_placed`.
