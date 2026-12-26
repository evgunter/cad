# Review: PR 11362, check 6 reads a face through both poles by its surface cycles

Tier: **single, full**. It mends a P0 (sound bodies refused since PR 11204) by reading more
sides, so an error the other way passes a turned face in silence.

- Branch `scalar/an-edge-on-both-sides-bounds-nothing`; the frozen head and its base are in your
  prompt. The PR body was written before main was merged in: its "Not run" list is old, and the
  lane is running that list beside you.
- Row: `work/scalar/a-ball-drilled-through-its-seam-less-a-wedge-over-both-poles-refuses-since-check-6-reads-its-side.md`.
  Brief: `finish-an-edge-on-both-sides-bounds-nothing.md`.
- Code: `PolePasses`, `at_poles`, `face_side`, `chart_side` in `crates/topo/src/spline_trim.rs`, `Lift::winding`
  in `pcurves/lift.rs`, `surface_boundary.rs`, `NoSide::of` in `validate.rs`.

## Claims to falsify

1. **No turned face passes check 6 that the merge base refuses**, on a ball, lemon, apple or cone. Turn the bit
   of every face that the PR newly reads, over generated poses, and compare with an independent side
   (a point known to be in the material). The body says that some turned faces pass before and here
   alike, and does not classify them: do so. Which are lunes that encode no side, and which are a hole?
2. **The counts tell the bit wherever the PR says so.** Derive it by hand: what the passes at each pole
   and the winding say under either bit, with several holes, a pole inside the face, struts at both poles, a strut
   that joins two holes, and a tree of edges that the face has on both sides.
3. **An edge that a face has on both sides bounds nothing**, for each reader that now relies on it. When may such an
   edge be used twice the *same* way round, or carry a pole or a period that the count needs?
4. **`Lift::winding` is right for each caller**, where joints of a left-out edge are kept in the sum.
   Look for a caller that relied on the old sum.
5. **What builds before PR 11204 builds here**, with its volume, but for the one disclosed shape. Is that
   shape one, or one of a class? Scenes of your own, and no copy of the lane's.
6. **No tolerance decision is hidden**: a corner in band of a pole, or an edge that passes a pole nearby,
   is undecided and is not counted as nought.
7. The spheroid, which main added: counted as a sphere is and then refused by its kind. No reader takes it further.
8. `NoSide::BothPoles` is given exactly to the faces that encode no side.

Mutants of your own: one pole's count dropped; the seam pieces counted; a pole inside the face ignored; the
winding without the joints. Also the style lane, PR body included.
