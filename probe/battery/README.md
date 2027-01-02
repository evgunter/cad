# NEVER MERGE: the deletion's battery, 2027-01-02

`install.sh TREE SHA` makes a worktree with the harness in editor-core's tests and builds its release binary; `TREE SHA apply` only applies it.
`run.sh PART [k/n]` runs one part on both trees (`TREES=main,other`), every n-th case from the k-th; a part resumes.
`cmp.py MAIN OTHER DIR...` names the certificates lost and gained and what did not end.

| part | cases | list |
|---|---|---|
| p0 | 45 | the earlier blockers by name, the tubes at 1e-5 to 1e-7, the lofts |
| p1 | 450 | single variables that certified on main at eps/16 |
| p2 | 110 | the same at 1e-4 |
| p3, p4 | 614, 998 | the rest of both lists |
| p5 | 54 at two widths | the drawn pairs |

On main `97ff94cf10c` p0 certifies 42 of its 45; `tube_arc#v0` and `#v1` and `tube_ring#v0` refuse at 1e-5.
Paths in the scripts are this box's.

## A box on one side of the nominal (`zz_member::zz_side`)

The sweeps centre every box on the nominal, so a document designed in exact
contact is only tried across the contact. `zz_side` moves the case's one boxed
variable off its nominal, to each side, and boxes it from `ZZ_LO` to `ZZ_HI`
(metres or radians from the nominal). It prints one `SIDE` row per side and per
leaf budget of `ZZ_N`, and for a refusal the first refused leaf and what its
evaluation leaves open.

Setup: copy `h/zz_*.rs` into `crates/editor-core/tests/`, `h/all.rs` over
`tests/all.rs`, and apply `h/vis/*.diff` (`install.sh` does this; its paths are
those of the box it was written on). Build the release test binary `all` of
`editor-core`. Then, from `crates/editor-core`:

    ZZ_SET=wide ZZ_W=1e-4 ZZ_LO=1e-1 ZZ_HI=1.001e-1 ZZ_N=1 \
    ZZ_CASE='kitchen_sink#v36~1e-4' RUST_MIN_STACK=8388608 \
    CAD_TOLERANCE_EPS=1e-9 <binary> zz_member::zz_side --exact --nocapture

At d18d4f261f both sides certify in one leaf; at f8750f13a4 `above` is refused.
The same with `ZZ_LO=1e-6 ZZ_HI=1e-4` and `kitchen_sink#v34` or `#v35`.

`off.py` runs this over a list of cases on two trees; `alone.py` times a list
with one process at a time.
