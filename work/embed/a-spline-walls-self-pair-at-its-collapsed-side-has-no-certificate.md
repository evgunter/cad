---
id: a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate
kind: issue
title: A spline wall against itself at its collapsed side has no certificate, so every pinned-corner and lune loft refuses CollapsedChart at the at-rest gate
status: closed
opened: 2026-12-07
priority: P1
cost: H
pr: 9654
branch: embed/collapsed-side-certificate
closed: 2026-12-20
refs: [a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle, a-pinned-corner-lofts-walls-read-as-crossing-at-distance-zero]
---

## Finding

Found by `embedchart/pinned-corner-loft-walls` (PR 8720), tracing
`work/embedchart/a-pinned-corner-lofts-walls-read-as-crossing-at-distance-zero.md`.

A loft wall beside a pinned corner, a hinge's end or a lune is a spline
face whose chart holds a whole side at one point. Tier 3's check 6 places
that point at a vertex (`Facts::singular`), and the face's loop holds no
null edge there. PR 8720 makes the placed vertex one the face shares with
itself (`Boundary::self_vertices`, `Boundary::collapsed` in
`crates/topo/src/injective.rs`). So two cells of the wall that both reach
the side are a touching pair, and `certify_self` refuses
`EngineRefusal::CollapsedChart` at once. Before that PR the pair went to
the distance test, and the exhibit verifier read the vertex's two chart
points as a crossing at distance 0.

No arm certifies either kind of pair at the side:
- **(i) Cells apart in the chart, both reaching the side.** `certify_self`
  reads a seam edge's departure only.
- **(ii) Cells that meet.** `injective::monotone` reads the hull's
  Jacobian, which is singular along a collapsed side.

## What waits on it

Through `embedgate/gate`, every body with such a wall refuses
`EmbeddingUncertified { CollapsedChart }` at the finish. The bodies are
valid: they mesh, and they pass tier 3. The 11 tests (measured on
`embedchart/pinned-corner-loft-walls-measure`, main + gate + PR 8720):
- `mesh` `trimmed::collapsed_rows`, 7 rows:
  - `every_collapsed_side_the_loft_builds_meshes_at_a_fine_chordal`
  - `a_collapsed_side_is_walked_as_its_unpinned_twins_strut_is_chorded`
  - `a_vertex_in_a_sides_band_is_on_it_and_meshes_as_the_vertex_on_its_point`
  - `a_collapsed_sides_vertex_is_decided_at_the_band`
  - `the_class_meshes_to_one_digest_at_every_eps`
  - `the_wall_pinned_through_three_sections_meshes_only_with_its_side_walked`
  - `a_lune_walks_both_its_collapsed_sides`
  - `a_collapsed_side_walls_samples_stay_under_their_certificates` (EMBEDGATE, `embedgate/gate` 360164c510, 2026-12-07: "the loft builds" at trimmed_collapsed_rows.rs:48)
- `mesh::all` `d9_mesh_goldens`:
  - `every_corpus_body_meshes_to_its_committed_digest`
  - `the_corpus_digests_the_same_bytes_at_one_and_four_threads`
- `editor-core`
  `names::emit_sweep::tests::a_loft_with_pinned_corners_is_named_whole`
- `sweep::all`
  `pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`

PR 8720's rows, which pin the refusal on main and turn with this
certificate, are in `sweep::all`
`a_wall_against_itself_at_its_collapsed_side`:
- `a_pinned_corners_wall_refuses_at_its_collapsed_side_at_f64`
- `a_pinned_corners_wall_refuses_at_its_collapsed_side_at_interval`
- `a_lunes_wall_refuses_at_a_collapsed_side_at_f64`

**Trace first:**
`work/embedchart/a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle.md`
has to be traced before this certificate lands. Once the walk no longer
ends at the self-pair's refusal, it reaches two-face cell pairs at the
side that no run has read yet, and that row is a possible false
certificate there.

## A candidate, not a decision

The blow-up at the side. With the side `u = 0` and its vertex `V`:
`S(u, v) − V = u·D(u, v)`, and `D(u, v)` lies in the enclosure of `S_u`
over `[0, u_hi] × [v_lo, v_hi]`.
- **For (i):** a plane through `V` whose normal signs `D·n` apart on the
  two cells parts them everywhere but at `V`.
- **For (ii):** a monotone reading of the blown-up map.

