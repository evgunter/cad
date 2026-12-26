# Finish PR 11362 (P0): a drilled ball less a wedge builds again

Branch `scalar/an-edge-on-both-sides-bounds-nothing`, head `e5496689414`. Row
`work/scalar/a-ball-drilled-through-its-seam-less-a-wedge-over-both-poles-refuses-since-check-6-reads-its-side.md`.

1. Merge main. Two conflicts: `NoSide::of` in `crates/topo/src/validate.rs`, where
   **main added `Surface::Spheroid`** to the arms that you replace, and the row,
   which main gave a reading (keep it). A spheroid has two poles as a sphere has:
   the surface cycles, `PolePasses` and `one_each` owe it the same answer. Give it
   rows of its own: the drilled spheroid less a wedge over both poles, and a lune
   with a hole tied to either pole, as built and turned.
2. Push the merged head and tell the orchestrator: the review starts there.
3. Then what was not run: the rest of `topo` and `sweep`, fast; the slow rows of the
   files touched; the interval lane; ε 1e-6 and 1.37e-12 for the new rows;
   workspace clippy; the gates; the doc gate.
4. The count that is owed: bare main against the parent of PR 11204
   (`3feec25154`), so that we know how many sound bodies PR 11204 refuses.
   Commit the harness as a slow row if it is short, or else to `scalar/` as a
   probe branch.
5. Add a line for PR 11204 under "Later escapes, single reviews" in
   `docs/OPUS-FIRST-LOG.md`, in the form of its neighbours.

The shape that still refuses has its P1 row on the branch, and is not yours.
