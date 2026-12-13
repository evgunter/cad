# Review: corner-unshared (PR 9076), single FULL

Reviewed at the frozen head `0897c2c449`, base `embed/corner-order-up` (`42d8d1c18d`).
Unit: `work/embedcorner/a-plane-corner-is-read-whatever-the-pair-shares.md`.

**Verdict: APPROVE-WITH-FIXES.** MAJOR 0 · MINOR 5 · NOTE 5.

The new readings are sound as far as I could break them: the region is the base's and reads nothing of the share, and each zero the share names is one `sign_on` already argues. What is owed is on the test table, the PR body and the rows, not the production code.

Artifacts are in `review/corner-unshared/`:
- `probe-rows.patch`: my probe rows, against the frozen head.
- `probe-head.txt`: their output at the frozen head.
- `mutants-M6-M7-M11.txt`: the `injective::` suite with M6, M7 and M11 applied together.
- `seam-probe.patch`, `seam-merged.txt`: the horn probe on this head merged with PR 9069's head (`2bf79fe077`).
- `join2_r1-gate-head.log`, `join2_r1-gate-base.log`: the gate log of the `join2_r1` witness, re-run here.

## What I executed

| run | result |
|---|---|
| topo lib at the head, full | 4,125 pass, 7 fail, 2 slow rows still running when I wrote this (`revolved_notch_bodies::…refused_in_every_pose`, f64 and Interval, over 20 minutes each in a debug build) |
| the 7 failing rows, on the base | all 7 fail |
| `injective::` + `tied_vertex` + `tier3` on head ⊕ 9069 | 682 pass (679 plus my probes) |
| `injective::` with M6 + M7 + M11 applied at once | 587 pass; only my 2 probe rows red |
| `join2_r1` witness, gate log, frozen head + instrument | 213 asks, identical to the PR's row and counters |
| `join2_r1` witness, gate log, base + instrument | 213 asks, identical to the head's ask for ask |

The instrument is the probe branch's four MEASUREMENT ONLY commits, cherry-picked onto the frozen head (one line fixed for the `Apart` → `Nothing` rename) and the first three onto the base, in scratch worktrees that are not pushed.

## Claims

### 1. Each new reading is sound — HOLDS (likely)

**The region reads nothing of the share.** `present_plane_corner`'s argument uses `piece.local`, `corner_reach`, `leaves_line` and `walls_read`. None of them takes `near_edges` or `near_vertices`, and nothing assumes the partner holds the line or lies across it. The order-two step's concessions (`on_vertex`, `SELF_INTERSECTION_CORNER_DEPTH`) are stated against the face's own boundary, so they carry over unchanged.

**Each zero is one `sign_on` already argues.**
- `Zero::Through(YLo, line, v)`: read only under a separator holding the line's whole line (`on.holds(a, true)`; `Along::of` gives `whole`), and only against a partner whose zero is nothing or `v` (`through_read`). Here the premise is stronger than `zero_of`'s: the face's points on `y = 0` in `R` are the line edge's.
- `Zero::Point(XLo|XHi, YLo, v)`: both axes must leave the corner to one side over all of `R`. That is a derivative reading over the rectangle and rests on nothing about the face.
- `Zero::None`: read by value over `R`. A shared vertex that `R` holds but the cell's near set does not is unnamed, so it costs a reading and cannot forge one (`zero_of`'s "a loose vertex adds a zero and never forbids one").

