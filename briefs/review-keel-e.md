# Review brief: PR 9461, keel E (embedchart/keel-e)

Frozen head: ab13e94f7a8b3f7926816a65cc6e74bcc854bd8a (gate ok). Read the PR body AND all its comments.
The lane's brief: briefs/land-keel-e.md. Ratification: PR 9439 (merged 9f22624796). Read its DESIGN.md sentence ("Order zero is among the lower orders", in "A side, and the order it is read at") and Ev's comment on 9439. Designer notes: origin/embedchart/design-keel-1:notes/design-keel-1.md and -2.

## The change, as the lane reports it
- sign_on's Zero::Point arm reads a corner at a listed vertex by ψ at p.corner over |∇ψ|, decided within ε (is_zero → decide, which asks is_certified).
- It is one gate for first_order, the one-shared-vertex arm, notch_apart, and edge planes listing their ends.
- on_both_carriers and its few_ulps bound are retired, and the conic-end concession is folded in.
- The graph separator (no closed-form ψ) still reads its listed vertex by membership, a concession the module docs state.

Door counts, E/R/Crosses:
- sweep: 195/34/4 → 227/2/4;
- pin: 12/3/0 → 27/0/0;
- fat bar: 253/12/0, unchanged;
- keel + witnesses: unchanged.
On the gate tree, the keel builds every pose.
The census is re-pinned at (423, 176). One leg was flipped in a_straight_corner_sharing_one_edge_is_parted_in_every_pose ("parallel rims a mm apart").

## Reviewer A: soundness
1. Is the band read at p.corner over |∇ψ| a sound reading of the DESIGN sentence?
   - Does it concede only what the lower-orders clause bounds: a crossing ≤ ε deep beside V, reached as the sliver argument says, and points farther off still read?
   - Try to build a certified crossing: a corner within ε of the plane whose face really crosses beyond the conceded sliver.
2. Every caller of Zero::Point and every path that tags a piece certified through a vertex. Does each go through the new arm? Does any old membership path survive besides the graph separator? Is the graph concession sound and stated?
3. The 32 asks R→E in the sweep. Spot-check that several are truly apart: tessellate or use an independent oracle, as review A did on PR 9443.
4. The flipped leg (parallel rims a mm apart): is the new verdict right? Main parted it only by membership, with the corner 1 mm off V.
5. Re-run the mutants: band→rounding width, ψ at V's stored point, |∇ψ| dropped, is_certified dropped. Look for a surviving one.
6. The far rows refuse at the Boolean (Coincidence(VertexOnFace)), so they never reach the door. Is there any row where a vertex past ε reaches the new arm and is refused there? If not, is one buildable?

## Reviewer B: contract
1. The code docs cite the DESIGN clause and state the reading in the present tense. Run a doc sweep for any surviving mention of on_both_carriers, few_ulps membership at V, "a rounding", or "bare-rounding" at the retired site.
2. The census: (423, 176), with a correct roster note. The 6 reads for PR 9458's interim are gone with the function.
3. The pin flips (the 3 sweep bodies, the 15 extra pin asks) match the ruling's scope, and nothing beyond it moved.
4. EMBEDSMOOTH's row work/embedsmooth/the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier.md. Read it, then state exactly which of its defects E closes, with evidence, and which remain (Zero::Through, collapsed side). Do not edit it.
5. The tracker: our straight-rounding row closes with pr:, design: true cleared, and a log line. Territory notes: nextest.toml, the census test and the sweep test, which belong to other programs. Are those edits minimal and acceptable?
6. The PR body's "Merge after PR 9439" is now satisfied, since 9439 is merged.

Report APPROVE / APPROVE-WITH-FIXES / BLOCK via send_message to "@parent", with file:line and DEMONSTRATED vs BY-INSPECTION. Use measurement branches only; never merge.
