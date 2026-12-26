# A pinched member of a union: review probes (PR 11379)

A stage is a directory with a built `pncad.so`, made as
`../merged-walls/README.md` says. Then `./run.sh <head-stage> <base-stage> <out>`
(about two hours on four cores).

- `pi.py`: halves that a split pinched, united, met and cut again, with partners
  at and near the pinch, patterns, copies and nested unions, each in every order.
- `pj.py`: two, three and four slim pyramids tip to tip, so that one point has as
  many vertices, in place and turned.
- `pb.py`: a third body's vertex 0, 3e-10, 1e-9, 3e-9, 1e-8 and 1e-6 off a pinched
  point, along x, along z and aslant, and a pinch whose own two tips are that far
  apart (the tolerance is 1e-9).
- `pg.py` (`STAGE=<stage> python3 pg.py`): two wedges, tip to tip, as members of
  their own, with their floors joined by a frame. It refuses on both builds in
  every order; the controls beside it build.
- `sp.py`: the split scenes of PR 11324.
- `cmppi.py`: names at their places, against main and between the orders.
- `faults.patch`, against `6f55b78b4a`: `FAULT=1` to `7`, read by
  `cargo test -p editor-core --lib names::`.