**Cells built** (`probe-head.txt`, all on the PR's tangent fixture):
- vertex inside the cell: `Through`, at every cell size from 1e-1 to 1e-12 and four placements;
- vertex outside, cell short of it along the line: `Point(XHi, YLo)`;
- vertex outside, cell past it along the line's continuation: `Point(XLo, YLo)`;
- cell touching the vertex exactly (`v.0 = 0`): `Point(XLo, YLo)`;
- nothing shared, vertex outside the cell either way: `Zero::None`, `R` widened to hold the vertex;
- another shared vertex near, or two: `Local`, no corner.

**Not executed:** a pair-level cell where nothing is shared and a partner crosses the line. I read it instead: the zero is `None`, so `sign_on` needs one strict sign of `ψ` over `R`, and on the distance path the part is a superset of the face's part of the cell (`plane_part_corners`), so a crossing partner is not parted. Confidence on that sub-case: likely, by reading alone.

### 2. The quadrant is asked first — HOLDS (sure)

`after_quadrant` takes the line only on `Some(Err(Local))` or `None`; `read => read` leaves a `Structural` quadrant standing.
- **Quadrant decides, line would answer differently:** the convex corner at a vertex alone. The quadrant gives `Point(XLo, YLo, v)` on its own frame; asked directly, the line gives `Through` on `x = (0.98, 1.02)`. Both are sound regions, and the quadrant's is the tighter. I found no corner where one reads and the other contradicts it.
- **Quadrant refuses not-`Local`, line taken anyway:** not found. A reflex corner at a vertex alone is `Structural` from the quadrant, and the line asked directly is `Structural` too.
- **M11 is pinnable, and it is not `Local` both ways.** At a transverse reflex corner with nothing shared (`quarter(segment(20, [3, 1], (2, 0), (1, 0)))`), `present_plane` answers `Local` at the head and `Structural` under M11. See MINOR 1. In production `OnShared::Nothing` is reached through `plane_part_corners`, which drops the refusal with `.ok()`, so the type is likely unobservable there (unsure: a face against itself may reach `departure` with nothing near).

### 3. No verdict moves, and the readings are reached — HOLDS (likely)

- **Re-run:** `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound` at the frozen head with the instrument: 213 asks; 177 Embedded, 2 Crosses (`9v1/10v1`, Plane/Cylinder, d = 1.16e-13), 18 `Departure` at an edge, 16 at a vertex, no `Budget`. The counters sum to 452 / 3656 / 128 / 586. All of it matches the PR's row.
- **Base side:** the same test on the base with the instrument (less the counter commit): 213 asks, the same tally. Compared position by position on face count, verdict, pair and surface kinds, the two logs are identical (`diff` empty).
- **Is an unchanged verdict plausible?** Yes. On the distance path a part only tightens a hull, and the asks that end `Embedded` already did. At a vertex alone the asks that now read still end at `Departure@vertex`, which is what the fork expected: report C says "It will be presented; whether anything then parts it is unknown", and B says these "may part only at order two between the two faces". So "presented, not parted" is the fork's expectation and not evidence that the reading is loose.
- **What the counters also show** is in MINOR 3: most unshared line-corner asks still refuse, untraced.

### 4. The unpinned mutants — FALSIFIED in part (sure)

Both branches are reachable, and all three unpinned mutants red against rows I built (`mutants-M6-M7-M11.txt`).
- **M7 needs no mirrored fixture.** The PR says its fixture "would need the line leaving the vertex with the arc bending onto its side". On the PR's own fixture the vertex is the line's last end (`vx = 1`), so a cell past the vertex along the line's continuation (`v: (0.001, 0.02)`, vertex alone) has `x.0 == vx` and reads `Point(XLo, YLo, v)`. Under M7 it reads `Through`.
- **M6 is reachable.** `chord`'s fixture (E, O, W) with ties at both ends, through `present_plane_corner`: at `Read` the zero is `Side(YLo, [E, W])`; at `Alone` and `Nothing` it is `Local`. Under M6 both unshared corners answer `Side(YLo, [E, W])`, naming two edges the pair does not share.
- **M11:** claim 2.

### 5. The seam with PR 9069 — HOLDS (likely)

- **Textual:** the two heads merge with no conflict, in either order.
- **Behaviour on the merged tree** (`seam-merged.txt`, 9069's `plane_horn` fixture through `present_plane`):
  - a horn tied toward the face at a vertex shared alone: the quadrant is `Local`, the line reading is taken, 9069's `lens_leaves` decides the side from the tie, and this PR's match names the zero: `Through(YLo, E, V)`;
  - the same with nothing shared: `Zero::None`;
  - tied away from the face, or no tie kept: `Local` at both.
- **Decided twice, or falling between?** Neither. The side is decided once, by 9069 (`tied` then `lens_leaves`, else `leaves_line`). The zero is named once, by this PR. A horn the tie does not decide has no `run_from_line` fallback off a shared line, as for any unshared corner.
- **Merge order:** either is safe. The second to merge owes a row for the combination, since neither PR pins it: 9069's horn rows are at `OnShared::Read`, and this PR's rows carry no tie. `seam-probe.patch` is that row in probe form.

### 6. Row 1's closure — HOLDS, with a caveat (likely)

- **The witnesses refuse on neither side:** true on what I re-ran (`join2_r1`: no `Budget` on base or head). The two box tests I did not re-run.
- **Closing on the stacked branch is right**, since the base is where the asks stop refusing; on main they read `Crosses` (the P0 row). The closure reaches main only behind EMBED's unit.
- **Caveat:** "refuses on neither" is weaker than it reads. The row's own witness asks now end earlier, at `Embedded`, `Crosses` or `Departure`, so they no longer show whether the cell gets a part. The fixture row and my cell-scale probe do show it for the bends-onto geometry. See MINOR 3.

### 7. The rows filed and pruned — HOLDS (likely)

- **EMBEDCHART row:** each statement checks against `reading_in` at the head: `Reading::Line` is reached only at `Read`; `Alone` gets `plane_line`, then `alone_run`; `Nothing` gets `plane_line` alone. One sentence is loose: "at `OnShared::Nothing` it gets nothing, so `plane_part_corners` is `None` off a plane in any case" joins two true facts with a "so" that is not there, since `plane_part_corners` refuses off a plane by its own gate.
- **EMBEDWALK prune:** the pruned trigger is the row this PR closes, the remaining `blocked_on` row is open, and `work.py lint` passes. The dated section's numbers are the PR's inflection-ruling row, which I did not re-run.

### 8. The base's reds are the base's — HOLDS for what is listed; the list is short by one (sure)

- **The 7 topo lib rows:** all 7 fail on the base (run here), and the same 7 are the only failures in the head's full lib run. Two I read: `the_public_surface_door_is_read_only_outside_the_crate` names `one_record_rows.rs`, and `no_file_outside_the_mint_pins_a_chart_branch` counts 2 in `ops_gate_finding_set_rows.rs` against a pinned 1. Neither file is in this diff.
- **The four 1e-6 rows:** CI's `test (kernel)` on the frozen head reds exactly those four, and PR 9069's CI reds the same four. This PR's own rows pass at 1e-6.
- **The endpoint census:** not re-run. The diff's one endpoint read is in a test, as the PR says.
- **Missing from the list:** `closure tests (outside the gate)` is red on the frozen head: `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop` ("the tour builds 1 stop(s) the north-star audit has no row for: clevis"). PR 9069's closure job reds the same row, so it is the base's. See MINOR 4.

## Findings

### MINOR

1. **Three mutants are left unpinned that rows can pin** (claim 4; sure). M6, M7 and M11 red nothing in the PR's table. `probe-rows.patch` holds a row for each, and the PR body's reason for M7 is wrong.
2. **The unit's step 1 is narrowed, and the narrowing is not scheduled** (likely).
   - The unit says: "Choose the edge to read from geometrically: the one the other bends onto". `corner_of` reads the straight wall always.
   - So a straight corner whose arc bends off the line's face side is read by nothing at either unshared share, at any depth. The new row pins that as expected (`got.is_err()`), and `after_quadrant` leaves it `Local`, so the walk halves on it to the floor.
   - Design report B wanted that case "read as one run through the vertex, as today". No row under `work/` schedules it: the EMBEDCHART row is about curved charts.
3. **Most unshared line-corner asks still refuse, untraced, and row 1 is closed over them** (likely). By the PR's own counters, with nothing shared the line reads 82 times and refuses 1,280 on the inflection ruling, and reads 128 and refuses 586 on `join2_r1`. At a vertex alone on `join2_r1` it reads 452 and refuses 3,656. The PR does not say which refusals are cells too large, which are MINOR 2's bend-away corners, and which are something else. The closed row's "is now presented" holds for one geometry.
4. **A red CI job is not in the PR body** (claim 8; sure). The closure job's north-star row is the base's, but the body's list of base reds omits it, and the bot's comment on the PR asks for it to be read before merging.
5. **Prose that cited the old premise is now false** (sure for the first, likely for the rest). These are instructions other code relies on, not decoration.
   - `present_corner`'s doc, "At a vertex the pair shares alone … this is the one reading, or the run below" (`injective.rs:10725`): a plane's line reading is now a third.
   - The same doc's conclusion, "its points on `E`'s line or graph lie on `E` itself, the shared cell" (`injective.rs:10700`): `E` need not be shared.
   - `Zero::Through`'s doc, "the one clip of a chart presentation the vertex lies on ([`zero_of`])" (`injective.rs:2558`), and `Zero::Point`'s list of what its sides are (`injective.rs:2554`): `present_plane_corner` now mints both, on an affine corner presentation.
   - The doc rotted while the code stayed right, in each case.

### NOTE

1. **The pushed probe branch is not the frozen head** (sure). `embedcorner/corner-unshared-probe` sits on `49cc2aa422`, three commits before the head. The production difference is the `Apart` → `Nothing` rename and the plane test dropped from `line_unshared` (the PR's M12), which I checked is equivalent: off a plane, `reading_in` gives a chart-straight read edge no reading at `Alone`. My re-run at the frozen head gives the PR's numbers.
2. **`join2_r1` reads `Crosses` at d = 1.16e-13 on a body its test builds SOUND** (`9v1/10v1`, two asks; sure that it is logged, unsure what it means). It is on base and head alike and is not this PR's. I did not find which row owns it.
3. **The base's red rows are filed on 9069's branch only** (sure). `work/embed/the-corner-order-up-branch-reds-four-presentation-rows-at-1e-6.md` and `…-moves-the-endpoint-census.md` arrive with 9069. If this PR merges first, its body is the only record until then.
4. **`Run` and `Both` share `Read`'s arm in the zero match** (`injective.rs:12557`; unsure). Neither reaches `present_plane_corner` today. A `Both` corner arriving there would be handed a side naming one of its two shared walls and no refusal.
5. **The seam's row** (claim 5) is owed by whichever of the two PRs merges second.

## Style

Questions exercised: Q1 (prose sweep and a predicate sweep over the touched functions), Q2, Q3, Q4, Q5, Q6, Q7. **Q8 not exercised in full:** `injective.rs` is 57,314 lines and I read about 6,000 of them, the functions on the path from `curved_walls` to `sign_on` and their consumers; I did not read the file end to end.

- **The fix mints the shape it closes** (`injective.rs:8192`, `:10818`, `:12493`, `:10948`; likely). The unit's sweep shape is "a corner reading chosen by what the pair shares". After the PR, `curved_walls` picks the order of the two readings by `c.on`, `present_corner` picks the `run_from_line` fallback by `c.on`, `present_plane_corner` gates the lens by `c.on`, and `reading_in` returns early on `c.on == Nothing`. One cell of one face still gets a different region reading at each share. The PR body names two of these and argues them. I would look next at `present_line_corner` and `present_curved`'s corner path for the same.
- **Two selectors of one corner kind** (`injective.rs:11083`, `:12706`; likely). `plane_line` and `vertex_corner_in` each ask for a straight edge beside a curve with one use whose chart curve is harmonic or enclosure-read. `after_quadrant`'s order rests on the two admitting the same corners, and nothing says so or holds them together. The constants grep found the pair (`h.harmonic().is_some() || h.is_enclosed_only()` twice); no prose discloses it.
- **"The read edge is a line" is asked four ways on one path** (`injective.rs:10640`, `:8220`, `:11090`, `:12398`; sure). `corner_of` tests the carrier's kind, `line_unshared` and `plane_line` test `is_curved` on the chart, and `present_plane_corner` filters the carrier again. On a plane they agree but for an edge with no arc. On a curved chart they differ (a parallel is chart-straight on a curved carrier), which is where the EMBEDCHART row will be built.
- **`line_unshared` answers more than its name** (`injective.rs:8214`; likely). At `Nothing` it is `true` for any corner, two curves included. The doc calls it "a line corner whose line the pair does not share".
- **`after_quadrant` drops a refusal's type** (`injective.rs:8242`, `:8245`; unsure). Where the quadrant is `Local` and the line's refusal is `Structural`, the cell stays `Local`. I could not build that case: every reflex corner I tried is `Structural` from the quadrant first. If it exists, the cell halves to the floor where a typed refusal was available.
- **A row's name no longer says what it pins** (`injective.rs:33318`, `a_planes_corner_at_a_vertex_alone_is_its_quadrant`; sure). Two of its five cells are now read by the line, and its doc says so; the name still says quadrant.
- **The bend-away leg passes on any error** (`injective.rs:30886`; likely). `got.is_err()` cannot tell the intended refusal from a broken fixture, and it is the leg that pins MINOR 2's narrowing. The earlier form of the assertion (`!matches!(… line_read(q))`) was weaker still. Both refusals are `Local` here, so the type could be asserted.
- **A justification longer than its code** (`injective.rs:8229`–`8248`; unsure). `after_quadrant` is eight lines under eight lines of doc, and the sentence "as before the line read it" explains the code by the diff, which the doc will outlive.
- **`OnShared::Nothing`'s doc says "on the distance path"** (`injective.rs:10411`; unsure). That is where it is reached today, by `plane_part_corners`' empty near sets. `corner_of` itself tests only that both near sets are empty, which a face read against itself may also satisfy.
- **Taste** (`injective.rs:8192`–`8196`; unsure). For a shared corner `quadrant()` is always `None`, since `alone_pair` refuses a near wall. So the two arms differ only in whether a refusal of the corner reading stands. I would have written one order and said that.
