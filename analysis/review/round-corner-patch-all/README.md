# Probes for PR 11184: a fillet round every edge of a corner with a round edge

At `4175c25f7fe3`. The section of the rounded solid at a depth is the outline moved in by the
band's offset there, each corner whose upright is asked for rounded about the point one radius in.

- `rp.py <seed> <n> <jobs> <out>`: plates, pocket floors and mouths, boss feet, half of them
  turned; a bit just in or just out. `HARD=1`: walls that curve hard, horns, corners from
  0.002 rad off straight on. `PARTF=1`: a run of the rim. `t2.py` tallies.
- `big.py`: wide bosses and pockets; a clear one that refuses is tried again along the axes.
- `slot.py`: a slot in the wall beside an upright. `both.py`: every edge of a plate, both ends.
- `p3.py <seed> <n>`: the regions of the reach at such a corner, in space, against what goes.
- `sp1.py`, `sp2.py`: named shapes, and rims that come back to their corner, both verbs.
- `ops.py`, `ops2.py`: cuts, drills, a shell, STEP and a second blend on the patch.
- `words.py`: the four refusals and their ways out. `cmpm.py`: names, order, volume and STEP
  text of the same requests under two modules. `inv.py`: bodies that main's own two-edge
  corners hand back and `validate_geometric` refuses.

Run with `../round-corner-reach` and `../bore-rim-split` on `PYTHONPATH`, the built module, and
`crates/pncad-py/tests`.
