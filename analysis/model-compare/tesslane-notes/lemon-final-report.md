thin-lemon-band — FINAL REPORT. Head 5b65b270be on tesslane/thin-lemon-band (base main 48454945ffc). PR 7615 not merged in (you said its head isn't up).

BUILT, per ruling item
1. Floor (curved.rs): tessellate_curved reads `one_meridian` off the polygon (a pole entry on row v0 AND on row v1, AND a non-pole id the walk places at two UVs via cdt::ids_at_two_uvs); grid_counts takes it and, after the arm match, floors nv at 2 through `meridian_rows`, whose doc is the one-sentence condition by purpose (a wrap strip with both rows singular has every boundary point on one meridian, so no interior row ⇒ no triangle). grid_counts' doc names the new argument. The two in-file grid_counts test calls pass `false`.
2. Wrap edge at its fewest chord points: unreachable. chords::short_loop_floors raises a loop whose traversals draw <3 points to ⌈3/k⌉ chords per edge; the lemon's loop is one edge walked twice (k=2) → 2 chords → one meridian chord point always. A meridian split into several edges draws ≥3 without a floor and still has a mid vertex. So the (apex, apex, row point) cell can't be built through a door; no row added.
3. Trimmed spindle: unreached. Lemons (−9.9999,10), (−0.99999,1), (−0.999,1) subtracted by a tilted plane slab and by a rod: all six refuse at the operand gate, CurvedPairUnsupported{OperandGate, Spindle, Plane}. Evidence appended to work/tesslane/no-door-builds-a-trimmed-spindle-face.md (open, P3), plus a note that the trimmed lane has no such floor, so its first fixture should include a two-apex strip under its lattice step.
4. Mutants (each run, each red only on its row):
   M1 floor removed (meridian_rows → nv): a_thin_lemon_meshes_closed_wound_and_within_delta reds with the census's stop "chord segment Some((0, 2)) is an edge of 0 face triangles", at ε default, 1e-6 and 1e-12.
   M2 the wrap fact dropped (both rows singular alone): a_thin_lemons_lune_and_half_take_no_row reds: "the lune, R −0.99999, r 1: the band took a row".
   M3 the both-rows fact weakened to one row: same row reds: "the half lemon …: the band took a row".
5. Scales: the witness reads (R,r) = (−0.99999,1), (−9.9999,10), (−4.9999,5), (−0.09999,0.1) at δ = 10h, 2h, h/2, h/5 (h = half-length) and asserts ≥2 scales read. Typed door refusals are skipped loudly on stderr (profile door: sagitta in band at ε 1e-6 for r=1 and r=0.1). The condition row tries r=1 first, then r=10 where a door refuses r=1 (profile door at 1e-6; at 1e-12 revolve refuses the r=10 lune by a rung-3 certificate, so r=1 comes first, which also keeps the row out of a 1.7 s refusal).
6. "Nothing pinned moves", as run: see below. No golden, digest or count moved; nothing re-baselined.

ROWS (crates/sweep/tests/the_football_revolves.rs)
- a_thin_lemon_never_meshes_as_ok → a_thin_lemon_meshes_closed_wound_and_within_delta: check_mesh, check_winding, 15 barycentric samples per triangle within δ+ε of the closed-form lemon. Breaks if the band takes no row (census stop), or if a triangle leaves the surface by more than δ. Mutant M1.
- NEW a_thin_lemons_lune_and_half_take_no_row: a lune (θ 2: two meridians, two apex rows) and a half lemon (wrap meridian, apex row + rim) at δ 10h; the band's triangles use only boundary chord points. Breaks if a non-wrapping strip or a single-singular-row strip takes the row. Mutants M2, M3.
- Timings alone: witness 0.03 s; condition row 0.17–0.19 s (0.26 s once at ε 1e-12 in a parallel run). Kept in the fast set; if the hosted gate scales it past 0.25 s it goes into the ci filter.

RAN (local, this tree, CARGO_TARGET_DIR=/home/user/lemon-target)
- cargo fmt --check: ok. clippy -p mesh -p sweep --all-targets --all-features -D warnings: clean. scripts/run-gates.sh: all OK.
- mesh full suite incl. slow set (curved.rs unit tests, d9_mesh_goldens): 581/582 pass. The one not run is quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale (known slow, listed in nextest.toml at 85 s). After 36 min on the dev profile I killed my own PID. It meshes no two-apex wrap strip (a ball face has nv ≥ 4).
- sweep --profile ci: 3046/3046 pass. the_football_revolves.rs every row incl. slow: 16/16 pass.
- The two new rows at ε 1e-6, 1e-9, 1e-12: pass.
NOT RUN: the sweep slow set beyond the football file; demos/tour, demos/wild (no public signature changed); render; the nightly ε rows of other crates. Hosted CI is the record.

CLASS SWEEP (§5), pattern = an axis count of 1 that empties the interior grid where the boundary alone yields no keepable triangle, per grid_counts arm:
- Spindle: fixed (two apex rows + wrap).
- Sphere: two pole rows always span π > the angular cap ⇒ nv ≥ 4; the floor covers it regardless.
- Torus: no singular row.
- Cylinder, cone: nv=1 by theorem, two rims or one apex + rim: fans.
- One singular row + rim (ball cap, half lemon): fans, measured Ok.
- Non-wrapping two-apex strip (lune): triangles across the two meridians, measured Ok (the coincident-end floor gives each meridian a mid point).
- Blind spot: the trimmed lane's lattice (trimmed::lattice_candidates), unreachable for a spindle by any door; filed as above. Measured table (all closed and wound after the fix; before it only the full lemons with vspan ≤ lv panicked): lemons at 4 scales, lemon lunes θ 0.5/2/4, ball r 1e-3/0.1 whole and lune, ball caps of sagitta 1e-3/1e-5, torus band h 1e-3/1e-5, cylinder and cone slivers h 1e-3/1e-5, each at δ 1…1e-3.

FILED: nothing new. Evidence added to work/tesslane/no-door-builds-a-trimmed-spindle-face.md. Unit status → review. work.py lint ok.

PR BODY
---
**A thin lemon's band meshes: a wrap strip with both rows singular takes an interior row**

Closes `work/tesslane/a-thin-lemons-one-band-meshes-no-triangle-along-its-wrap-edge-and-trips-the-chord-census.md`.

### What was wrong
A lemon revolved full is one spindle band whose two sides are its one wrap meridian and whose two rows are its apexes. Where the band's angular span is under the spindle's lattice step, `grid_counts` gave `nv = 1`, the interior grid `1..nv` was empty, and every boundary point lay on the meridian. At (−0.99999, 1), δ 1e-2: the polygon is 6 entries (apex 0, chord point 2, apex 1, each at u = 0 and 2π), and the CDT's four triangles (2,0,0), (2,1,2), (1,1,2), (2,2,0) each repeat an id and were all dropped. The patch was empty, and the chord census stopped on the wrap edge's segment (0,2): a panic on a valid body. Measured at every scale where vspan ≤ lv: (−0.0999, 0.1), (−0.09999, 0.1), (−9.9999, 10), and (−0.99999, 1) for δ ≥ 1e-2.

### The fix
`curved::meridian_rows` floors `nv` at 2 for a strip that wraps (a non-pole id at two UVs) with a pole entry on both rows. It is applied in `grid_counts` after every arm, the row analogue of `pole_columns`. The row puts `nu − 1 ≥ 7` points off the meridian, the face certificate still reads each triangle against δ, and the census is unchanged (#884's ruling stands). It needs no change in tessellate.rs, join.rs or chords.rs.

### Why both facts
- A lune's two meridians are distinct curves: the CDT keeps triangles across them (2 at nv 1), measured closed and wound.
- A half lemon has one apex row and a rim: the apex fans to the rim's chords.
Each fact has a row that reds when it is dropped.

### Rows
- `a_thin_lemon_never_meshes_as_ok` → `a_thin_lemon_meshes_closed_wound_and_within_delta`: four scales, δ from 10h to h/5; checks closed, wound, and sampled distance ≤ δ + ε. Red with the census's stop if the floor goes.
- `a_thin_lemons_lune_and_half_take_no_row`: red if the floor reaches a non-wrapping strip or a single-singular-row strip.

### The join
On the full lemon there is one face and no chord between two faces, so the pair trigger cannot fire. On the lunes no band triangle has all corners toward one neighbour. The census returned no split in every case measured.

### What moved
Nothing pinned. Every face the floor changes panicked before. mesh's full suite (goldens included, one known-slow row not run locally), sweep's ci set and every row of the_football_revolves.rs pass.

### Class sweep
The per-arm hit list above. Blind spot: the trimmed spindle, unreached by any door (operand gate); evidence added to `work/tesslane/no-door-builds-a-trimmed-spindle-face.md`.

### Wrap edge at its fewest chords
`chords::short_loop_floors` gives the one-edge, two-traversal loop two chords, so the meridian always carries a chord point. A one-segment wrap edge is not buildable.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1EUt5vniYN9ZbZbVH
---
