# EMBEDCHART re-measure: tree STUCK, letter b

MEASUREMENT ONLY, never merged. Lane `embedchart-remeasure-stuck-b`.

**Tree.** `origin/embed/stuck-typing` at `e8d3e2cd5f` (EMBED's unit, PR
7974: `departure`'s both-stuck return narrowed to two parts stuck at a
common point, `stuck_together`; verdict-read merged). Its base is EMBED's
landing branch `66370b338c`, **not current main**, and it was measured
as it stands: main was not merged in. Two consequences for these rows:
the tree does **not** hold EMBED's cone unit (PR 7605: no `cone_regular`,
no focal chart curve), and main's pencil pin
(`a_cap_joining_arcs_of_two_ellipses_refuses_at_their_corner`) is not on
it (ported here as a printing test, below).

**Harness.** EMBEDCORNER's port (`origin/embedcorner/remeasure-stuck`
`140111aea`: the census door `TMP_GATE` asked from
`AtRestBody::validate` of every solid of every finished body, budgets
depth 40 / 65,536 pairs; the departure trace `TMP_TRACE`, `[R]` a
refusal with both presentations and `[D]` a floor's last split; sites
stamped by line) plus one `MEASUREMENT ONLY:` commit here (`c83ac54640`):
every `Sweep::run` resets the six-row trace share (so a direct ask, not
only a door, gets its rows), `TMP_TRACE_ALL` lifts the cap, and main's
`pencil_cut` is ported as `tmp_measure_pencil_cuts`.

