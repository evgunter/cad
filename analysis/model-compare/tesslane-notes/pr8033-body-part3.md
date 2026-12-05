PART 3 of 3

### The merge of main, and the teapot's two walls

Main meanwhile pinned teapot wall 3 (the lofted spout ∪ the vessel builds at ε 1e-6 and 1e-9 and does not mesh, on the section edge's projected spline image on the belly's sphere) on the row this change closes. Measured on the merged tree with main's pin left in place, both wall tests panicked "NO LONGER REFUSES": the pot with its spout meshes. So wall 3's mesh pin retires as wall 2's does: `teapot::wall3_probe` asserts at ε 1e-6 and 1e-9 that the joined pot's mesh at δ 2e-4 exists, is closed and is wound (`teapot::joined_pot_meshes`, shared with the handle's), `sphere_trim_unmeshed` is gone, and wall 3's 1e-12 stop in the join is main's and untouched. The scene has two unions, cup ∪ handle and cup ∪ spout; no node joins all three, so a pot with handle AND spout is not measured. The montage still draws both apart (`splice/the-teapots-handle-union-meshes-and-the-montage-draws-it-apart`, filed; `splice/the-teapots-spout-union-builds-and-the-montage-draws-it-apart`, noted): shipping the unions moves rendered frames and is not done here.

### What still refuses

- A rod's wall 1e-4 m and 1e-6 m from a ball's pole now mesh, every op at the four δ, closed and wound (PR 7573 is in this head); nothing here waits on it.
- **A net whose weights span about ±8 decades or more** refuses `NetUnbounded`, typed truly (a reviewer: 10 of 600 drawn nets there, 289 of 600 at ±20).
- **A thin ring's equator arc taken as one unminted piece** refuses `ThroughSingularSet` though it stands the tube's width off the core (filed P4); a minted one answers down to a minor radius of 1e-6 on a major of 2.
- **A part of a net that still reaches the singular set after its halvings** (`ThroughSingularSet`): a curve through or within rounding of the axis (`a_net_through_the_axis_refuses`), or along a torus's core circle (`a_net_along_a_torus_core_circle_refuses_within_its_budget`). No body was built that reads it (a rod's wall 1e-6 m from the pole meshes; 1e-7 m refuses in the boolean's section), so at the mesh the map to `ThroughPole` is held by the existing conic rows, not by a built body with a net.
- A projected LINE image on an analytic arm; a sphere edge past the arm's per-edge chord budget; `OutsideDomain`, `NetUnbounded`: as before.
- The uniform schedule's cost near a pole is unchanged (58 chords of a half loop where the latitude asks 18; 3,592 of one arc 7.7e-4 m from the axis, 28 s at δ 2e-4): noted on `a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm`.

### Measured and not cured

- **The lever form's own looseness** (filed P3, `a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed`). With the lever no longer following the frame, what is left on 3,000 minted conic arcs (28,434 asks) is a bound up to 176.7 times the image's azimuth speed and 496 times its second channel's: a short sub-span charged its knot span's whole `sup|C′|` in a channel the carrier barely moves along there (the worst: a sub-span 0.04 of a knot span of a 153° arc of a small circle, azimuth 0.038, bound 6.68). The median is 1.43.
- **The sphere's latitude channel** reads 8.69 times the image's at most over 600 small circles at 24 turns: three spans of 35.7° of a circle whose latitude barely moves (0.065) against a bound of 0.567. The same cause; its spread over turns is 1.285.
- **The cone's azimuth** reads 21.3 times the image's at most on tilted sections near the apex (a 45.5° span of an ellipse tilted 0.89 of the cone's own slope). The same cause; its spread over turns is 1.335.
- **The spread over turns is measured, not proved** (filed P3, with the band and depth tables).
- **The least subnormal weights**: a quadratic with weights `5e-324, 1e-323, 5e-324` refuses `ThroughSingularSet` for a curve half a unit from the axis: its restricted controls round to a box that reaches the axis. Sound, and a false cause; not chased (no door mints such weights).
- **The per-span speed table is rebuilt on every ask** where the second order's is memoised (filed P3, `a-nets-speed-table-is-rebuilt-on-every-ask`, with the cost).
- **The booleans at ε 1e-12** hold up to 6.5 GB and take up to 15 times their time at 1e-9 on these pairs (on `sectarms`' ×100 row, with the table; whether that report is this was not checked).

### For the reviewers: two things I decided, and the piece-break cut

- **The spread rows' allowance is 2.0** (above): a margin over the measured spread, in place of 1.5 and 1.7, which were fitted to the seeds I had run.
- **The budget of restrictions** (512) is an addition the rulings did not ask for: at depth 20 an unguarded part that stays wide costs `2²⁰` restrictions (18.7 s on a hand-built image of a torus's core circle).
- **The image's piece breaks are cut at, and a row now reads it.** The cut is not needed for soundness. It is what lets a minted arc of a thin ring's equator answer inside a part's budget: the mint cuts such an arc into hundreds of pieces short against the tube's width, and read as one piece it refuses (`a_thin_rings_equator_arc_reads_on_the_images_own_pieces`). An earlier text of this PR called the cut dead weight; that was false.

### The class, swept

The shape: a bound over a span read off a whole net. Swept `speed_upper_bound()`, `domain_hull`/`derivative_domain_hull` and `.control()` folded into a box, hull, lever or floor, over `geom-brep`, `mesh` and `topo` production code:

- `speed.rs`, the whole net's control box as a lever: fixed (this change).
- `speed.rs`, a box in the chart's fixed frame standing for a part's distance from a singular set (the delta review's class): the axis lever reads the hull and halves; the torus's tube lever halves; the origin lever reads the hull in space. Measured on each lever with a family at turns (above); the conic's and the line's levers are closed forms and read no box.
- `speed.rs` `general_speeds` (`derivative_domain_hull` for a sub-range): not this unit; a speed over-bound by the image's fastest stretch, stated in its doc, never a lever.
- `topo` `ring_path.rs` (`metered_sup(span, speed_upper_bound())`), `props/quad_lane.rs` (`speed_upper_bound().to_meters(span)`), `shell.rs`, `offset_derive.rs`; `geom-brep` `extent.rs`, `pcurve_cache.rs`: the whole net's SPEED times a span, an over-bound of a length by at most the ratio of the fastest stretch to the span's own; not a lever, cannot collapse. Not this unit. (Dispositioned from the matching lines, not from reading each caller's use.)
- `spline_incidence.rs` `shadow_box(chart.control())`, `extent.rs` `farthest_pair(net.control())`, `pcurve_cache.rs` `point_hull(image.control())`: enclosures read as upper extents, not as a distance from a singular set. Not this class.
- The pairing of pieces to spans by count: `length_upper_bound` (fixed here, on `speed_pieces_by_span`). The `accel` twins already read `accel_pieces_by_span`; `speed_upper_bound` and `accel_upper_bound` take the flat pieces, which need no pairing.

What the patterns cannot match: a lower bound on a distance read off a box minted elsewhere and passed in (an `Aabb`, a cached hull, `projected.rs`'s piece and part boxes). That gap was not searched.

### Tracker

- `a-sphere-or-torus-face-a-spline-section-bounds-meshes`: corrected in place (it cited four functions not in the tree and an arm that was not missing), `review`.
- `a-torus-face-bounded-by-a-projected-spline-image-has-no-chord-bound`, `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose`, and the sphere half of `cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`: `review`, with their numbers. A cone face bounded by a spline section meshes too; a cone face bounded by a CONIC section is not touched.
- `tesslane/a-coarse-spline-round-a-chart-axis-has-no-speed-bound`: filed and closed in this change. It states the cure as it now is (restriction, hull lever, halving to 20 on both levers, the budget), the turned-quarter table before and after, and the 300-seed worsts. The earlier text of this PR said the restriction "answers each" pose of the quarter; it answered one.
- Filed: `tesslane/the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved` (P3); `tesslane/a-nets-speed-table-is-rebuilt-on-every-ask` (P3); `tesslane/a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed` (P3, with the conic-arc numbers added); `splice/the-teapots-handle-union-meshes-and-the-montage-draws-it-apart` (P1); `sectarms/a-ball-across-a-cylinder-wall-scaled-a-hundredfold-passes-5-gb-in-the-boolean` (P2: retitled, "unreproduced" out, the ε 1e-12 table of both reviewers and this run added).
- Filed, the rulings' schedule rows: `tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12` (P3; its title now says the volume check); `tesslane/a-thin-rings-equator-arc-taken-as-one-piece-refuses-through-singular-set` (P4); `tesslane/subnormal-weights-read-through-singular-set-off-the-axis` (P4; only the least subnormals).
- Filed and closed in this change: `splice/the-tours-wall-registry-rows-are-never-run` (main mounted the check; it then caught this branch's umbrella header one row stale, which is fixed).
- `splice/curved-demo-joins-build`: teapot wall 2's stop and wall 3's mesh stop retired from its table and `blocked_on`.

### What ran, on which tree

Head `784a8e9236b4`: `e9e285cdbf14` (the first reviewed head); main merged at `1c22b9c7ec` (no conflicts); the delta review's cure and fixes; main merged at `56e1786ff6` (two conflicts: the one long `ci` filter line of `.config/nextest.toml`, resolved to main's line with this change's one rename in it; a tracker row both sides appended to, both kept); the addendum review's fixes; main merged at `592a6ee643` (one conflict, the same tracker row, both kept). Hosted reds on earlier pushes that were this change's own, each cured: clippy `neg_cmp_op_on_partial_ord` on `8ca6a0e4cd`; the `bracket-mid-by-hand` gate and the turn-spread search at a seed on `c91180539a2c`; `check-slow-set-names` on `70bacbec5e89` (the test group's override was a regex).

On the head:
- `geom-brep`, the whole suite with its slow set: 3,297 of 3,299. The two reds are main's (below).
- `geom`, `geom-core`, `test-utils`: 2,178 of 2,183. The five reds are main's (below).
- `topo` `m6_3_chart_completion`: 13 of 13.
- The unit's fast rows and three searches at ε 1e-9, 1e-6 and 1e-12: all pass at each.
- `mesh`, the whole suite with its slow set, ε 1e-9: 597 of 597. No golden, digest or pinned count moved.
- `spline_section_trims`: 7 of 7 at ε 1e-9 and 1e-6.
- `cargo clippy --all-targets --all-features -- -D warnings` over `geom-core`, `geom`, `geom-brep`, `mesh`, `test-utils`: clean. `scripts/run-gates.sh`: exit 0. `work.py lint`: ok. `slow_set.py --selftest` and `check-slow-set-names` (mesh): ok.

On `959c192e18`, the commit before the last merge: `spline_section_trims` at ε 1e-12, 7 of 7 with the volume check stood down (one at a time); all seven had passed there with the check on `7d8748d4ff`.

On `0f6a0456dc`: the 23 mutants.

Not run: the workspace-wide suite; `sweep`; the tour on the head (36 of 36 on `7d8748d4ff`); a body with a face bounded by a one-span rational conic edge.

Surveys (300 seeds; the band table and the restriction counts) ran on the depth-20 code with a counter added and removed. The 240 cells ran on a temporary probe in `mesh`, not shipped.

Seven reds on the head that are main's, each red on `592a6ee643` alone (a scratch worktree of it, the same seven rows, 0 of 7 pass) and none in a file this change touches:
- `geom-brep` `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`
- `geom-brep` `m5_pr7_ssi::a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`
- `geom` `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`
- `geom-core` `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
- `geom-core` `sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`
- `test-utils` `hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration`
- `test-utils` `reader_census::every_site_that_reads_rust_source_is_in_the_ledger` (it names `crates/topo/src/wedge_reach.rs`)
