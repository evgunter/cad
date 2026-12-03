# shared-walls: the census door on the row's two witnesses (MEASUREMENT ONLY)

Never merged. Harness: this branch's `MEASUREMENT ONLY` commits on main
`92d53f252` (the census door `TMP_GATE` at both at-rest doors,
departure's exit note with each face's local walls and presentation,
the carrier arm's reads `TMPCARRIER`, each face's kept run per near
edge `TMPRUN`, `graph_read`'s refusing step `graph:<step>`). f64, opt-1
test build (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, the integration crate at
opt 0, as `local-scripts/test-fast.sh`).

- `m1-before-seam.txt` / `m1-after-seam.txt`: the seam corner on the
  harness, and with the two-piece reading merged (`da1124d17`): 24/4
  both; the row's one cell pair has the plane `Pair(Curve,Curve)`
  after, unsigned (the cylinder's rates `[-0.642, 4.4e-16]`).
- `nr-*.txt`: both witnesses on the harness merged with
  `embed/near-run` at `53ad16522`: verdicts and extents unchanged.
- `m3-*.txt`: both witnesses with `TMPRUN` and `graph:<step>`: the
  plane faces' kept runs `2.2e-16` / `1.39e-17`; the brick's 4 `Local`
  at `graph:chosen` on both axes.
- `eleven-verdicts.txt`: the converging-walls unit's eleven census
  tests on the harness, verdicts per test.