**Sites named** (line numbers on this branch's `injective.rs`):
- `@5139` `beside_curve`'s unread corner (`Stuck::Vertices`): a cell
  holding a vertex where a curved edge meets another that no corner
  reading reads;
- `@2074` `unread`: a shared edge no presentation reads (`Stuck::Edge`);
  `Local@2076` its far-edge `Local`;
- `@6539` `leaves_graph`'s reflex corner (`Leaves::Reflex`);
- `@7191` `leaves_line`'s `Structural`; `@6577` `line_onward`'s;
- `@3063` `present_chart_in`: a line on a periodic axis whose sheet is
  unknown;
- `Local@5148` `beside_curve`'s last arm; `Local (other site)` any other
  `Local`.

**Both-stuck return** below means `departure`'s `stuck_together`
refusal on this tree: both parts stuck (`Structural`, or read past at the
vertex) at a common point, refused with no split. Each refusing solid
shows one exit, its first refused pair (the walk stops there).

**Profile.** release at **opt-level 1** (`CARGO_PROFILE_RELEASE_OPT_LEVEL=1`,
line tables): dev ran about 300× the census's opt-3 times, and opt 3 is
OOM in this container for the `all` crates. Every timing is opt-1, two
tests at a time on 4 cores while other builds ran. Counts are door asks
(`E` embedded, `R` refused, `C` crosses); a body validated twice counts
twice. Per-test logs are not committed (scratch).

## 1. `departure-reads-no-curved-corner-off-its-shared-edge`

(in progress: one witness still running)

## 2. `curved-presentation-reads-plane-and-cylinder-images-only` — PARTIAL (1 holds, 5 SAME, 9 SAME+MOVED)

Enumerated from the row's sections, by name: the two cone cavities
(2026-11-18), the spline-section group's named row, the two cone
sightings and the three plane/cone tests (2026-11-21/23), the seven
plane/torus tests (2026-11-22). The 24 cone/cone census tests are not
re-run here: the row's 2026-12-01 section hands a cone's section arc to
EMBED's `a-cones-section-arc-is-presented-as-a-curve-by-no-reading`
(those that are also row 1's are under row 1). The Villarceau unit pin
(`injective::focal_rows`) does not exist on this tree (no cone unit).
All 15 tests pass.

| witness | result | door asks | exits (first refused pair per refused ask) |
|---|---|---|---|
| `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges` | pass, 1.7 s | f64 12E, f64 4R | 4× both-stuck(5139) |
| `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows` | pass, 0.5 s | f64 2E, f64 3R | 3× both-stuck(5139) |
| `lift_probes::the_spline_section_bodies_read_lifts_that_close` | pass, 707.9 s | f64 4E, f64 2R | 1× both-stuck(2074); 1× both-stuck(5139) |
| `lift_probes::every_loop_of_a_door_built_curved_face_has_a_lift_that_closes` | pass, 167.1 s | f64 94E, f64 10R | 4× both presented, floor; 3× both-stuck(5139/6539); 3× S@5139 floor |
| `reach_probes::the_unit_funnel_cut_near_its_apex_meshes_at_every_delta` | pass, 289.5 s | f64 78E, f64 6R | 6× S@2074 floor |
| `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` | pass, 71.0 s | f64 81E, f64 24R | 12× both-stuck(5139/6539); 8× S@2074 floor; 3× Local (other site); 1× S@5139 floor |
| `a_ring_on_a_cone_face::a_box_edge_through_a_cone_wall_crosses_it_at_the_rings_corners` | pass, 32.6 s | f64 90E | — |
| `split_rulings::a_run_on_a_cone_face_cut_by_an_oblique_plane_meshes` | pass, 33.2 s | f64 6E, f64 11R | 8× S@3063 floor; 3× S@5139 floor |
| `germ_plane_torus_frame::a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name` | pass, 2.4 s | f64 7E, f64 3R | 3× both-stuck(5139/6539) |
| `germ_plane_torus_spiric::the_donuts_spiric_poses_build_their_true_bodies` | pass, 67.9 s | f64 67E, f64 42R | 24× both-stuck(5139); 18× both-stuck(5139/6539) |
| `germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body` | pass, 34.8 s | f64 25E, f64 240R | 240× both-stuck(5139) |
| `germ_torus_doors::a_chord_across_the_hole_is_pierced_not_passed` | pass, 1.5 s | f64 2E, f64 1R | 1× both-stuck(5139/6539) |
| `lift_probes::a_ring_sits_in_its_outer_loops_polygon_but_on_the_ball_less_the_tube` | pass, 139.4 s | f64 52E, f64 10R | 4× both presented, floor; 3× both-stuck(5139/6539); 3× S@5139 floor |
| `reach_probes::a_torus_wall_holding_a_spiric_ring_meshes_on_the_torus_row` | pass, 16.3 s | f64 19E, f64 12R | 12× both-stuck(5139/6539) |
| `reach_probes::a_ring_stored_a_period_away_meshes_where_the_door_moves_it` | pass, 32.8 s | f64 76E, f64 21R | 21× both-stuck(5139/6539) |

**Cause.**
- **SAME (5).** The cone cavities refuse plane `6v1` × cone `9v1`
  across the hyperbola `17v1` at the **both-stuck return**: both
  `Structural` at `beside_curve`'s unread corner at its two ends
  (`11v1`, `12v1`), no split. That is the row's two unread images (the
  cone's `Projected` hyperbola, a plane bounded by a spline), raised at
  the corner. The spline-section row refuses cylinder × sphere at the
  both-stuck return, one solid at `unread` itself (`@2074`, edge 0). The
  fat corner bar's lens (240 asks) is the both-stuck return at `@5139`
  on both faces, torus × plane and plane × plane. The unit funnel stops
  at the pair budget with the cone `unread` (`@2074`) at its last split.
- **SAME+MOVED (9).** In five of the seven plane/torus tests the pair
  is still refused at the both-stuck return, but only the **plane** is at
  the unread corner (`@5139`): the **torus** is now typed at
  `leaves_graph`'s reflex corner (`@6539`, `Leaves::Reflex`), so its
  spiric image is read through the corner and decided reflex rather than
  left unread. The donuts read 24 asks with both at `@5139`, 18 with the
  torus at `@6539`. The cone mesh rows add exits off this row:
  `present_chart_in`'s line with no sheet (`@3063`, eight asks of the run
  on a cone face) and plane × cylinder pairs presented on both sides and
  unparted at depth 40 (the two lift rows).
- **HOLDS (1).** `a_box_edge_through_a_cone_wall…`: 90 asks embedded.
- **Separation not done.** Whether a cone exit here (`@2074` on the
  funnel and `ringed_curved_faces…`) is a hyperbola/parabola (this row) or
  a section ellipse (EMBED's cone row, which this tree's missing PR 7605
  reads on main) was not printed.

## 3. `a-generic-mirror-refuses-at-interval-a-body-that-holds-at-f64` — HOLDS (2 of 2)

| witness | result | door asks | exits |
|---|---|---|---|
| `self_intersection_proves_injectivity::the_ring_and_the_block_hold_mirrored_across_a_generic_plane` | pass, 2.3 s | Interval 7E, f64 16E | — |
| `self_intersection_proves_injectivity::a_flap_through_the_mirrored_rings_wall_never_holds` | pass, 0.8 s | Interval 2E, f64 4E | — |

The pin asserts the mirrored block (on the grid and off it) and the
mirrored near-full ring hold at **both** scalars (`holds_at_both`), and
the two faces at the block's vertex alone hold alone at both; it passes.
Its mirrored bodies are asked directly (no door): the trace printed no
refusal (no `[R]`, no `[D]`) under `TMP_TRACE`. The door asks (16 f64,
7 `Interval`) are the unmirrored builds, all embedded. The negative
beside it (a flap through the mirrored ring's wall) passes: `Violated`
as pinned.

**Cause.** No exit: the row's two halves (the ring's `sheets → Local`,
the block's unsigned corner at `Interval`) are both closed on this tree,
as the row's 2026-11-24 and 2026-11-30 sections found on main. Which
change closed the block's half on this tree was not traced.

## 4. `the-lily-lantern-refuses-departure-on-its-cone-torus-pair-in-a-tilted-frame`

(in progress: the tour walk is building)
