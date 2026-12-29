# Names of a split's crossings: review probes (PR 11324)

A stage is a directory with a built `pncad.so`, made as
`../merged-walls/README.md` says. Then `./run.sh <head-stage> <base-stage> <out>`
(about an hour on four cores).

- `sp.py`: the scenes, each with its plane and with the plane reversed, splits of
  splits (`tw_`), and Booleans that read a half (`th_`).
- `cmpsp.py`: names against main, the two halves against each other at each
  crossing, and each half against the other half of the reversed plane.
- `truth.py`: the side that a crossing says is entering, against the solid's own
  normals there.
- `dt.py`: the PR's document test, through Python (`STAGE=<stage>`).
- `rodtab.py <out.json>` (`STAGE=<stage>`): all the sets of `rt.py` in both member
  orders, some as cuts and meets too; `rodtab.py cmp <old> <new>` compares two builds.
- `eq.py` (`STAGE=<stage>`): two equal round rods at right angles, by operation, seam
  rolls and radius. Their intersection refuses its names where a seam runs through
  the two points at which the walls touch.
- `faults.patch`, against `2a2dd42b1`: `FAULT=1` to `11`, read by
  `cargo test -p editor-core --lib split_crossings`. 10 and 11 stay green.

Two round rods that cross and refuse to unite (main, 2026-12-26), beside the PR:
`STAGE=<stage> python3 rods.py "[v(), v(r2=.45), v(rl2=45)]"`, where `v()` is the
refusing pose and its keywords change it; `rt.py <set>...` the sweeps; `nm.py` the
same rods placed otherwise; `zz_rods.rs` a `sweep` test (`RODS="0.6,0.4"`) that
builds them through the kernel alone.

A document unites in the first member's own frame, so the kernel meets these rods
at z = 2 of a rod from z = 0. `zz_rods.rs` with `Z0=0` refuses through the kernel
alone, and with `Z0=-1`, the pose as drawn, it builds. `rods-print.patch`, against
`2a2dd42b1`: `ZZ=1` prints the reading that refuses and both operands' edges.
