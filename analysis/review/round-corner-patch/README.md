# Probes of the review of PR 11184

`./run.sh 2adbbbbfe` builds the probe and runs the witnesses: requests that a
blend must refuse, since a blind hole ends in what it takes away.

- `zz_corner.rs`: a test target of `sweep` that blends the prisms of `$SHAPES`
  and writes the volume or the refusal to `$OUT`; the line format is at its top.
- `genc.py` outlines of lines and arcs, with the exact volume (offsets of the
  outline, corner by corner); `gend.py` random subsets of edges; `genm.py` what
  is built without a patch; `genv.py` voids, `genh.py` blind holes. They need
  `numpy` and `shapely`; `genc.py`, `gend.py`: `<seed> <n> <out> <plate|pocket|mix>`,
  the rest `<seed> <n> <out>`.
- `cmpc.py`, `cmpd.py`, `cmpv.py` compare the output with the truth.
- `faults.patch`: five planted faults (`FAULT=1` to `5`); `trial-cure.patch`: `FAULT=6`.
