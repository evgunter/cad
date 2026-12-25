# Probes for the reach of a blend at a corner

Written before the change was read, and run on main `1def3c6919` for the baseline.

- `orc.py`: what a fillet or chamfer round a whole top rim takes, from the outline
  alone: every side moved in by the band's offset at a depth, neighbours met at the
  crossing that grows out of their corner. Volume by quadrature over the depth, and how
  far a footprint stands from what is taken.
- `gen.py`: outlines with at least one arc (half discs, segments, pies, lenses, bites,
  random ones), and a feature near one corner: a blind or a through hole, a void, a post.
- `run.py <seed> <n> <jobs> <out>`: each scene with and without its feature, judged:
  clear must build at the oracle's volume and mesh, crossing must refuse. `LEAN=1` for
  square holes and posts that lean. A quarter of the upright ones are a pocket's foot.
- `TURN=1` poses each scene at random; `PAIR=1` puts a void and a post near one corner.
- `sum.py <out>...`: the table. `fixed.py`: the two scenes of
  `a-rounded-rim-builds-over-a-hole-beside-a-turn`.

Needs `sp.py` of `../bore-rim-split`, the built module, and `crates/pncad-py/tests`.
