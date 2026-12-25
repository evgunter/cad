# Probes of the review of PR 10872

`./run.sh <head> <main>` builds both commits, sweeps random and fixed shapes
through each, and prints how many orders are right, wrong or refused on each
side. The first build takes about 20 minutes a side and 7 GB of memory.

- `oracle.py`: the table by N2's text, from voxels alone, for members that are
  unions of integer boxes. It reads nothing from the kernel.
- `gen.py <seed> <n> <mode> <out>`: random shapes and their right tables. Modes:
  `u` unions, `fl` flush tops, `i` intersects, `d` cuts, `mix` nested.
- `zz_probe.rs`: a test target of `editor-core` that names every member order of
  the shapes in `$SHAPES`. In an expression `U`, `I` are n-ary, `D` cuts one tool
  after another, `M` cuts by all its tools at once.
- `cmp.py`, `show.py`: compare two runs, or one with the oracle.
- `xf.py` tilts or moves shapes. `gencyl.py`, `slant2.py`, `gaps.py`, `chain.py`
  and `scale.py` write cylinders, leaning walls near level tops, near contacts,
  tops that climb by less than ε, and unions of many members.
- `zz_door.rs`: a test target of `topo` that asks `region_meeting` of random
  outlines and lines, both ways round, against a grid.
- `faults.patch`: the planted faults, against `e4da9f3f1`, each switched on by `FAULT=<n>`.

`shapes/keels.txt` and `shapes/pair.txt` hold the shapes that still miss a wall.

`genkeel.py <seed> <n> <out>` and `shapes/settle.txt` are from the review of
PR 11034: grooves whose tips meet at points, along lines and crosswise.

## PR 11085

- `genrim.py <seed> <n> <out> <u|i|d|m|mix>[s]`: members on a coarse grid, so
  that edges share lines; keeps only shapes where some border has no single
  member on both sides. `s` shears and turns the plan.
- `shapes/merged.txt`: five blocks each, where a wall is cited that divides
  nothing, by member order; right in more orders on `da1eed6f3` than on
  `401c5db1f`. `shapes/intersects.txt`: two tables by order on `401c5db1f`.
  `shapes/arena.txt`: wrong as written once `arena` is left at 0 (fault 1).
  Each has its right tables in a `.oracle` beside it.
- `land.py <name>:<eps>...`: whether a name of one run sits on another piece in
  the other's table of the same order (`<name>.base.<eps>.out`, `.head.`).
- `faults-11085.patch`: planted faults 1 to 9, against `401c5db1f`.

`./run.sh 401c5db1f da1eed6f3` sweeps these files too.

`faults-11085.patch` also holds two tentative cures of `shapes/intersects.txt`,
as `FAULT=20` (a carved split read in its operand's own keys) and `FAULT=21`
(each step's own shared rims read); `FAULT=22` is both. `TRACE=1` prints the
rows, the lines and the lost regions.

For the delta at `ab63e52e1`: `genpart.py` (merged tops with holes, L-shapes and
overlaps under covers), `genin.py` (members flush inside others) and `genapart.py`
(a cover over all of one merged top and parts of two), each `<seed> <n> <out>`.
`shapes/lap.txt`: two regions taken to touch because they share area.
`faults-11085-delta.patch`: planted faults against `ab63e52e1`.
