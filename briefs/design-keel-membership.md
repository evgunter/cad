# EMBEDCHART: design problem: is a vertex a rounding off a carrier on it? (the keel's turned pose)

**You are a designer.** Read `docs/prompts/designer.md` in full first. It binds you, including its report format (`## For Ev`, `## For the orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md`: certification, intervals, tolerances and concessions, and the module's list of conceded slack;
- `work/embedchart/program.md`;
- the row `work/embedchart/a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces.md` whole, especially "What is left";
- `work/embed/few-ulps-is-taken-at-several-scales-across-injectives-readings.md`;
- `work/embedsmooth/the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier.md`;
- `crates/topo/src/injective.rs`: `parted_at_its_vertex`, `on_both_carriers` (its width bound), `few_ulps` and every place it is taken, and the rows `a_shared_vertex_is_decided_on_a_carrier_only_as_a_rounding` and `a_straight_corner_sharing_one_edge_is_parted_in_every_pose`.

Read the tree at main `11e9d78c4f2d3a2e87324134ff4815c82ab04d44` (PR 9408 merged).

## What needs deciding
PR 9408 parts a piece at a shared vertex V from the partner re-presented against {V} by a plane through V. That is sound only where V lies on both faces' carriers, so `on_both_carriers` admits V only where each carrier's implicit at V's stored point encloses 0, with an enclosure no wider than few_ulps of V's coordinate scale. This is fail-closed, with no concession.

The keel `a_fate_corner_inside_an_edge_of_its_faces_division_builds`, turned about z, refuses. Face 7v5's plane at V = 9v1 reads `[8.838e-17, 8.838e-17]` (about 0.4 ulp at |p| ≈ 1). The enclosure is narrow and excludes 0, so V is off the carrier by a rounding. The false certificates the guard stops (PR 9408 review A) sit about 1e-9 off.

Weigh at least:
- **K1, a membership concession:** admit V where the carrier's value at V lies within few_ulps of V's scale, not only where it encloses 0. What is conceded? Can a meeting hide inside it? Is it within DESIGN's concession rule, or a new concession for Ev? The scale question: few_ulps of |V|, of 1, of the carrier's own data. Is there one scale across injective.rs (the EMBED P3 row)?
- **K2, repair upstream:** make V exactly on both carriers at the mint or split, or store V's carrier residual with it. Whose code is that, and is it feasible for a turned pose?
- **K3, part without membership:** a separator at V that tolerates V a known δ off the carrier, by widening the plane through V by δ and asking the partner to clear the widened wedge. No concession; just a weaker certificate that still certifies the keel?
- Or another reading.

Check with `git log -S --all` whether any of these touches a ratified README or DESIGN clause. If one does, say so under "For Ev".

## Answer
1. Which reading, with its soundness argument at Interval. Name the conceded quantity, if any, and its scale.
2. Whether it is ours to decide or Ev's, and if Ev's, the exact question and the options as Ev would read them.
3. Every caller whose behaviour changes (file:line), and its owner: EMBEDSMOOTH owns first_order/notch_apart, EMBED few_ulps' scales.
4. Rows: the keel turned must build; the 3 false bodies (near_tangent_pierce_poses' `the_door_refuses_the_bodies_whose_faces_meet_off_the_shared_edge`) must still refuse; a crossing negative at the conceded scale; mutants.
5. Cost (C/E/M/H/X).

Push your notes to `embedchart/design-keel-<1|2>` as `notes/design-keel-<1|2>.md`, and report via send_message to "@parent".
