---
id: tier-3-check-12-retires-the-premise-of-hand-split-planar-fixtures
kind: issue
title: Tier 3's check 12 refuses hand-split planar fixtures that rows in sweep's tests take as valid at rest
status: closed
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-12-01
pr: 7941
branch: strut/tier-3-checks-maximal-faces
---



Found by STRUT's U2 lane, which makes tier 3 check maximal faces (check 12, Ev's ruling 1 on PR 7891).

## What

Check 12 refuses two planar faces either side of an edge that the merge's own test reads as one plane facing one way. Several sweep test rows build such a body by hand and use it as a VALID input to another door. These are fixtures, not doors: no door ships these bodies, and none of them can be fixed by a merge at a door. Their premise, a planar face split by an edge at rest, is now invalid at rest. At f64 on the U2 branch:

- `sweep/tests/common/latitude_seam.rs` `door_cavity` on the drum whose cap carries a hand-planted ring (`ring_on_cap`). `cavity tier 3: NotFinished { MergeableFacesAtRest { edge: 1v3, faces: [2v1, 1v3] } }`. That reds `revert_periodic_wrap::periodic_charts_whose_loops_wind_nothing_report_only_the_complement`, the five `revert_plane_charts::*` drum rows, `shell9_probe::drum_reverted_cavity_re_certifies_and_the_void_door_takes_it`, `shell9_probe::drum_reverted_plane_circle_image_is_the_one_a_fresh_derivation_gives` and `shell9_r1_probes::r1_drum_reverted_cavity_alone`.
- `shell7_seam_corner::a_collinear_cap_vertex_drum_shells_to_its_closed_form`: the same ring on the cap. `operand: Err([MergeableFacesAtRest { edge: 1v3, faces: [2v1, 1v3] }])`. The wall variant (a ring on the cylinder) is curved and stays legal.
- `fillet_h5_r2_probes::a_finished_pinched_host_refuses_at_the_one_edge_rim_door`: the pinched disc's hand-built triangle on its plane. `the pinched disc finishes, got NotFinished { MergeableFacesAtRest … }` on three edges.
- `topo/tests/neighbours_across_a_closed_edge.rs` `an_nary_refusal_cites_the_circle_on_the_discs_member` (VGEOM, landed on main while U2 was open): it finishes a disc planted in a top to hand it to `nary_boolean`. `the disc in a top is not a finished body: NotFinished { MergeableFacesAtRest { edge: 13v3, faces: [1v1, 7v1] } }`. Its two-operand twin is re-pointed in U2's PR to the operand gate (`test_support::maximal_faces_gate`). The n-ary door takes only finished members, so its member-tagged site needs a refusal a finished member can raise.
- `offset_restates_a_neighbour_chart_rim::the_planar_door_keeps_a_seams_image_at_rest_and_with_its_plane_moving`: `bow 0, top 0: tier-3 valid: Err([MergeableFacesAtRest { edge: 13v1, faces: [1v1, 7v1] }])`.

## Owed

Each row needs a fixture that keeps what it probes, such as a plane chart image, a one-surface vertex or a pinch, on a body that is maximal at rest. That means a curved host, or the split carried by a real feature, not by an edge across one plane. The alternative is to retire the row where the ruling retires its subject. U2 did not weaken the check to keep these green, and did not rewrite these rows. They are reported in its PR.

## Resolved (2026-12-01, PR 7941, orchestrator's adjudication)

Each row is resolved by its subject. Check 12 is not weakened and no row is ignored. Key: (a) the fixture is rebuilt on a body valid at rest, (b) the row is tested at construction state, (c) the row is retired.

- **The drum rows on `ring_on_cap`/`door_cavity` → (b).**
  - Rows: `revert_plane_charts` ×5, `revert_periodic_wrap::periodic_charts_whose_loops_wind_nothing…`, `shell9_probe` ×2, `shell9_r1_probes::r1_drum_reverted_cavity_alone`, and the slow-set `self_intersection_proves_injectivity::a_drum_cavitys_cap_disc_on_two_half_circles_holds`.
  - The subject is the ring's plane `Chart` image with a non-zero `v` channel, which no door-built body at rest carries (`revert_plane_charts`' module docs). The doors under test take a `Body` in construction state: `Body::revert`, the graft's meter, `insert_voids` and `injective`.
  - New `common::latitude_seam::split_cap_cavity` runs the axial door and completes the rows with `topo::test_support::completed`. That is the existing seam for "a body the verdict refuses for another reason". It asserts the finish refuses for check 12 and nothing else.
  - Tier-3 assertions now read through `but_check_12`: at least one `MergeableFacesAtRest`, and the rest exactly what they were before, such as the complement's `NegativeVolume`.
  - `r1_drum_reverted_cavity_alone` drops its `shell` step, (c) as below.
- **`shell7_seam_corner::a_collinear_cap_vertex_drum_shells_to_its_closed_form` → (b) for the direct door, (c) for `shell`.**
  - The row is now `a_collinear_cap_vertex_drum_cavity_is_at_its_closed_form`.
  - Its subject, the station-line arm, is a vertex whose only surface is a plane. Every face round such a vertex lies on that plane, which check 12 refuses, so no finished operand carries one and `shell` cannot reach the arm.
  - `offset_charts_together` takes construction state. The row keeps its closed-form cavity and ring foot, measured on the cavity with its coplanar faces merged (the same point set).
  - `offset_axial.rs`' module docs are re-worded to match. Seam notes are on EMBEDGATE's `the-f64-cavity-gate-refuses-thirty-two-valid-shells` and EMBEDCHART's `departure-reads-no-curved-corner-off-its-shared-edge`, which counted both drum rows as `shell` witnesses.
- **`fillet_h5_r2_probes::a_finished_pinched_host_refuses_at_the_one_edge_rim_door` → (a)** (corrected on the PR's review; it was first retired as (c)).
  - A pinch is reachable through a neighbour off the host's plane. `a_host_pinched_by_a_pocket_at_a_rim_vertex_refuses_at_the_one_edge_rim_door` cuts a tetrahedral pocket whose mouth has a corner at the rim's vertex. The body finishes, and the fillet and the chamfer both refuse "support is not a revolution wall", which is the door `blend/surgery.rs`' arm comment relies on and now cites.
  - The coplanar-triangle row stays, renamed `a_host_pinched_by_a_coplanar_triangle_does_not_finish`, pinning that the coplanar cut is construction state.
- **`offset_restates_a_neighbour_chart_rim::the_planar_door_keeps_a_seams_image…` → (b).**
  - The subject, a seam across one plane keeping its image through `offset_planes_together`, needs the split, and the planar door takes construction state.
  - "tier-3 valid" now reads "tier 3 finds the seam and nothing else" (`MergeableFacesAtRest` at that edge).
- **VGEOM's `neighbours_across_a_closed_edge::an_nary_refusal_cites_the_circle_on_the_discs_member` → (c).**
  - `nary_boolean` takes finished members. With members apart, no refusal a finished member can raise cites an entity. `NonMaximalFaces` is out of reach (the gate and check 12 are one reading), and a box read refuses `ClassificationInvariant`, which cites nothing.
  - Member and accumulation tagging stays pinned by `boolean/site.rs` `each_side_of_an_nary_refusal_is_tagged_by_whose_body_it_indexes`. The seam note is in `work/vgeom/log.md`.
