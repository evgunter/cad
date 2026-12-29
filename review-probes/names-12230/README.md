# Review of PR 12230 at `9060ef8a758`, against its merge base `283463bc667`

- `zn.rs` goes to `crates/editor-core/tests/`, with a `[[test]]` entry (`name =
  "zn"`, `path = "tests/zn.rs"`, `harness = false`). It builds documents from
  `PROBE_FILE` and prints every name with where it stands.
- `zn_gen.py pairs|touch|many|least|tori|edit`, `plain 150`: the scenes.
  `least` is two equal rods and a block, in every order.
- `zn_cmp.py <dir> <set>`: the PR against main, name by name, and one member
  order against another. `zn_edit.py`: does a name jump to the other point.
  `zn_mc.py`: volumes against a count of points, and ties at one place.
- `trial.patch`: a fallback to the seams where a touching edge crosses several
  faces. `main_defects.txt`: `plain22Ucab` panics and `plain42Uabc` refuses as a
  kernel defect, both on main.
