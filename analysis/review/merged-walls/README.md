# Merged walls in any order: review probes (PR 11252)

Scenes through Python, on the PR and on its merge base, in every order of the
operands. `x@0213` is scene `x` with its members in that order.

Build the module of each commit, each in a worktree and target of its own:

    CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_OPT_LEVEL=1 \
      cargo build --release -p pncad-py --features extension-module
    mkdir -p <stage> && cp <target>/release/libpncad_py.so <stage>/pncad.so

Then `./run.sh <head-stage> <base-stage> <out dir> [q1 ...]`. It prints what is
lost, gained or changed in cells or names, each moved volume, and the scenes
that turn on order. The scenes use `lib.py` and `n1.py` of
`borders/ring-through-a-wall-review`; `lib.py` reads `crates/pncad-py/tests`.

- `q1` cones and toruses, a far or swallowed member, later cuts. Its `apex`
  scenes build on neither side: use `q6`.
- `q2` circles of 2, 3 and 5 arcs, and balls. `q3` partial turns, and splits.
- `q4` sectors round one axis: meeting, overlapping, one inside another.
- `q5` a ring's cap with a feature on it, cut or united again.
- `q6` cones with the apex in the wall. `q7` balls, bores, cylinders and cones,
  notched or opened, then cut again.
- `q8` cones opened by wedges through the axis, then cut again inside the glued face (the cones of `q7` refuse on both builds).
