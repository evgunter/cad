STAGE 2 REPORT — a-sphere-or-torus-face-a-spline-section-bounds-meshes. Head ffec9dcd479b87f1052c28f5e03fe7788b92bcc7 on tesslane/projected-spline-trims (`git ls-remote` and local HEAD agree; tree clean). FROZEN from now: no pushes until you say.

PER RULING
1. (a), lever form alone, in Interval: built. `crates/geom-brep/src/pcurve_cache/speed.rs` (`net_stretches`; `projected_speeds` takes the largest over stretches; `carrier_speed`/`Levers::of` no longer take a net) and `crates/geom/src/curves/nurbs.rs` (`span_speed_upper_bounds`: per nonempty span its held ends, control window and sup). Commits db790c4497, c8e863c193 (the second reads spans off the held knots: my first cut read `knots_f64_interim` and reddened the `knots-f64-interim` gate).
   The condition: taken and ruled (lever stands); table in the PR body; filed `a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed` (P3).
2. `chart_image` admits a net; a line stays refused; `trimmed.rs` untouched (81c3462c11).
3. Types kept, no new variant. "`ThroughPole` becomes true": the whole-loop images that read it now mesh (rows: the turned ball, the wall pose's ∩, the rod round the pole). **"An image whose span window does reach the axis still refuses ThroughPole": NO BUILDABLE BODY DOES.** Under (a) every corpus body meshes, the thin rod round the pole's whole loop included. I tried to build one: the thin rod at gap 1e-7 from the pole with the ball's chart turned 0.785 and 0.3 about its pole axis refuses in the boolean (`GermSectionUnbuilt … TubeStraddles`), and at gap 1e-6 turned 0.785 every span still reads a lever (the ∩ meshes at all four δ; the ∪ refuses `FoldedTriangle` at 2e-2 and 5e-3, the 7573 fold again, and meshes at 1e-3 and 2e-4). So the relation is held at the bound (`speed_net_rows::a_span_as_wide_as_its_turn_round_the_axis_refuses`: `ThroughSingularSet` on four charts) and the map to `ThroughPole` by the existing conic rows; there is no mesh-level row for a net. Your call whether that is enough.
4. No ratio pinned; table in the PR body.
5. (c) filed `a-coarse-spline-round-a-chart-axis-has-no-speed-bound` (P3) with two unit witnesses; (d) noted on `a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm`.
The fold: reported earlier; on the scratch merge of join-split the gap-1e-4 union meshes at 2e-2 (1006 triangles). No row; named in the PR body as waiting on 7573.
Probes removed (b6c682a0d1): `mesh::pst_probe`, `speed_probe`, both ignored test files, `teapot::pst_potted`.
Rows: geom-brep `speed_net_rows.rs` (3, e0626cafdd); mesh `spline_section_trims.rs` (7 new), `quadric_pair_sections` and `reach_probes` flips, the unit row in `chords.rs`; `.config/nextest.toml` (the 7 new rows and the renamed reach row in the slow set).
Tour (76b698f1ba): wall 2 retired into an assertion that the joined pot meshes closed and wound; its `CURVED_JOIN_STOPS` entry and the umbrella's `blocked_on` entries removed; captions and notes restated. NOT done, and filed (`splice/the-teapots-handle-union-meshes-and-the-montage-draws-it-apart`, P1): shipping the union in the montage, exports and gallery document, which moves rendered frames. I edited `work/splice/curved-demo-joins-build.md` (another program's row) because the tour's registry is held equal to its `blocked_on`.
Tracker: unit corrected and `review`; three rows `review` with numbers; four filings (the three above and `splice/the-tours-wall-registry-rows-are-never-run`: `demos/tour` is `[lib] test = false`, so `walls::tests::the_umbrella_waits_on_every_join_stop` is compiled out; I checked that relation by hand, the two sets are equal). `work.py lint` ok.

