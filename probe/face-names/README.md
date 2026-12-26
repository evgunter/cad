# What a document names the faces of (never merged)

A document of prisms along one axis, folded by two-member unions and then cut
by a slab, driven through editor-core at `f64`, default ε. Each face at the
height `zface` is told with its corners and its name.

- `python3 names_docs.py > /dev/null` writes `names.docs`: `wlong/11609`, `/1405`, `/2119` and
  `wlong/12181` (wedges about the line y = 2, z = 1), and the two-triangle
  document in 54 poses and orders. `inset_docs.py` writes `inset.docs`: the six
  `plate ∩ lump` of `inset/32`, `/44` and `/55` whose holdings are unread.
- `cargo run < names.docs > out` (the crate is its own workspace; it uses the
  crates of this checkout), and `python3 compare.py out names.docs`: a face is `WRONG`
  where its name holds an operand prism whose side at z = 1 it overlaps in no
  area. The other way about is no fault: where one prism is above z = 1 and
  another below, the union dissolved the side between them.
- `python3 zzc.py` in a checkout's root plants the record dump in
  `crates/topo/src/boolean/ops.rs` and `holdings.rs`. With `ZZC=1`, each
  parting of a merged face says how much of its line lay along a border that
  the merge dissolved, and which operand faces the two sides meet in area
  (`+`, `-`, `?` unread, `*` the one the records say). Untested as it stands
  for the border: the edges' ends are read from the vertices since the last
  run. The area reading ran as it is.
- `two_triangles.rs` is an example for `crates/sweep/examples`: the kernel's
  holdings of the two-triangle document, without editor-core.
- `main-wrong.docs`: three documents that main at 534930f8b2 names wrongly
  (`cargo run < main-wrong.docs > out; python3 compare.py out main-wrong.docs`),
  the only three of the wedge documents 0 to 2100. `scan.py` writes such a
  range from the generator's own print (`REVIEW_SHOW=1`, `hunt5`'s `wlong`).
