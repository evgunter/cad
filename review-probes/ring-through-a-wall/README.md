## Run the whole set

Build the Python module of both commits, each in a worktree and a target
directory of its own, and put each `pncad.so` in a directory (a *stage*):

```sh
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_OPT_LEVEL=1 \
  CARGO_TARGET_DIR=<target> cargo build --release -j2 -p pncad-py --features extension-module
mkdir -p <stage> && cp <target>/release/libpncad_py.so <stage>/pncad.so
```

Then, from this directory:

```sh
python3 all.py <head-stage> <base-stage> --out <dir>        # every scene, on both builds
python3 all.py <head-stage> <base-stage> n5 n7 n8 s6        # some modules
```

It exits 0 only where nothing that the base builds is lost: refused, crashed,
timed out, invalid, not watertight, of another volume, or (`n1`) built in fewer
member orders. It prints each loss, what timed out on the base and so was not
compared, and the scenes whose names turn on member order.
The set is 1328 scenes, each run on both builds. A whole
run takes 29 minutes on four cores. At `a21b4393bf` against main `a49f608ca5`
it reads: 805 build on both, 256 newly build, 216 refuse on both, and 51 are
lost, 25 to the split's panic (`n2 Cspcut`, `n4 sl45`, `n5`) and 26 to a second
operation on a ring cut flat (`n2 Dflat_uover`, `n7 cap_`, `n8`).

It does not hold: any ε but 1e-9 (set `CAD_TOLERANCE_EPS` and `EPS` alike, at
1e-6; 1e-12 refuses at the default session size), ties that only the head has
(compare `ties` in the two files of `--out`), the order tables of `n6.py`, the
mug's fillet, pick and edit (`mug3.py`), and the two Rust probes.

## The first look, at `3bf48c4536`

Probes of the review of PR 10527 at `3bf48c4536`, against its merge base `ce89b235a3`.

- `run.py head|base <module> [filter]` runs one process a scene against a
  release `pncad` module staged at `/home/user/stage-<head|base>`, and
  `d.py <head.txt> <base.txt>` prints the scenes whose cells, ties, names or
  outcome differ. `CAD_TOLERANCE_EPS` and `EPS`, set alike, choose another ε.
- `s10` and `s5`: two stacked collars with their seams turned apart, cut across
  the joint. `s6`: a ring cut flat. `s1 order`: a ring, a bead over its seam
  and a block, in every member order. `s2`: a split against the same cut by a
  subtract.
- `kernel_probe.rs` is a `sweep` integration test (add a `[[test]]` entry);
  `pending_face_probe.rs` goes inside `merge_faces.rs`'s unit tests.

## Second look, at `a21b4393bf` against main `a49f608ca5`

- `go.sh <module> <filter> <tag> [seconds]` runs both builds (staged at
  `/home/user/stage2-<head|base>`) into `r2/`, and prints what main builds and
  the head refuses (`LOST`), kernel bugs, invalid bodies and moved volumes.
- `n5`, `n4 sl45`: stacked collars, slotted, then split on a slant. `n7 cap_`,
  `n8`: a second cut or union on a ring already cut flat.
- `n1`: every member order, each name held to the same place on the body.
  `n6.py <case>`: the member orders sorted by the result they give.
- `n2`: collars cut twice, rings cut flat, handles near a rim, 160 random
  chains. `n3`: a bar's edge lying on a cylinder's wall.
