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
