# Trace (then fix, or design): a plane face pinched at a vertex, four walls there (P1, cost H)

Row: `work/embedchart/a-planes-four-walls-at-one-vertex-are-read-by-no-presentation.md`. Read it whole, and the rows it refs.
Discipline: `briefs/trace-then-fix-common.md`. Report Step 1 before anything else.

## Step 1 — trace on main as it stands

Main now carries PRs 8667, 8681 (the torus notch, a two-piece `Pair`), 8716, 8720 and 8731 if merged.

1. **Re-run the witnesses:** `sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op` (18 refused of 180 at filing), and the Interval refusal of `a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold`. Report how many still refuse, and at which exit.
2. **Trace one refused ask to the cell.** Confirm the row's reading from geometry: four walls at V, two sectors of the face on both sides of each shared curve, and `beside_curve`'s unread corner, `Structural`. Or refute it.
3. **The proposed reading** presents the cell as a `Pair`, the rectangle on each side of the shared curve, each piece with the curve as its zero.
   - PR 8681 added the two-piece `Pair` for the torus notch, with a cover argument and `notch_apart` parting each piece. Can this case reuse that machinery: `pieces_parted`, the per-piece alone path, and `Presentation::Pair`?
   - Or does "the face no longer on one side of its zero" break a promise other readers rely on? Name every reader of a curved `Zero::Curve` that assumes the face is on one side.
4. **Decide whether this is a design fork.**
   - If presenting a curved zero with the face on both sides is a new contract that other programs' arms read (EMBED's departure, EMBEDCORNER's quadrant, EMBEDSMOOTH's separators), stop after Step 1. Report the fork with the options, and I will run designers.
   - If it is a local reading inside EMBEDCHART's ground with a contained argument, like the notch, say so and propose Step 2.

Standing rulings: no new concessions without Ev, and the touch is one-way.

Branch `embedchart/plane-four-walls`. Report Step 1 via send_message to "@parent" and wait for a go before Step 2. Do not merge.
