Item 1, tube 0.001, the end's gap from 1e-6 to 0.9 of a step, both sides, δ 1e9 and 1 (δ 1 gives the same as 1e9 in every cell). Main, State 2 (1/16, K 1024, corrected clause), State 3 corrected. Measured.

End INSIDE the division point:
| fraction of step | main | State 2 | State 3 |
|---|---|---|---|
| 1e-6 to 1e-3 | ok 108 | ok 108 (dropped) | ok 116 (merged or laid, nothing under 1e3) |
| 1e-2, 0.0127, 0.03, 0.05, 0.06, 0.0625 | ok 108 | ok 108 (dropped) | REFUSES FoldedTriangle on 8v1, 32 rounds |
| 0.065, 0.07, 0.08, 0.1 to 0.3 | ok 108 | ok 140 (laid), no round | ok 140, no round |
| 0.5, 0.9 | REFUSES FoldedTriangle on 5v1, 18 rounds | ok 140 | ok 140 |

End PAST the division point: State 2 and State 3 mesh every cell (108) with no round. Main meshes every cell (108, then 92 and 76 at 0.3–0.9) with no round.

So, at tube 0.001:
- 1/16 is a CURE here, not a moved window. State 2 never refuses and never takes a round over the whole range.
- State 3's refusal window ends exactly between 0.0625 and 0.065 of a step: it refuses at 0.0625 and is clean at 0.065.
- Measured, not explained: the window's upper edge coincides with BOUNDARY_CLEARANCE (1/16). Inferred: past 1/16 the lattice and clearance build different triangles beside the end. Not traced.
- At tube 0.01 (earlier report) the fold persists a little past 1/16 (0.076 step, 1 round, no refusal). So "cure" holds at 0.001 and 0.003, and at 0.01 there is a one-round sliver above the threshold.
- New: MAIN itself refuses this body when the end is 0.5 and 0.9 of a step inside (FoldedTriangle on 5v1 after 18 rounds, δ 1e9 and 1). Both states mesh those cells. That is a main fold the division fixes; unchecked beyond these two cells.

Not yet run: tube 0.0003 and ×100 at the 1e-2 rad gap (item 2's remainder).
Item 2's remainder: the 1e-2 rad gap (0.0127 step) with the end inside, δ 1e9. Measured.
- Tube 0.0003 (ring 1): main meshes (108); State 3 corrected REFUSES (FoldedTriangle on 8v1, 32 rounds); State 2 meshes (108). End past: all three mesh.
- Tube 0.001 at ×100 (ring 100, tube 0.1): main meshes; State 3 REFUSES with the same fold, scaled ×100 (short side 26.7, height 20.0); State 2 meshes. So the window is a property of the shape (tube/ring and angle), not of scale. End past: all mesh.
- Across tubes at this gap, State 3: tube 0.01 ok, 0.003 takes 7 rounds, 0.001 refuses, 0.0003 refuses. State 2 meshes all of them, and main meshes all of them.
- For the tubes that refuse, the least fraction at which State 3 meshes again (from the dense sweep, tube 0.001): 0.065 of a step. At tube 0.003 it is clean by 0.076 (6e-2 rad); no point between was run. Tube 0.0003: not swept beyond this gap.
