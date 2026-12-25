# An unread pair set aside by the carry, and a planted lost landing

Not built by the workspace, and not on main. `records::landings` sets a pair
aside that the confirm cannot read, where the census asks for a touch there
itself, and refuses only where the record ends with no landing. An edge that
lies on a plane over a run alone is read for no side.

`drop.py TREE` plants the fault: `RV_DROP=n` reads each record's `n`th true
landing as unread, and `RV_DROP_LOG` names a file for what the next finish on
that thread said. `scene.rs` goes in `crates/topo/src/boolean/` as a module of
`reduce.rs`, and reads its scenes from `RV_SCENE` (`sc4.txt`, `sc5.txt`,
`sc6.txt`).

Over those scenes and a fourth file of random ones, at ε 1e-9:

- 354 of the 354 orders of the three files build, at ε 1e-6, 1e-9 and 1.37e-12,
  with the volumes of `e3f2b0808`.
- With the first landing lost: 538 records with one landing refuse `Unread`; 8
  results finish without a word, each a straight edge in a planar face, whose
  bounds were recorded.
- With the second lost: 16, each a vertex on an edge that another row lands on
  too.

The fault has not run over the crate's own rows, and neither has the new row in
`records.rs`.
