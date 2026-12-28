
**Verdict: APPROVE-WITH-FIXES.** No crossing pair was certified and no turned reading left out or misplaced the face in my own oracles at the three ε. The fixes are a cost regression on some refusals, the slow list, and prose.


## What was run

- **`injective::` at ε 1e-9:** 1,104 of 1,104 pass. A 99-row subset (the turned rows, the horn rows, the repinned rows) passes at 1e-6 and 1.37e-12 too.
- **Presentation oracle** (`r10475-oracle-rows.rs`): random corners of a quadratic spline with a line or a second spline, convex and reflex, with charts at any angle, origins up to 1e4·size away, sizes 1e-3 to 1e3, asymmetric and thin cells, and a triangular hole in a third of cases. Each reading is held to a point-in-polygon truth of my own. About 2,200 corners, some 1,270 turned readings, at the three ε: 0 violations.
- **Pair oracle:** the same corner against a two-line corner on a plane through the shared line, coplanar, folded over or transverse, through `first_order` in both orders. 2,700 cases with 1,217 truly crossing: none certified. It has teeth: 536 non-crossing pairs with a turned side were certified.
- **Mutants, each broken alone:**

| Broken | Result |
|---|---|
| `pair_chart` carried over | 1 row red |
| the stored cell's `Local` kept | 1 row red; my oracles stay green |
| map back by `onto`, or mirrored | 12 rows red, and my presentation oracle |
| sense flipped | 15 rows red; 288 presentation violations; 160 crossing pairs certified |
| *stuck* never taken back | 2 rows red |
| *stuck* always taken back | 6 rows red |
| a horn given a turn | 2 rows red |
| only the `walls` list from the stored cell, `Local` the turned one | nothing red in the 99 rows or my oracles |

## Findings

**MINOR 1. A reflex hairpin of two arcs under about 2° is now split to the depth floor where it was refused at once** (`turned.rs:116`, `:209-222`; sure, run at presentation level, no budget run).
- Two unit arcs leaving a vertex 37° off the chart axis, parted by δ, the face round the outside, 36 halvings from 0.05.
- For δ from 3e-9 to 3e-2 the stored chart says `Structural` at every depth. With this PR every depth says `Local`: the turned chart answers `Local` each time and never reads or types it.
- For δ ≥ 0.1 the turned chart reads it after 2 to 6 halvings, which is the gain.
- `turn`'s horn test only cuts δ·length ≤ ε, so the effect the body describes for a horn remains over seven decades of angle. No such corner is certified.

**MINOR 2. The slow list misses new rows** (`.config/nextest.toml:965`; likely, run on a contended debug build where the listed 2.9 s row took 4.2 s).
- `a_turned_reading_holds_the_faces_own_points_at_every_angle` took 1.2 s; the rule is 0.25 s.
- `a_wall_across_the_run_is_never_in_what_is_read` took 0.40 s.
- Two `…_is_read_whole` rows sit at 0.26 to 0.27 s, borderline.

**MINOR 3. Each turned ask costs the whole boundary** (`turned.rs:130-170`, `:267-269`, `injective.rs:902-921`; likely, inspection).
- `unread_in_chart` clones every rim, the vertex map, the walk and the facts for each cell asked, and `Local::of` scans every edge.
- `turned_at` takes a lock per rim and searches a list that gains an entry for every turned vertex of the face, on every rim. That is edges × corners in memory and per cell on a face with many such corners.
- The body's "no difference that shows" was measured on four asks of one body.

**MINOR 4. In a cell of several vertices a turned reading that succeeds is thrown away** (`turned.rs:215`; sure, inspection). `Some(Ok(_)) => false` computes the cell's presentation and returns `Local`. It is sound, and matches "does not read", but the work is done and discarded.

**NOTE 5. *Stuck* still stands at a horn where a smaller cell reads** (`turned.rs:216`; sure, run; on main too). Two arcs of radius 1e4 parted by 1e-9 rad, a thin convex face: `Structural` in the 13 widest cells, read by the stored chart in every cell under 6e-6. With radius 1 the reading starts only below ε. The body's "a wide cell no longer says…" holds only where there is a turn.

