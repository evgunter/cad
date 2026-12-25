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
