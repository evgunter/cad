# Probes of the review of PR 11206

`./run.sh c159f8d28 mn a1` builds the probe and runs scene files. `mn` is the
minimal shapes (B2, B3, A8, A9 build on `7884bf2fa` and refuse on `c159f8d28`);
`lost.txt` holds the 24 scenes that main builds and `c159f8d28` refuses;
`a1` to `a6` are random walls with holes and a tool, `nr` a tool's side within
the tolerance of the seam, `pn` round pins (minutes each).

- `zz_wall.rs`: a test target of `sweep`; its scene format is at the top. Tools
  are slots (`s`), wedges between two planes through the axis (`w`) and pins (`p`).
- `genw.py <seed> <n> <out> <walls> <ops> <s|w|p...>`: scenes with their exact
  volumes. Needs `numpy`. `cmpw.py <scenes> <base out|-> <head out>` compares.
  In `a1` to `a4` a few holes overlap the tool; there the stated volume is wrong.
- `instrument.patch`, against `c159f8d28`: with `ZZ=1` the old reading is asked
  beside the new one and single paths against each other; `CURE=1` asks the old
  reading where the new one is silent; `FAULT=1` to `5` are planted faults.

`k1` splits drilled walls by planes (`gensp.py`, compared by `cmpk.py`).

For `5085f689f`: `bl` drilled balls less a short wedge with a side on the seam
(built on main, refused there), `po` wedges over both poles, `pl` balls, tori and
rods cut through (`genpole.py`), `k2` more splits; `instrument-5085f689f.patch`.

For `745bbaeab`: `th` (`genth.py`) two slivers in one tool, a seam cut twice,
hairs off the seam, slim wedges and poles; `mi` mirrored; `in` wedges over the
poles with the seam in what is taken. `instrument-745bbaeab.patch` adds to `ZZ`
the counts of the three thin arms (Out, In, both), and `NOTHIN`, `NOIN` and
`FLIP`, which switch off the width reading, its In arm, and turn every path's
answer round. In `cmpw.py` each scene counts its drilled wall as a result too;
in `th` the expected volume of the 170 degree wedges is wrong.

For `dc9b8e189`: `hb`, sides 5e-10 to 5e-8 rad off the seam on five walls.
`instrument-dc9b8e189.patch`: with `ZZ=1` it prints each time the width is asked,
what the paths said before it, and its answer. `zz_wall.rs` without the line that
prints `zz_counts` goes with it.