Flaws the sketch must meet (PR 8720's review A):
- (a) The plane goes through the side's stored point `x` (the chart
  singularity's point), not through `V`'s point. The two differ by up to
  the band, so the argument is held over a band-wide strip.
- (b) On the `u_max` side and on `v` sides the factor is `(u_max − u)`
  or `(v − v_side)`, and the sign flips with it.
- (c) Read the map in `(u, D/|D|)`. It is injective where the fan of
  directions does not fold and `u·|D|` is monotone in `u`.
- (d) It has to discharge a whole neighbourhood of the side at shallow
  depth. Otherwise the walk does not terminate: certifying the pair
  outright is self-similar under splits, as PR 8720's certifying mutant
  showed (it did not conclude in 600 s).
- (e) `D` must be bounded away from 0 there. A second-order collapse
  (`S_u = 0` along the side) defeats it.

## Measured: two-face pairs at a collapsed `V` split too (2026-12-07, EMBEDCHART)

From `embedchart/collapsed-patch-rectangle` (PR 8731), probe on
`embedchart/collapsed-patch-rectangle-measure` (MEASUREMENT ONLY):
- `CPR_SKIP_SELF` lets `certify_self`'s `CollapsedChart` refusal certify,
  so the walk goes on.
- `CPR_TRACE` stamps every two-face pair with a collapsed vertex in
  `near`.

With the self-pair let through, **every two-face pair at `V` splits
under `Departure`, and none is certified.** That is 21,019 pairs over
the pinned corner and the lune at f64, in all five poses, each walked
to the pair budget (65,536, or 16,384 on seven poses for memory):
- **wall against wall, sharing `V` alone** (the pinned corner only):
  1,113 to 4,405 pairs a pose. Both are presented with `Zero::None`,
  signed by value only, and `ψ(V) = 0`.
- **cap against wall along a cap edge:** 376 to 808 pairs a pose, on
  both bodies.

The per-pose table is in the EMBEDCHART row
`a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle`.

So a certificate for the self-pair alone does not build these bodies.
It must also discharge **two-face pairs at a collapsed `V`**: the two
walls beside the collapse, which share `V` and no edge, and each cap
against each wall along their shared edge near `V`. Otherwise the walk
still ends at `Split`, then the pair budget, at the gate. This is a
measured fact, not a design. The same blow-up candidate (a plane
through `V` signing `D·n` apart) is the natural reading for the
wall-against-wall pair; it meets flaws (a) through (e) as the self-pair
does.

## Measured on main (2026-12-11, EMBEDWALK)

`mesh` `trimmed::collapsed_rows::a_collapsed_side_is_walked_as_its_unpinned_twins_strut_is_chorded`,
which `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`
carried as a `Budget(Pairs)` refusal on two NURBS walls, now meets
`CollapsedChart` first at the gate's ask: its first three non-embedded
asks are `CollapsedChart` (0.02 s), then three `Budget(Pairs)` on
Nurbs/Nurbs (`embedwalk/umbrella-trace-2-probe`, MEASUREMENT ONLY: the gate's ask logged and passed on main `7a8a776386`, each refused pair traced, each departure split's presentation states named; hosted `probe.yml` runs 48704418242 and 48707744177, slow set, default ε). It is carried here.

## Red on main at its own pin (2026-12-13, from EMBEDSMOOTH's review of PR 9186)

`a_pinned_corners_wall_refuses_at_its_collapsed_side_at_interval`
(`crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs`, slow
set) fails on main `d605af56e6` with `Uncertified { 3, 6, Vertex(1) }`, the
same message with and without PR 9186's `injective.rs`. Seen by reviewer B
of 9186 (`~/.local/share/cad-work/banded-meridian-scratch/review-B.md`), not
bisected. Noted here, not filed again.

## The kernel and closure reds this row holds (2026-12-17, EMBEDGATE's census)

CI's `test (kernel)` job on PR 9553 (run 50141295039, job 154615775132, head `dd8728c2c3`, default ε, `--profile ci`), and its closure job (job 154614330041), red these rows, each with
`CollapsedChart` at the loft's finish ("a face's chart collapses a chart
side to its vertex near a touching pair"). They are this row's:
- `sweep::all pinned_corners_build`, six rows, each at
  `crates/sweep/tests/pinned_corners_build.rs:63`:
  - `the_two_section_wedge_builds_as_its_prism`;
  - `one_corner_pinned_in_a_wedge_builds`;
  - `a_corner_pinned_through_a_cubic_solve_stays_one_point`;
  - `a_corner_pinned_through_three_sections_builds`;
  - `a_foreign_joint_on_a_hinge_builds_pinned_with_it`;
  - `a_hinge_in_its_first_middle_or_last_slab_builds`.
- `sweep::all pinned_corners_at_the_loft_door`, two rows:
  - `a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one` (`:218`);
  - `a_sweep_turning_about_a_profile_edge_builds_its_wedge` (`:736`).
- `editor-core names::emit_sweep::tests::a_loft_with_pinned_corners_is_named_whole`
  (`crates/editor-core/src/names/emit_sweep.rs:1226`, "wedge: the loft
  builds"), in the closure job.

On EMBEDGATE's merge of main into the gate (PR 9689, 2026-12-20), which
takes this row's certificate (PR 9654), at the default ε and dev profile,
eight of the nine pass: the six `pinned_corners_build` rows,
`a_sweep_turning_about_a_profile_edge_builds_its_wedge`, and
`a_loft_with_pinned_corners_is_named_whole`.
`a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`
was still running after 1,020 s, and was stopped. It moved to EMBEDGATE's
`a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge`.
The 1e-6 and 1e-12 legs were not re-run.

## Re-measured (2026-12-20, EMBED measurement lane)

On `origin/main` `faae27bf1b` (near-run in), gate profile (dev,
opt-level 1).

**(1) The witness.** The pins in `sweep::all`
`a_wall_against_itself_at_its_collapsed_side` all pass at ε 1e-9 and
1e-12. `a_pinned_corners_wall_refuses_at_its_collapsed_side_at_f64` and
`a_lunes_wall_refuses_at_a_collapsed_side_at_f64` read
`CollapsedChart` at a NURBS wall naming the collapse vertex, in every
pose. `a_pinned_corners_wall_refuses_at_its_collapsed_side_at_interval`
is still red where its `pinned_red` row holds it: turned, the pole pair
refuses `Uncertified { 3v1, 6v1, Vertex(1v1), Departure }` before the
walk reaches the self-pair
(`work/embedsmooth/the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it.md`).

**(2) What moved.** Nothing on the self-pair. The raising site is the
same: `injective.rs` `certify_self` (≈1541; its `CollapsedChart` return
≈1554). `first_order` (≈20269) raises the same refusal at the departure's
presentation, which the pins do not tell apart. The Interval pin was
added after this row was filed (`b27923ed61`, GREEN).

**(3) Cause.** As filed: no arm certifies a spline wall against itself
at a side its chart collapses to a point, nor a two-face pair at the
collapsed vertex. Not traced further here.

**(4) Class (c), a unit of its own**: a certificate at a collapsed
side, for the self-pair and for the two-face pairs at `V`. The row's
"A candidate, not a decision" (the blow-up `S − V = u·D`) and its flaws
(a) to (e) are where it starts. It waits on no in-flight EMBED unit.
EMBEDCHART's
`a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle`
is to be traced first, as this row says. If the blow-up's admissibility
(flaws (a) and (d)) turns out to need a ruling, it becomes (d).

**Same-base reading against no-run-gate (2026-12-20).** `embed/no-run-gate` head `72682e4ba2` alone, against its merge-base with main, `c91b10709d` (2026-12-13), both in the gate profile with the same scratch probes: the f64 pins read `CollapsedChart` on both, and the Interval pinned corner refuses `Uncertified { 3v1, 6v1, Vertex 1v1, Departure }` on both. The lever is not its cause.

## The two-face half, re-stated (2026-12-20)

At f64 the two-face pairs at `V` already certify on main: since PR 8893
the departure presents a spline wall's collapsed side, and every pinned
corner's wall-against-wall pair and every cap-against-wall pair at `V`
certifies in every pose (EMBEDCHART's row carries the stale note). What is
left of that half is one refusal at `Interval`: the pinned corner's
walls (3, 6) at `V` refuse `Uncertified { Departure }` turned, on
non-dyadic coordinates and mirrored. That is EMBEDSMOOTH's
`the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it`,
a different arm, and not this unit's.

## Built (2026-12-20, `embed/collapsed-side-certificate`)

The candidate, with every precondition a decided check:
- **Cells apart along the side** (`injective::certify_self`,
  `parted_at_collapse`): a plane through the side's point `x` signs each
  cell's `D` one way, `D` being the hull of `S_t` over the cell grown to
  the side, where `S − x = t·D`. Read only for a spline chart with one
  collapsed side at the vertex and no shared edge in the pair
  (`collapse_end`, by `singular_ends`), so `|x − V|` is decided within
  the band (flaw (a)). Where no plane parts them the pair splits, and
  where `S_t` at the side holds zero at the cell's middle
  (`unled_at_collapse`, flaw (e)) it refuses `CollapsedChart`.
- **Cells that meet** (`monotone_at_collapse`, from the meet branch of
  `clearance`): the turn, the determinant of the hulls of `S_t` and
  `S_tr` over the rectangle grown to the side, projected on a plane, is
  decided one sign. For two points of the rectangle, `S(p) − S(q)`
  projected is that matrix, at averages in the two hulls, times
  `(Δt, t·Δr)`. So the face is one-to-one off the side, across a knot
  too, and `S_t` is kept off zero (flaws (c) and (e)). This replaced a
  Gale–Nikaido reading in the fix pass (R1's m4): that theorem needs a
  differentiable map, which a hull across a C⁰ knot is not.
- **Flaw (b)** is not load-bearing: each reading takes its plane and frame
  from `D` itself, so it is even in `D`'s sign. What the side's end
  decides is which way the rectangle grows.
- **Flaw (d)**: both readings settle the PR's own fixtures, which are
  degree 1 across the side, at depth 2 or 3. That says nothing of a wall
  whose `S_t` varies across the side: the sheared wall of the fix pass
  certifies its side's hulls only once they are a quarter of the way to
  its fold (depth 9).
- **Growing the cell to the side** is what puts `D` in the hull, and is
  pinned by
  `a_wall_folding_back_on_itself_away_from_its_collapsed_side_is_never_certified`.
- **Measured:** the f64 pinned corner and lune are `Embedded` in all
  five poses. The pinned corner at `Interval` is `Embedded` as built and
  a hundred units out, and refuses EMBEDSMOOTH's pair in the other three.

