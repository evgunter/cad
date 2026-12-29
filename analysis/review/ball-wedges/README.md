# Balls against wedges and slabs through their poles: review probes (PR 12181)

A stage is a directory with a built `pncad.so`, made as
`../merged-walls/README.md` says. Then `./run.sh <head-stage> <base-stage> <out>`
(about half an hour on four cores).

- `bw.py`: 354 scenes: drilled and slotted balls against a wedge with a far face
  (`w`), a slab with a face through the poles (`s`), two wedges (`t`), cuts in steps
  (`step`), wedges that lean (`tilt`), and an apex or a face a little off the poles
  (`band`). Each runs in six operations, both orders, and with the hole and the
  wedge as the tools of one Subtract. The volumes are computed there, by slices.
- `br.py`: 378 scenes for PR 12210: balls with off-centre round holes, straight, askew and
  tapered, one or two, against a flat or two, each with the ball's seam at three places.
- `cmpbw.py <out>`: volumes, the mesh, validity, names and ties, against the base.
- `ord.py <scene>...`: whether the two orders of an operation give one set of names
  (`STAGE=<stage>`). `w0` is a ball whose two orders keep different seam pieces.
- `tight.py`: three volumes at finer measuring steps.
- `CAD_TOLERANCE_EPS=1e-6 EPS=1e-6` with module `bwe` runs a third of the scenes at another tolerance.
- `br-refusals-89b76c202b67.tsv`: the 412 of `br.py`'s 2,844 results that PR 12210's head refuses at 1e-9.
  `br-hole-first-refuses.txt`: the 57 scenes where the hole then the flat (`N`) refuses and the flat then the
  hole (`M`) builds. Operations: `D` ball less flat, `E` flat less ball, `I` `J` their intersection, `U` `V`
  their union, both orders. One scene: `F=<scene> SEC=600 python3 hq.py <stage> <out.json> br`.