**NOTE 6. Claim 1, no third carry-over found** (inspection, plus the mutants).
- `Facts` and `Tie` hold keys and 3-D vectors; `walk` and `stated` are chart-free; the hulls, `loops`, `closes` and `corners` are cleared; `Form` images are in space.
- `near_edges` and `near_vertices` do stay the stored cell's. A shared edge that only the turned rectangle reaches is then read as an unshared wall. I think that can only withhold a certificate (unsure).
- `PlaneImage` reuse is guarded by `ImageOf::is_of`, which compares the turned frame's bits, so the vertex key is cost only.

**NOTE 7. Claim 2, consumers of the map** (inspection).
- `clip_to_cell`, `chart_side`, `on_side` and `jet_on` go through the map.
- `face_side_of` returns the whole rectangle off `Map::Chart`.
- `shared_normal` (`injective.rs:6588`) evaluates the stored surface at a turned chart point. That is harmless only because a plane's normal is constant.
- `plane_part_corners` can now receive a turned presentation.

**NOTE 8. Dispatch corrections.**
- "Asked only where there are no such visits" is looser in the tree: `visited_alone` is also `None` where a visit does not read, or where an edge at the vertex is shared. `turn` then withholds unless exactly two rims end there.
- A plane's frame is always orthonormal, so "a chart whose axes aren't unit or square" has no case.
- `posed: false` is right: every image is derived in the turned frame.
- Both of PR 11539's corners are read rightly: their two rows pass at the three ε and go red under the map and sense mutants.

**NOTE 9. Body.** "Needs #10603" is stale: it is merged and in this tree.

## Ratings

- **Idiom and structure: 3.** `turned.rs` is small and legible, but it copies `posed_boundary`'s field list and adds a lock and a nested, never-used list to `PlaneImage`.
- **Test quality: 4.** Every mutant I ran went red but the `walls`-only one; the rows draw their own truth. `turned > 15` of 108 is weak.
- **Honesty of docs and comments: 4.** Unsound gaps are named plainly; the *stuck* headline and "no difference that shows" overreach.

## Style

Exercised Q1 to Q8. The two that matter most are marked.

- **(most) Q1, `turned.rs:130` against `injective.rs:10415`:** two hand-written lists of what does not carry into another chart. A third chart makes a third. Sure.
- **(most) Q2, `turned.rs:130`:** "the compiler asks" covers top-level fields only. `walk` and `facts` are cloned whole, so a chart-bound field added inside `Facts` would pass. Likely.
- **Q1, tests:** `presented` (`rows.rs:97`), `at_corner` (`turned_corner_rows.rs:34`), `on_floor_by_its_chart` (`injective.rs:43721`), `on_floor` and `at_spline_corner` each build a `Piece` slightly differently: some use `Local::of`, some a hand list and a dummy ball. Sure.
- **Q1, `turned.rs:281`:** `walls` and `piece.local` are two spellings of what is in reach; the row guards one. Likely.
- **Q3, `rows.rs:420`:** `turned > 15` passes if most readings vanish. Sure.
- **Q3, `rows.rs` `within`:** a fixed slack of 1e-12 whatever the scale. Unsure.
- **Q4, `crates/topo/README.md:1069`:** "Where none could, it refuses at once" is weaker after finding 1. Likely.
- **Q5, `injective.rs:44971`:** `a_row_with_no_form_past_its_vertex_at_a_reflex_corner_is_stuck` now asserts that the corner is read. Sure.
- **Q5, `turned.rs:178`:** "for `unread`: the cell holds one vertex…" does not parse. Sure.
- **Q6, sweep test `:171`, `:187`:** "55 to 157" and "127 to 843 splits" are guarded only by `< 200` and `< 1000`. Likely.
- **Q7, `turned.rs:244`:** `over` matches the plane frame again after `present` did; that arm cannot be reached. Sure.
- **Q7, `turned.rs:187-222`:** `asked` and `stuck_too` re-derive what `alone` knew. Unsure.

## Not checked

- The sweep body row and its split counts, the gates, clippy and the doc gate.
- Mutants for float axes, turned-first and images.
- A pair-level budget run for finding 1, and a timing for finding 3.
- An edge the face uses twice, beyond reading that `present_curved_as` refuses any rim with two uses.
- Cylinder or spline partners, and a partner sharing the spline edge.
- Holes that only the turned rectangle reaches: my oracle did not catch the `Local` mutant, so only the PR's row covers that.
- The full `injective::` set at the other two ε.
- Every reader below `graph_read` line by line.