WHAT RAN, ON WHICH TREE (all local, release profile, ε 1e-9 unless said; hosted CI has not run)
- On the head's code (c8e863c193; ffec9dcd47 adds one tracker file): `cargo fmt`; `scripts/run-gates.sh` exit 0; clippy `-p geom -p geom-brep -p mesh --all-targets --all-features -D warnings` clean; tour clippy `--all-targets -D warnings` clean (on b6c682a0d1; the tour is untouched since); geom-brep whole 3197/3199; geom whole 663/664; topo `m6_3_chart_completion` 13/13; `mesh` fast set 407 passed, 0 failed so far (the whole-`mesh` leg with its slow set is STILL RUNNING and has not finished).
- The three reds are main's: `geom-brep` `recourse_roster::every_decided_name_is_read` and `m5_pr7_ssi::a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`, `geom` `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`: each red on cff2be1fe6 alone in a scratch worktree (release). Not fixed, not filed by me (say if you want rows).
- The unit's own slow rows, run on 81c3462c11 (before the probes came out, the held-knots change and the wall row's added bound assertion): all 11 passed: the 7 `spline_section_trims` rows (198 s to 849 s each), `quadric_pair_sections::a_ball_across_a_cylinder_wall…` and `…a_ball_and_a_rod_against_a_donut…`, `reach_probes::a_sphere_face_bounded_by_a_spline_section_meshes`, and the `chords` unit row. NOT yet run on the head: those ten slow rows again, and in particular the wall row's new `section_images_are_bounded_near_their_speed` assertion has never run (its numbers, 1.0005 and 1.016 against the 1.1 it pins, are the probe's).
- Tour: `teapot::every_teapot_wall_is_attempted_by_the_suite` passed on b6c682a0d1 (692 s). Nothing else of the tour was run.
- Mutants: one overlapped span only → both `speed_net_rows` relations red; the whole net's box → the ring row red. Both run on e0626cafdd's bound, before the held-knots rewrite of the same filter; NOT re-run after it (I will re-run them locally now, without pushing, and tell you).
- The class sweep's second pass (below) was not made: I say so in the body.
- Not run: any other ε on the final tree; `mesh` at 1e-6/1e-12; the tess-budget sweep; `doc-gate.sh`; `sweep`'s meshing modules; the viewer; debug-profile suites.

WHAT SLOWED ME: body building on current main (each row minutes; a 1e-12 body 25 min); one build chain on 4 cores; and my own gate miss above.

PR BODY
=====
## A sphere, torus or cone face bounded by a spline section's projected image meshes

### The defect

A section between two quadrics in a general pose is a fitted spline, and on each analytic face its edge stores the chart's inverse applied to it (`Pcurve::Projected`, a net carrier). Two things stopped such a face:

- `mesh::chords::chart_image` refuses a projected image of a spline carrier on every analytic arm (`UnsupportedCurve`), so every cylinder × sphere, sphere × torus and cylinder × torus boolean in a general pose, and the tour's joined teapot, builds and does not mesh.
- Behind that refusal, `geom_brep::Pcurve::speed_bound` reads a projected net's lever (its distance from the chart's axis, origin or core circle) off the box of the WHOLE net's control points, whatever span is asked. A section loop that winds round the chart's axis has a box that reaches it: on the ball across a cylinder's wall the lever reads `7.6·10⁻¹⁴` (rounding) and the bound `2.510·10¹³` where the image moves at 21.07, and over a whole loop the lever is exactly 0 and the bound refuses. That refusal is typed `SphereTrimShape { ThroughPole }` for an image 0.09 m to 0.25 m from the pole axis, which is false of the body, and `UnsupportedCurve` on a torus.

Nothing past the chord pass was missing: with a chord count sized from the image's sampled speed (a probe that did not ship), every sphere, torus and cone face of the corpus below meshes with no change to the trimmed lane.

### The cure

- **`geom-brep`, `pcurve_cache/speed.rs`**: a net is read span by span (`net_stretches`). Each nonempty knot span the asked span overlaps gives its own `sup|C′|` (`geom::NurbsCurve3::span_speed_upper_bounds`, new: the span's pieces' `QuotientPiece::sup_norm`, rational nets included, at `Interval`) over the lever of its own `p + 1` controls' box, the quotient in `Interval` as before; the bound per axis is the largest over the spans. On a span the curve lies in the hull of those controls, so each quotient holds on its span. It is the old rule read on the box a span has, so a conic, a line and a net keep one formula. The bound is never above the old one. `Pcurve::speed_bound`'s signature is unchanged.
- **`mesh`, `chords.rs`**: `chart_image` admits a spline's projected image. A line's stays refused. `trimmed.rs` is untouched.
- **Refusals keep their types.** A span whose own box reaches the singular set still reads `NoSpeedBound::ThroughSingularSet` (`ThroughPole` on a chart with singular rows, `UnsupportedCurve` on a torus).

