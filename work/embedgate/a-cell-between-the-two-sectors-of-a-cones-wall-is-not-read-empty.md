---
id: a-cell-between-the-two-sectors-of-a-cones-wall-is-not-read-empty
kind: issue
title: A cell in the gap between the two sectors of a cone's wall is halved to the last level, not read empty
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [the-departure-arm-refuses-valid-bodies-at-the-merged-gate, cone-nappe-is-decided-in-five-places]
---

Found by HONEONE's `honeone/one-nappe`, whose turn of a revolved cone's axis moved which of these bodies are certified. A refusal, and no wrong answer. Cause found by that PR's review, and confirmed by the experiment below.

The body is the union of a cone's wedge (radius and height 1, revolved about `y` through `θ`) and the box `[−0.3, 0] × [0.95, 1.2] × [−0.3, 0.3]` at its tip (`crates/sweep/tests/a_cone_apex_on_a_plane_through_it.rs`, `a_wedge_cut_along_two_rulings_through_its_apex_refuses_two_apex_vertices`), and the same turned over in height. The box takes the middle of the wall's azimuths off its tip, so near the apex the wall is two sectors with a gap between them.

**The cause.** `present_chart` (`crates/topo/src/injective.rs`) reads a cell empty (`vacuous`) only where no line reaches it with the cell on its face side (`inside`). A cell in the gap is outside the two rulings that bound it, and on the face side of the *far* ruling of each sector, which also runs down to the apex. So `inside` is true, `vacuous` is never asked, and the empty cell is presented as if the wall were in it. Beside the apex it meets the box's face, and it is halved until the levels run out. A cell that refuses in the `θ = 5.5` body is `u ∈ [π/2, π/2 + 5·10⁻⁵]`, `v ∈ [0, 9·10⁻⁶]`: outside the rulings at `π/2` and `3π/2`, on the face side of those at the wedge's two ends.

**The experiment** (not a proposed fix): `vacuous` asked of such a cell whatever `inside` says. All sixteen bodies below are then embedded. What it needs is a proof: `vacuous` argues from there being no line with the cell on its face side but at an edge's end, and here there is one, past the ruling that the cell is behind. `Behind`, which asks what may stand between the cell and that ruling, may already be the whole argument.

`clearance::embedded` at 1e-9. *Refused* is `Uncertified` at `CertificateArm::Departure`, 40 levels spent:

| `θ`, tip | order of the union | before the turn (`a40d4481c5`) | after it |
|---|---|---|---|
| 5, 5.5 and 6, up | wedge, box | embedded | refused |
| 5, 5.5 and 6, up | box, wedge | refused | refused |
| 4, up | wedge, box | embedded | embedded |
| 4, up | box, wedge | refused | embedded |
| all four, down | either | refused | refused |

**The turn is not the cause, and the certificates it lost were luck.** The review restated the wall's cone with its seam at nine angles on either half. Before the turn, what is embedded for `θ` of 5, 5.5 and 6 is embedded only where the seam lies in the box's own planes, at 0 or `π`: the halvings then fall on the gap's rulings.

**What would close it:** the bodies at each `θ`, either way up and in either order, read embedded, and the test asks for that.

## Not traced: a sliver in one pose

`self_intersection_proves_injectivity`'s `a_cone_cut_a_millionth_and_a_hundred_thousandth_past_a_graze_is_embedded` cuts a cone, its tip up, `10⁻⁶` past a graze. Before the turn it is embedded in every pose. After it the mirrored pose alone spends the 65,536-pair budget between the wall and the plane, on the unit cone (33,518 cells discharged) and on the one off the grid (32,338), at 1e-9. The other poses and the `10⁻⁵` cut stay embedded. That wall is one sector, so the cause above need not be this one's. The test pins the refusal until this row closes.
