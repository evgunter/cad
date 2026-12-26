# Review probes of PR 11685, at 97a81613050, against its merged main e3c2872b30

Wired into no cargo target. Copy `near_rim.rs` and `elbow_box.rs` to
`crates/sweep/examples/`, then `cargo build -p sweep --example near_rim --example elbow_box`.
Lines go to stdout as `pose | op | answer | open n | doors`, as `one_circle` of
`review/one-circle` prints them, and its `compare.py` reads two builds' lines.

- `near_rim <seed> <count>`: two bodies of radius 0.3, 1 or 7 about one axis, tilted and moved
  or not, cut so that an edge ends 0.1 to 20 eps off the other's wall. Six operations, and the
  union cut again (`U-c`, `U^c`). `CUT`, `LOW`, `UP`, `K` pin a draw, `SECS`, `JOBS`, `LOUD=1`.
- `elbow_box step <seed> <count>`: a rod with a raised sector and a ball over it, so that an end
  off the rim stands on the other's FACE, within the zero, with the junction glued.
- `elbow_box elbow <seed> <count>`: two rods at a bend and the lune of a ball outside it: the
  mitre edge has two faces, each with a rim of its own. No operation builds, here or on main.
- `elbow_box box`: walls and offsets over boxes of 0.2 eps, beside six members each.
- `mutants.patch`: switches in `off_the_rim`: `RV=wrongend|firstside|noside|inbandpass|lastface`;
  `RVLOG=1` prints each rim's reading, and whether two rims are of one face.

`step 129`, `1085`, `1221`: a union that fails tier 3' in band (`ContainRead::Vertex`), main too.
