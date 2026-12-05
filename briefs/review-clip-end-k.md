# EMBEDCHART — review: clip-end-k (an end at a corner is the lift's meet)

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8328, branch `embedchart/clip-end-k`.
- **Frozen head**: `265af9fcd` (main e375bda8e merged in).
- **Briefs**: `briefs/fix-clip-end-k.md` (implementer); `briefs/design-clip-end.md` (design).
- **Rows**: the clip-end P1 `a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it` (closed in the PR), plus everything the PR files or closes. Its body lists them.
- **Measurement branch**: `embedchart/clip-end-k-measure` (PROBE_ENDS/DECK/DEP/VAC, CLIPK_EVAL mutant).
- **Probe branches**: `embedchart/clip-end-k-review-<A|B>`.
- **Review tier: dual.** The other reviewer works independently.

## The change, as reported

- **One definition of a coordinate line**: `geom_brep::Pcurve::coordinate_line`. It is either an iso image's stored line, or a Harmonic with one channel constant by structure and the other linear.
  - `LiftedRow::held_line` reads it, and through it `Lift::corner`, `runs`, `stored_corners` and `joint_point`.
  - `clearance::iso_of` reads it too, on the row crossed to Interval.
- **`clearance::image_ends`**: `boundary_of`'s image ends are the lift's joint and exit points. So at a corner of two coordinate lines, an end is the other line's held value, not the map's evaluation.
- **Soundness, as argued**: the meet is the corner by structure, and `run_on` already reads it that way for the cover. There is no new ε.
- **Tie**: `Lift::corner` reads the stored value moved once by its deck, and wrap moves it a second time, shared with the touch. This is pinned by `injective::corner_reach_rows`.
- **Moved**: pinned refusal → Embedded for the rods ×2 mirrored, the node's last leg, and the wedge turned. Nothing moved from Crosses. The tour walk is byte-identical, 82/85.
- **Regression: the wedge ×1.1 at Interval goes Embedded → refusal** (1v11 × 7v7 across 20v1). It is pinned at its exit, and filed as P1 `a-cylinder-windows-strip-past-its-rim-is-covered-by-no-edge-once-its-rulings-end-at-their-corners`.
  - The implementer's account: main certified the hole cell only because the window's v rounding and the ruling map's rounding agreed (both −5.77e-15). As the corner, the ruling starts at exactly 0, and the strip below the rim is covered by no edge.
- **Mutants**: CLIPK_EVAL (ends by map) is red on the moved rows; dropping `zero(l)` from coordinate_line is red; the tie row is its own one-ulp mutant.
- **CI**: gate red only on the known main-red `a_flush_union_at_the_session_boxs_wall_holds` (1e-12), which is selected because the diff edits that file.
  - Locally, `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose` fails identically under CLIPK_EVAL. The implementer calls it a "possible main red, not confirmed".

## Claims to falsify

1. **K is sound: reading an end at a corner as the other line's held value never claims a reach the map does not have.**
   - Find a corner where `coordinate_line` says "held by structure" but the edge does not actually end on the other line.
     - Harmonic channels: is "constant by structure" decided, and is "the other linear" decided?
     - Seam halves, deck-moved copies, a corner whose two lines are the same axis.
   - Is the corner's held value an enclosure of the true meet, at both scalars?
2. **The wedge ×1.1 regression is honest, and right to land.**
   - Verify the account. Did main's certification of that cell really rest on two roundings agreeing (a lucky, not argued, cover)? Or is K now under-reading a cover that main argued for?
   - If main's certificate was unsound or unargued, landing K with the pin is right. If main's was argued, K has lost a sound certificate, and that is a finding.
   - Say which, with evidence.
3. **The tie is one interval against one bound.** Check `corner_reach_rows`: does the one-ulp flip really flip both the touch and the reach together? Find a placement (turned copy, deck move) where the touch and the reach read different intervals.
4. **The sweep is complete.** Readers of an image end read via eval or entry/exit on a lifted row: check the list (quad_lane, spline_trim, spline_known, chart_region, replace_face, mesh walk) for any that certifies and still reads the map.
5. **`band_planar_oblique_fillet`'s local failure** is not this unit's. Run it on main at the same profile if feasible, or argue from CLIPK_EVAL.
6. **Mutants and rows pin real behaviour.** Re-run at least CLIPK_EVAL on one moved row, and the coordinate_line `zero(l)` mutant.
7. **Style and contract text**: the usual review-common items. Also: `Use::image` now carries corner ends to every injective reader (shared with EMBED/EMBEDCORNER/EMBEDSMOOTH), and `clearance.rs` is EMBEDWALK's. Flag any doc that still says an image end is the map's.
