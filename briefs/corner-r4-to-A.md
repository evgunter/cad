# Corner fork, round 4, designer A

You are designer A. Keep the labels A and B, and name no model. Round 3 ended in agreement, and the state you both signed is with Ev as `[ev]` PR 9588: read its body and diff (`gh api repos/evgunter/cad/pulls/9588 --jq .body`; branch `oneround/ev-corner-readings`). I asked Ev to hold while you weigh what follows, because a body has turned up against that state.

## What was found

An implementer is building the agreed state: unit `the-injective-chart-reads-an-enclosure-against-a-cells-side-three-ways`, branch `oneround/corner-readings-wip` at `069093baf`. It took the starting point you both saw, with every `chart_slack`, `few_ulps` and `inward` the item names removed. Measuring the eight bodies at the default ε, it found one body that main embeds and the branch refuses:

- **The body:** `sweep`'s row `self_intersection_proves_injectivity::a_cut_rod_and_a_right_angle_stub_are_embedded_in_every_pose`, the union, in the pose "mirrored", at `f64`. Main pins it embedded (slow set). On the branch it is refused on the pair budget (65,536 pairs; faces 5v1 and 8v3).
- **The lane's probe in `sheets`, as it reports it** (a claim, not a finding):
  - The face's extent on u is the exact span [π, 6.283185307179588]. Both ends are points at `f64`. The stored high end, the vertex on the rod's seam, lies about 1.5e-15 past 2π (`TAU` is 6.283185307179586).
  - The cell is the canonical window (0, 6.283185307179587).
  - Copy k = −1 is [−π, 1.5e-15]. Its reach is (−π, 8.9e-16), so it certainly runs into the cell. Copy k = 0 is [π, 6.283185307179588], which meets the cell too.
  - Two copies give `Local(None)`, and the cell splits. The sub-cells near u = 0 then hold a strip of the face about 1.5e-15 wide, with its edge (the seam line moved a turn) running inside them. Splitting never resolves that strip, so the pair splits until the budget runs out.
  - Main's `chart_slack` (a few ulps of a turn, about 1.4e-14) read copy −1 as missing the cell. That is the concession main's `chart_slack` doc names: "a cell at its end holds a sliver of the next copy that is the window's start read again".
- **The lane's reading:** this is natural geometry, an `f64` vertex stored a rounding past 2π. Under the agreed rule, an `f64` point end concedes nothing. It also answers "no" to "do ulp-wide cells always certify": this sliver does not.
- The lane is finishing the rest of the measurement (1e-6, the least ε, the rest of class 2, the sweep sets) and will report a full tally of refusals of this kind. I will forward it when it arrives.

## What I ask

1. **What is this body evidence of?** Check the lane's account against the tree and the branch if you need to. Where does the 1.5e-15 come from, and is the face's chart image really past the seam, or only its stored end?
2. **What should the injective chart read here, as a final state?** Does the state you agreed stand as written, stand with a change, or give way? If the bullet for "Float rounding" changes, give the new text, principle first, with each detail marked as today's means. Say whether the change is to the rule or only to how the build applies it.
3. **What refuses under your answer** that main builds, and is any of it geometry someone is likely to write naturally? That is Ev's standing condition (PR 8299).

Reply by message, under the same two headings as before ("For Ev" and "For the orchestrator"), within 150 lines. You may measure on the lane's branch (read only: push nothing to it). Use your own target directory and private scratch, and say what you ran and where.
