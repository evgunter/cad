# Probes of PR 11235 (never merged)

`cargo run -- <arg>`, with `PROBE_N` draws, `PROBE_OUT` a directory for one
line per reading, and `TIGHT` for two short spans in a shallow X.

- `k`: two edges at a corner the box moves, stated by `line_through`. Main
  answers 8 of 8 to ±0.1, the head 6 of 8 from ±1e-4.
- `f`: two edges at one stored corner, at `f64`, far from the origin.
- `c`: the corner by several spellings.
- `sa`, `sb`, `la`, `lb`: spans of one line at ε 1e-9 and 1.37e-12, a box
  against its members. `arcs`: the same of two arcs. `d`: boxes a bisection reads.

`short-tilted-poses.txt` holds the first six draws of each kind of
disagreement at each ε, the same on main and on the head.

`mutants.patch` puts five changes in the kernel behind `RMUT`: 1 no rounding
charged, 2 the run's middle past an end, 3 the ends' open readings dropped,
4 the sense turned over, 5 (a prototype) no length asked at a joint.

For the fix pass (81649acaa7): `JOINT=1` with `sa` or `sb` draws pairs about a
joint, `o` a short edge folded back at a corner, and `mutants-fix-pass.patch`
is on that commit: 2, 3, 4 as above, 6 the joint at the first's stop missed,
7 the two lengths' charge a quarter of what it is, 8 the joint read without
the sense.