### What moved, and why no other face can

`Pcurve::speed_bound` has one production reader, `mesh::chords::FaceLattice::speeds`. Before this change no production path read a projected NET's bound: `chart_image` refused it on the analytic arms and `spline_image` refuses every projected image on the spline arm. So the faces whose bytes move are exactly the faces that did not mesh at all: those with a projected-spline boundary. The conic and line arms of `projected_speeds` read the same closed forms through the same quotient. The golden and digest rows of `mesh` (`d9_mesh_goldens`, the `*_digest` and byte rows: 8 rows) pass unchanged on this head, as does the rest of `mesh`'s fast set run so far (407 passed, none failed).

### Measured (ε 1e-9; δ 2e-2, 5e-3, 1e-3, 2e-4)

The bound against a 20 000-point sample of the image's speed, `(s_u, s_v)`:

| image | before | sampled | now |
|---|---|---|---|
| sphere, ball across a cylinder's wall | 2.5e13, or refused | 21.07, 6.320 | 21.08, 6.418 |
| sphere, the ball's chart turned | refused | 7.412, 3.529 | 7.486, 6.493 |
| sphere, ball × donut | refused | 9.902, 5.037 | 9.933, 5.102 |
| torus, ball × donut | refused | 6.281, 12.59 | 6.375, 12.88 |
| torus, donut × rod | 1.377, 36.99 | 1.090, 4.292 | 1.094, 4.374 |
| torus, the teapot | refused | 0.162, 6.318 | 1.269, 6.625 |
| sphere, a rod's wall 1e-6 m from the pole | 1127, 4.364 | 1127, 2.909 | 1134, 2.982 |
| cone, cone × rod | 5.953, 1.193 | 5.927, 1.193 | 5.963, 1.202 |

Every op of each pair meshes closed (`check_mesh`), wound (`check_winding`) and within δ by sampled distance at the four δ: cylinder × ball at four poses, ball × donut, donut × rod (∪, ∩, ∖), a thin rod by and round a ball's pole, cone × rod, cone × ball; and the teapot's joined pot (256 / 484 / 1838 / 8000 triangles, closed and wound). Triangles on the face and its worst sampled deviation:

| face | δ 2e-2 | 5e-3 | 1e-3 | 2e-4 | the whole operand on the rectangle lane |
|---|---|---|---|---|---|
| sphere r 0.3, cylinder ∪ ball on the wall | 236 : 0.45δ | 872 : 0.47δ | 4064 : 0.49δ | 20120 : 0.49δ | 156 / 600 / 2970 / 14640, 0.80 to 0.99δ |
| sphere r 0.5, ball ∪ donut | 523 : 0.44δ | 1957 : 0.48δ | 9423 : 0.49δ | 46978 : 0.49δ | 224 / 960 / 4970 / 24648 |
| torus band, ball ∪ donut | 595 : 0.19δ | 2209 : 0.24δ | 10443 : 0.23δ | 51508 : 0.23δ | 350 / 1274 / 6104 / 29768 a band, 0.25 to 0.66δ |
| torus, donut ∪ rod | 638 : 0.31δ | 2448 : 0.32δ | 11694 : 0.33δ | 58154 : 0.33δ | as above |

The chart lane's faces carry about twice the rectangle lane's triangles and land at half of δ: that is the lane's open debt (`the-trimmed-sphere-arm-has-no-worst-triangle-theorem` and its sibling) and no row here pins the ratio.

Other ε, measured once on the probe and not rows: at ε 1e-6 the wall pose, the turned ball, ball × donut and donut × rod mesh at all four δ; at ε 1e-12 the wall pose and ball × donut mesh with the same triangle counts as at 1e-9 (356 / 1114 / 4608 / 21328 and 5480 at 5e-3, 128456 at 2e-4). A 1e-12 body takes 25 minutes or more to BUILD (the boolean, upstream of the mesh), so donut × rod and the turned ball were not read there.

