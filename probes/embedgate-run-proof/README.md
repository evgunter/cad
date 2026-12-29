# A run's sheets proved apart where they cross

What backs `work/censusread/two-overlapping-jaws-are-proved-apart-but-for-the-bound-on-pairs.md`.
Nothing here is wired into a cargo target. Main 405b44efc9d, 2026-12-28.

- `overlap_row.rs`: a test. Copy it to `crates/topo/src/census/`, and mount it in
  `crates/topo/src/census.rs` beside `curved_attempt_rows` (`#[cfg(test)] mod
  overlap_row;`). It is green on main. Set `MOST_PAIRS` in
  `crates/topo/src/census/run_sheets.rs` to 16,384 and run it with
  `CAD_TOLERANCE_EPS=1e-6`: it is red, because the overlapping body passes.
- `pairs.rs`: how many pairs the proof reads on that body, or on another of its shape.
- `search.py`: the search for a shape that reads fewer.

```sh
rustc -O --edition 2021 probes/embedgate-run-proof/pairs.rs -o /tmp/pairs
env W=0.00086881387 C=0.021520802 Q=-0.0015233764 L=0.011322853 X=0.24612821 \
    R=0.79515083 EPS=1e-06 Z1=0.67 Z2=-0.91467325 Z3=0.4953232 K1=0.17 E=0.67 \
    EZ=0.67 M=1000000 /tmp/pairs        # reads 14918
python3 probes/embedgate-run-proof/search.py 1 480 /tmp/pairs   # seed, seconds, counter
```
