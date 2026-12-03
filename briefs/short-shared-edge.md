# EMBEDCORNER: short-shared-edge (implementer brief)

- **Branch:** `embedcorner/short-shared-edge`, from `origin/main` at `a7fbf066a3` or later.
  PR 8062 (short-other-edge, the `far_end` admission) is on main.
- **Common terms:** `briefs/wave2-common.md` is binding. Its base clause is superseded by
  this branch point.
- **Review tier: dual (two Opus).** A corner reading is extended to admit the read edge's
  own far end and a second corner there. That is the shape of admission whose guards
  reviews keep finding unpinned: PR 8062's dual review and both of its deltas each found
  one.

**Unit:** `work/embedcorner/a-short-shared-edge-between-two-corners-is-read-by-no-corner-reading.md`
(P0, M).
- Its "What a fix needs" is the sketch: a straight read edge `E` from `V1` to `V2`, with
  `O1`/`O2` each read leaving into `E`'s face side and staying there within `R`
  (`leaves_line` from each end).
- The row names the mixed kinds a pair needs:
  - a line–line corner at one end, which `leaves_line` does not read;
  - an ellipse at the other end of a coordinate-line corner.
- Say which of the row's witnesses the reading carries. Where it does not carry one,
  refuse with a named reason or file it.
- A curved read edge is out of scope (the run stops at both ends). Leave a filed row if
  the trace shows it is owed.

**Witnesses** (the row's Evidence):
- `mesh winding_rows::a_band_narrower_than_its_clearance_meshes_within_its_certificate`
  (cylinders `6v3` × `7v1`);
- `reach_split_gate_window::a_cut_clear_of_the_faces_window_splits` (plane `1v1` ×
  cylinder `8v3`, plane `2v1` × cylinder `10v3`, plane `3v1` × plane `8v3`).

The harness is on `origin/embedcorner/short-other-edge-measure`. Port what you need into
`embedcorner/short-shared-edge-measure`.

**Guards to pin.** Pin these explicitly, each with a mutant and a red row:
- each `leaves_line` from both ends;
- the strictness of each wall test at the line (see the sibling lane below);
- every new vertex admitted into reach;
- `far_end`'s `None` refusing.

**Sibling lane, live on `injective.rs` at the same time:** `embedcorner/wall-strict`.
- It makes the coordinate-line corner's wall check strict at the line wherever the cell
  stops: the P1 row `a-wall-crossing-a-line-at-a-cell-side-the-line-bounds-is-read-by-wall-within`.
- Your reading must not rest on `wall_within`'s relaxed side rule. Where you test walls
  against the line, use the strict reading (the plane corner's `wall_told` shape), or
  state why the relaxed rule is sound for your case.
- Whichever of you lands second merges main.

**Main's known reds** are not yours. Show each on main and carry on:
- the cone-legs row (`work/green/`);
- `recourse_roster`;
- `offer_rows::every_offered_tolerance_passes_just_below_it`;
- `square_search::the_square_wall_arm_agrees_with_the_traced_section` (fuzz-seeded,
  intermittent).
