# NEVER MERGE: the certification sweep's harness

- **Deletion tree:** this branch (the deletion at `700b45667e`, the harness of
  `boxfinish/probe-delete2-harness` at `69d488e368`, and one commit).
- **Main tree:** `070c2daef1` with `probe/sweep/main-tree.patch` applied.
- **Build,** in each: `cargo test --no-run -p editor-core --test all`, debug info off.
- **Lists:** `ZZ_SET=every` is the narrow list with every variable singly;
  `ZZ_SET=wide` too takes every variable, and `ZZ_W=1e-5,1e-6` replaces its widths.
- **Run,** from `crates/editor-core`: `ZZ_CASE=<index or name> RUST_MIN_STACK=8388608
  <binary> zz_sweep::zz_case --exact --nocapture`. `ZZ_SET=wide` picks the
  list at real widths, `ZZ_LEAVES` the leaf budget (8). `sweep.py` runs a
  range on both trees and writes a file a result.
- `zz_list` prints the indices; `zz_vars` prints each case's document hash
  and its boxed variables, to check that two trees drive one document.

A process builds only the case it drives. Before, each built all 197 first
(about 55 s of a 240 s cap here, three at a time).

`narrow-cases.txt` and `wide-cases.txt` are the two lists. In the wide list
`NAME~w` boxes each variable at `w` of its own value; a variable at zero takes
`w` of the smallest nonzero value of its dimension in the document, or `w`
itself where there is none.

`zz_member::zz_member` (main's tree only) builds the members of a wide case's
box at `f64` and compares each with the nominal: every node's record, the
product gather's finish record and the checks' findings. `ZZ_AT=-0.37,0.37`
picks the members as fractions of the half-width; `ZZ_LONG=1` takes ±1e-9 to
±1e-4 and prints which node reads the variable.

## Results

`results/*.txt.gz`: each run's `END`, `ROW`, `NODE` and `ESC` lines. A
result's suffix names its tree: `main` 070c2daef1; `del` the deletion at
700b45667e; `all` the first integration tree (be7278878a, less its trace
hook); `all2` 70c95e0467; `all3` ea5daeaf7e; `a4` 89209c9a78.

- `r0`, `p1`: the narrow sweep, 0 to 119 (the deletion's lane) and 120 to 196.
- `scr`, `scr16`: the screen at 1e-4, main and deletion, 1 and 16 leaves.
  `a4`, `f4`, `h4`: the same on the integration trees, with `kitchen_sink`.
- `lad`, `lad16`, `a1`, `g1`, `h1`: 1e-5 to 1e-7.
- `e1`, `g2`, `f1`: every single variable at eps/16. `e0`, `g0`: the lofts
  and the cases the deletion alone lost.
- `rows1`, `w1`, `ctl`: rows at their own widths, the studies, the controls.
- `t1`-`t3`, `u1`-`u3`: timings, one process at a time.
- `members`, `say`: a certified box's members at `f64`, and the checks' report.

`final.sh TREE MAIN` is the run on the final tree, in order; it resumes.
`certs-narrow.txt` and `certs-1e-4.txt` are the variables main certifies.

`typed/main-9fbff93e17.patch` is the harness on a main with typed decision
names (`topo::SolidPointRead::OnPlane` for `bool_point_in_solid_plane`):
`Evaluation::stand` for `result`. The parsers read both spellings.
`final.sh` first screens the tree's own main over every variable
(`e1.txt`, `screen.txt`, `kitchen_sink`'s 37), since main certifies more than
the lists of 070c2daef1 say.
