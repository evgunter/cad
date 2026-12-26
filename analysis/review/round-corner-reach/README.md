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

Added for the review of PR 11308, at its head `cf7a05c8b`:

- `two.py <seed> <n>`: the two proofs (`reach::walls_near`, `reach::turn_reach`) written out in
  the plane: every point that goes at an offset must lie in one of the regions. `MUT=inf`,
  `noagain`, `nofar`, `x1.3`, `noturn` weaken a region, and each is caught.
- `genb.py`: outlines with deep arcs and thin necks and a bit 0.002 across where the other wall's
  carrier would have cut it off, or past both ends (`FAR=1`); a corner within a hair of straight
  on (`HAIR=1`); a line that runs tangent into an arc beside a corner (`TAN=1`). `PART=1` rounds
  a run of the rim, not the whole.
- `sites.py`: a pocket's mouth and floor, a boss's foot. `lean.py`: two walls that lean, judged
  by the finished mesh. `cmp.py a b`: two runs scene by scene.
- `clip.py`, `saddle.py`, `ly.py`: shapes and holes that main builds and the change refuses.
- `ladder.py <out>`: 20 ordinary outlines, both verbs: which shares of the size at which the
  face closes build, at the oracle's volume and with a whole mesh, and the largest.

For the second look, at `118b0339d`; every body is now held to `validate_geometric` and
`validate_pseudomanifold` too:

- `hull.py`: convex outlines with short sides in a row and walls that lean at will, a plate's top
  or a pocket's floor; the blend is the solid cut by each band. `NEEDLE=1` for corners within
  0.6 degrees of straight. `hs.py` tallies it, `hc.py a b` compares two runs.
- `draft.py`: a clipped plate with drafted walls. `box3.py`: three edges round a box's corner.
- `run.py` with `JOG=1` (`JOG=clear`): a short side whose next side turns away.
  `sites.py` with `DRAWN=1`: clipped and jogged outlines as a foot or a mouth on a wide block.
- `cmps.py a b`: only scenes that both runs drew alike.

Needs `sp.py` of `../bore-rim-split`, the built module, and `crates/pncad-py/tests`.