### The lever form alone, against the chart map's own derivative

The bound is the lever form (`sup|C′|` over the least lever). The chart map's derivative on the same span boxes (`u′ = (x·y′ − y·x′)/ρ²`) is tighter where the carrier crosses the channel's gradient. Lever alone against the per-axis smaller of the two, over the corpus:

- Triangles per body: equal on every body but three. Cone × ball, ∪ and cone ∖ ball: +0.4% (534 against 532 at δ 2e-2). The thin rod round the pole, ∪: +0.7% (1150 against 1142 at 5e-3). The thin rod round the pole, rod ∖ ball: **+6.7% at δ 2e-2 (128 against 120 triangles)**, +1.2% at 5e-3 (332 against 328), 0 at 1e-3, +0.1% at 2e-4 (5536 against 5528).
- Chords per edge: every face's largest edge count is the same under both on every body, within 1 of what the sampled speed asks (58/58, 116/116, 71/71, 13/13 against 12, 3593/3593 against 3592). The largest difference on any edge: two arcs of the thin rod round the pole whose lever bound reads 8.447 where the azimuth moves at 5.392, **13 chords against 8** (14 against 9 on the union's face); neither is its face's largest (15 and 17).

So the lever form stands, and the chart-map form is filed with this table (`a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed`, P3).

### Rows, each with what breaks it

- `geom-brep` `pcurve_cache::speed_net_rows::a_net_round_the_axis_reads_each_spans_own_lever`: a flat ring of 384 controls round the axis, 0.29 from it; on a cylinder, cone, sphere and torus chart the azimuth bound is within 1.1 of its sampled speed (measured 1.03) and dominates on both axes. Red under the whole net's box (mutant: `net_levers(net.control())`; the bound refuses) and under one span read for the whole edge.
- `…::a_nets_bound_dominates_its_image_on_every_span` (a search, seed logged and replayable): rings of 12 to 96 controls, 1e-3 to 0.5 from the axis, jittered, on four charts, over the whole domain and drawn sub-spans: the bound is at or above the sampled image. Red under the mutant that keeps only the first overlapped span.
- `…::a_span_as_wide_as_its_turn_round_the_axis_refuses`: the same ring on 6 controls refuses `ThroughSingularSet`. Red if a box reaching the axis reads a lever.
- `mesh` `chords::tests::a_sphere_arm_row_of_a_spline_carrier_is_admitted_and_a_lines_refuses`: `chart_image` takes a spline's projected row and refuses a line's and a spline chart's form. Red if a net is refused or a line admitted.
- `mesh` `reach_probes::a_sphere_face_bounded_by_a_spline_section_meshes` (was `…_refuses_in_the_chord_pass`): the wall pose's ∩ and ∪ mesh at four δ, and every section half-edge on the sphere face has a bound at or above its sampled speed and within 1.1 of it on both axes (measured 1.0005 and 1.016). This is what `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose` asked.
- `mesh` `quadric_pair_sections`: `a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin` and `a_ball_and_a_rod_against_a_donut_build_on_periodic_loops` answer `Meshed` at four δ where they pinned the refusal; `Meshed` there now also holds winding and sampled distance (`reach_probes::geometry_but_the_volume`).
- `mesh` `spline_section_trims` (new, seven rows, each a pair's six ops built once and read at four δ through `reach_probes::got`: closed, wound, the body's volume enclosed, within δ): the ball inside and outside the wall, the turned ball (a whole loop round the pole axis: the image that read `ThroughPole`), a thin rod by and round a ball's pole, cone × rod, cone × ball. Each builds for minutes, so each is in the slow set and stands down off ε 1e-9 (`vacuity::stood_down`).
- The tour: `teapot::wall_probes` asserts the joined pot's mesh closed and wound where it pinned wall 2's refusal; the wall's entry leaves `walls::CURVED_JOIN_STOPS` and the umbrella's `blocked_on`.

