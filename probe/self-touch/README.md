# Drawn documents at a face that touches itself (never merged)

The counts of PR 11877 and of the tracker rows about it. A crate outside the
workspace, over the public API of the tree that it stands in: put this
directory into a checkout of the tree to measure, copy that tree's
`Cargo.lock` in, and build with `cargo build --bins`.

- `subst_hunt six 0 4000`: 3,782 documents of boxes and wedges, 194 of them with
  such a face (`SELF`). `cmp6.py old new` compares two trees' output.
- `hunt <cone|shear|pair|three|twice|spin> 0 300` and
  `curved <horn|along|horns|through|thrice|layer|wall|wall2> 0 400` (the first three to 1500) (review A's families):
  sort the output into `<tag>-<family>.txt`, and `cmpA.py <old tag> <new tag>
  <family>..` compares.
- `boxes`: review A's boxes of poses against their members.
- `mut.py`, `dump.py`: the mutants (`PINCH_MUTANT`) and a trace of the pairs (`RUNDUMP`) that the rows and `spin2.py` were run with; both edit the tree in place, by path.
- `spin2.py`: the crossings recorded at the point against those of the two solids.
- `CLS=1` before `subst_hunt six`, `hunt` or `curved`: each edge that the
  reduction classes, with where the other solid holds it.
- `pieces <family> <seed>..` writes documents for `editor_names.rs`, a test of
  `editor-core` that prints every name of each (`PIECES=<file>`); `seeds.txt`
  holds those with an edge read inside for outside, or the other way.

## Added 2027-01-02

- `bin/curved.rs`, families `rod`, `ruled`, `fan3`, `near`, `axis` and `plain` (`src/round.rs`): round partners at the point, three corners at one point, an edge a few ε off a drawn divider, and a prism's corner on a ball's seam with nothing touching itself. An answer with no reference volume prints `unheld`, and never counts as right. `CLS=1` prints each edge's class beside where the solid holds a point just along it.
- `switches.patch`: the environment switches that the counts of PR 11904 were taken with (`HELD_OFF`, `HORN_OFF`, `LATER_OFF`, `ACROSS_OFF`, `COND_OFF`, and the two tallies), against bdeab4854c6b3ebfab84e50b057e097cdbc3dc0f.
- `editor/seam_probe.rs`: a block's corner on a ball's seam through the editor, for `crates/editor-core/tests/`.