Mutants run: one overlapped span only (both `speed_net_rows` relations red); the whole net's box (the ring row red). The mesh rows are red on the tree before this change by construction: they are the refusal.

### What still refuses

- **A rod's wall 1e-4 m from a ball's pole, the unions, at δ 2e-2** (and 1e-6 m at 2e-2 and 5e-3): `FoldedTriangle` from the trimmed lane's winding census, a triangle of boundary points only. It is not this boundary's: on a scratch merge of PR 7573 (`tesslane/join-split`) the 1e-4 cell meshes at 2e-2 (1006 triangles, closed, wound, 0.452δ). No row here; it waits on that PR.
- **A span as wide as its turn round the axis** (`ThroughSingularSet`): no body the kernel builds carries one (the fitted sections measured read 160 to 2937 controls an edge, one short arc 19; a rod's wall 1e-6 m from the pole still reads a lever on every span, and 1e-7 m refuses in the boolean's section). Filed with its two unit witnesses: `a-coarse-spline-round-a-chart-axis-has-no-speed-bound`. So the "an image whose span does reach the axis still refuses `ThroughPole`" relation is held at the bound (`a_span_as_wide_as_its_turn_round_the_axis_refuses`) and by the existing conic rows of the map to `ThroughPole`, not by a built body.
- A projected LINE image on an analytic arm; a sphere edge past the arm's per-edge chord budget; `OutsideDomain`, `NetUnbounded`: as before.
- The uniform schedule's cost near a pole is unchanged (58 chords of a half loop where the latitude asks 18; 3,592 of one arc 7.7e-4 m from the axis, 28 s at δ 2e-4): noted on `a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm`.

### The class, swept

The shape: a bound over a span read off a whole net. Swept `speed_upper_bound()`, `domain_hull`/`derivative_domain_hull` and `.control()` folded into a box, hull, lever or floor, over `geom-brep`, `mesh` and `topo` production code:

- `speed.rs` `net_levers(net.control())`: fixed (this change).
- `speed.rs` `general_speeds` (`derivative_domain_hull` for a sub-range): not this unit; a speed over-bound by the image's fastest stretch, stated in its doc, never a lever.
- `topo` `ring_path.rs` (`metered_sup(span, speed_upper_bound())`), `props/quad_lane.rs` (`speed_upper_bound().to_meters(span)`), `shell.rs`, `offset_derive.rs`; `geom-brep` `extent.rs`, `pcurve_cache.rs`: the whole net's SPEED times a span, an over-bound of a length by at most the ratio of the fastest stretch to the span's own; not a lever, cannot collapse. Not this unit. (Dispositioned from the matching lines, not from reading each caller's use.)
- `spline_incidence.rs` `shadow_box(chart.control())`, `extent.rs` `farthest_pair(net.control())`, `pcurve_cache.rs` `point_hull(image.control())`: enclosures read as upper extents, not as a distance from a singular set. Not this class.

What the patterns cannot match: a lower bound on a distance read off a box minted elsewhere and passed in (an `Aabb`, a cached hull, `projected.rs`'s piece and part boxes). That gap was not searched.

### Tracker

- `a-sphere-or-torus-face-a-spline-section-bounds-meshes`: corrected in place (it cited four functions not in the tree and an arm that was not missing), `review`.
- `a-torus-face-bounded-by-a-projected-spline-image-has-no-chord-bound`, `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose`, and the sphere half of `cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`: `review`, with their numbers. A cone face bounded by a spline section meshes too; a cone face bounded by a CONIC section is not touched.
- Filed: `tesslane/a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed` (P3), `tesslane/a-coarse-spline-round-a-chart-axis-has-no-speed-bound` (P3), `splice/the-teapots-handle-union-meshes-and-the-montage-draws-it-apart` (P1: the montage, exports and gallery document still carry the handle as its own body; shipping the union re-baselines frames and is not done here), `splice/the-tours-wall-registry-rows-are-never-run` (P2: the tour's lib is `test = false`, so the row that holds `CURVED_JOIN_STOPS` to the umbrella is compiled out).
- `splice/curved-demo-joins-build`: teapot wall 2's row and `blocked_on` entries retired.
=====
