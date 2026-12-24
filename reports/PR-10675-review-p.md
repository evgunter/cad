# Review `p` of PR 10675 at `24c96acb5853b07d231479e817556b1ed21b423f`

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: a wall island can be read the wrong way round, on a chord that the join then mints, where main refuses. It is confined to how the closing section is placed. The reader, the bound `c`, the wave's arithmetic and the bodies I built all held.

Rows: branch `scalar/review-wall-turn-p`, commit `8d4b8fd67` (two rows, both red at the frozen head). Commit `aa8845553` is my body probe, not to be kept.

## Findings

**1. MAJOR, DEMONSTRATED, sure. The closing section is laid from the run's end vertex and not where its plane is, so the turn read can be the opposite of the turn of the chord that is minted.**
`chord_join.rs:3956` drops the plane's point (`(_, normal)`), and `loop_winding/wall.rs:346` starts the wave at the run's end. An end may stand up to ε beside the section, and the join's certificate allows that. On a flank of slope S, that sideways ε moves the whole laid curve about ε·S along the axis. Where the section has a crest between its two ends, the laid crest stands that far from the real one.
- Row: `boolean::join::folded_run_rows::a_wall_islands_turn_is_the_minted_chords`. Unit wall, ε 1e-9. The closing plane is tilted 1e-4 from the axis, the ends are 1e-2 either side of its crest (S = 100) and stand 0.5ε beside the section. The run goes over a crest 25ε above the section's.
- `ring_run_turn` answers `Encloses { ccw: true }`. The turn owed is clockwise.
- The same row mints the chord through `ChordJoiner::{plan, segment_curve, join}`. It certifies, and its crest is the plane's to within 0.1ε. So the kernel would build a face from the wrong order.
- With the ends exactly on the section, both cases read right.
- On the merge base the same row gives `JoinDesync` in all six cases. The old code took the constant `k` from the plane's origin. So a refusal has become a wrong answer.
- Reach: I have no whole body that shows it. It needs a steep flank (S of about 5 and up), a crest in the closing arc, and ends that are on the plane by tolerance and not by construction. My shallow-slab bodies, shifted by 0.7ε, refused before they reached the reader, on both trees.
- Under a trial change that places the wave by its plane and joins it to the two vertices by chords, this row and row 2 go green, and so do all of `folded_run_rows`. That change was crude: its zero-length extra sides turned three `wall_rows` red (names in the refusal, and the search), so it is evidence about the cause and not a patch.

**2. MINOR, DEMONSTRATED, sure. The area is held against too short a perimeter where the closing is steep, so an island that a movement reverses is read.**
The closing side is charged the wave's length between the two azimuths. The gap from the wave's end to the vertex is charged nothing (`area_and_length` takes `term.length` alone). For an edge's own image that gap is ε or so. For a steep closing it can be the whole edge.
- Row: `loop_winding::wall_rows::a_steep_closing_is_charged_its_whole_length`. A strip 1.2ε wide and 0.05 long, closed by a plane tilted 20ε that holds both corners to 0.5ε. Measured length 0.0500024 where the real one is 0.1000024. It reads `Ok(Positive)`, and bringing each long side in by 0.999ε reverses it.
- The sign given is the loop's own, so this breaks the promise and not the answer. Bodies are kept from it by the 10ε limits on edges and necks. It has the same cause as finding 1.

**3. MINOR, DEMONSTRATED, sure. The promise row cannot see findings 1 or 2.** `Island::closing` always builds a closing plane that passes exactly through the two corners, so the row moves points off the wall but never off the closing plane. At 12 times its depth on two seeds it stays green. The PR's table also says that reading the closing as a chord reddens the promise. When I changed the closing alone, it reddened `a_sections_area_and_length_are_its_own` and `the_islands_no_movement_reverses_are_read`, and the promise stayed green.

**4. MINOR, DEMONSTRATED, sure. The direction of an image's azimuth is unpinned.** With `l.x.abs()` in place of `l.x` (`wall.rs:325`), 157 of 157 rows pass (filter below). Every tilted fixture has winding +1 and is reversed by `plus`. A section ellipse about the reversed axis has winding −1, and a wrong sign there lays the edge the wrong way round the wall. I did not run this mutant against `sweep`.

**5. NOTE, DEMONSTRATED, sure. Three more mutants stay green on the same 157 rows.**
- `dropped` passed as 0 to `Region::of`: the `π·ε²` for each edge left out is not held on a wall. The spur row reads `measure()` and not the turn.
- Sides run between the row's own image ends and not the vertices' chart points: the choice that `work/charttail/four-readers-…` is told about has no row.
- `l.y` dropped from the wave: no fixture has a linear height on a curve that is no coordinate line. If no body has one either, the third coefficient of `height` is unused.

**6. NOTE, DEMONSTRATED, sure. `LoopTurnWhy::Narrow` cannot be reached by a body.** A profile circle of 1ε is refused as nonpositive, and 2, 5 and 9ε escalate at `PathCircleRadius`; 11ε escalates at `ArcDiameterClearance`; 20ε builds. `Radius` itself is minted only when decided positive on the band. So a public variant, a lever sentence, a decision, a DESIGN sentence and a route row describe a state that only a unit row makes. As a guard it is right, since `c` needs it.

**7. NOTE, DEMONSTRATED, likely. The later refusal is no more use to a person than the one it replaces, and no less.** Before: "which way a ring run of the section winds is undecided: margin … lies inside the ambiguity band". Now: "the Boolean's result is not a finished body, so no body is returned: a solid's volume could not be computed to check that it is not inside-out: a face's contribution is undecided". Neither names a place or a remedy, and the second no longer mentions a ring, a width or the tolerance. Unit 6 owns the cause. The sentence itself has no row that I found.

**8. NOTE, DEMONSTRATED, sure, pre-existing and off target.** The shallow slabs give 20 `classification invariant violated` refusals, the same on the merge base and here (12 "a line whose ends straddle a plane face's plane", 8 "germ record without a clean In/Out transition"). These are defect refusals on ordinary input and look worth a row. Reproduce with `shallow` in the probe.

## Claims

1. **The bound on a movement: held.** My derivation: a point at `ρ ≥ R − ε` that moves `a < ε` across the axis turns by at most `asin(a/ρ)`, so its image moves at most `R·a/√(ρ² − a²) ≤ a/√(1 − 2ε/R)`. Laid out at `c`, the image moves at most `√(a² + b²) < ε`. The area's half needs only that the movement on the layout is under ε and that perimeter and area are both taken there, so it goes through, apart from finding 2. "Within ε of the wall" is what vertices on a face and certified edges are held to; I checked that by reading, not at every site.
2. **No island is read wrong: falsified** (finding 1; finding 2 for the promise). For loops whose closing passes through their corners I found none: two promise runs at 12 times depth, and the bodies under claim 6.
3. **The curves are the wall's: held for `Wave`, falsified for the closing.** 20,000 random waves at R 1e-8 to 1e3 against 60 digits, in a copy of the `f64` formulas: the bulge's error is at most 0.0015 of `ε·P` and the height's at most 0.008ε off the curve, at ε 1e-9. On 1,500 of them the length bound covers the length to 2e-16 and is at most 0.5% over. The worst cases are waves of about 1e8 m, which no body has. `Interval` I covered only through the PR's rows. The closing is the minted curve only where the run's ends are exactly on the plane.
4. **`flat_run_turn`'s second answer: held**, by reading and the PR's row. Corners are asked only where every edge left is straight, which on a wall means rulings, and the arc's azimuth is monotone between its ends.
5. **The face's sense is folded in once: held** for one wall of each sense, both ways round (PR's row), and by both operand orders in my bodies. I built no hole's wall.
6. **Refused then, right now: held.** Below.
7. **What cannot come here.** `R ≤ 2ε`: held (finding 6). A fitted image: held by reading, `run_spline_edge` refuses a NURBS edge first; it does not match `Curve3::Periodic`, which I did not try to bring. A run round the whole wall: not settled, and the filed row says the same.
8. **The promise row can fail: held in part.** Laying the wall out at full size reddens it and `a_narrow_walls_strip_…`. It moves points in space, up to ε off the wall. Its blind spot is finding 3.
9. **What was deleted had no other subject: held.** The two rows of `v_du_rows.rs` have counterparts, and one length piece in place of 32 reddens `a_sections_area_and_length_are_its_own`.
10. **The text: held, but for the closing.** DESIGN's sentence describes the code and rules nothing new. The doc of `chart_island_region` ("the exact closure is load-bearing") is not true of what it calls while finding 1 stands.

**Bodies, base against head.** 8 cross-sections (0.3 × 0.4, 1 mm, strips of 15 and 30ε, triangles of 14 and 24ε, an L with 20ε arms), 5 poses, 4 of them tilted, 3 seam positions, feet and plugs, as built and shifted 0.6ε two ways, 6 operations each, followed to tier 3, tier 3′ and the volume, at ε 1e-9:

| 3,456 operations | count |
|---|---|
| right on both | 3,046 |
| refused on main, right now | 32 |
| refused on main by the ring's winding, refused now at the volume | 128 |
| refused on both, same reason | 250 |
| wrong, or a panic | 0 |

The author's pattern (some stand, more refuse later) reproduces. The shallow slabs: 288 right, 324 refused, 0 wrong, identical on both trees.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `loop_winding/`, `join.rs`'s ring lane and `chord_join.rs`'s wall lane.

- **(matters most) Q2, sure.** `chord_join.rs:3944-3946` argues why the closing is laid between the two azimuths and "passes no farther round the wall". The argument is right about azimuth and silent about height, which is where it fails. `WallClosing::Section`'s doc (`wall.rs`) writes `v = k − R·(n·r̂(u))/across` and the code has no `k`: the formula records a term that was lost.
- **(matters most) Q7, likely.** The plane's point is thrown away in a parameter pattern, `(_, normal)`. A reader sees a section plane arrive and has to notice the underscore to learn that only its direction is used.
- **Q1, likely.** `Unrolled` spells a cylinder's frame field by field, as `WallChart` did. The PR notes it in two `kindstructs` rows, so the copy moved and did not go. `Unrolled::chart` is also an inverse chart map of its own; I did not search for the kernel's other ones.
- **Q1, unsure.** `WallClosing` and `RunClosing` are two enums for the curve that closes a run, each with a straight arm and a curved one.
- **Q3, sure.** `a_closing_of_no_length_refuses` asserts `is_err() || == Ok(Positive)`. Its name says one thing and it accepts the other; it can fail only on `Ok(Negative)` or a panic.
- **Q2, likely.** The comment inside `flat_run_turn` (about ten lines) proves a property of walls in a function that planes share, and leans on how `chart_island_region` lays its closing. If finding 1's fix changes that, this comment and the one on `folds_back` need reading again.
- **Q5, unsure.** `loop_winding.rs`'s header now says "for every site that asks", and further down that a spline chart's winding is not read here.
- **Q7, unsure.** `LENGTH_PIECES = 32` has no reason beside it. The row holds the bound to a thousandth; nothing says why that is the target.
- **Q7, unsure.** The doc line on `RingRunTurn` (`join.rs:257`) and DESIGN's edited paragraph (line 866) run past the wrap of their neighbours.
- **Class.** Findings 1, 2 and 3 are one shape: a curve standing within ε of its vertices is taken to stand within ε of them everywhere, measured along the axis. I would look for it next in the spline unit, where the closing is also laid on a chart.

## What I executed

- `cargo nextest run -p topo --lib` with `test(loop_winding::) + test(folded_run_rows) + test(wall_ring) + test(chord_join::)`: 157 rows, all green under the four mutants of findings 4 and 5, so also green at the head for what they cover.
- Nine mutants, one at a time. Red: full size; key only; closing as a chord; no narrow guard; one length piece. Green: azimuth's direction; linear height; row ends; no charge for dropped edges.
- `sweep`: `test(a_thin_plug) + test(verbs_germarms)`, 33 of 33 pass, `a_thin_bar_turned_about_two_axes_gets_through_the_join` and the PR's new row among them.
- My two rows at the head, red. The first also on the merge base, where it refuses.
- Both probes on both trees; the promise row at `CAD_FUZZ_EFFORT=12`, seeds 11 and 12.

**Not done:** the full `topo`, `sweep`, `geom-brep` and `editor-core` suites; my rows, bodies or suites at any ε but the default (the strip row runs three by itself, and stopped at its first); finding 1's row at `Interval`; clippy, on the PR or on my rows; the author's timings and suite counts; hosted CI.

## Deviations

- `v_du_rows.rs` and `topo-v-var` deleted: better than the brief, nothing owed.
- Scaled round the axis only: better than the brief, and right.
- The search reads a wave by 16 chords: disclosed. The deciding distance is bounded, so it can cost a refusal and not a wrong read.
- A run that winds round the whole wall: disclosed and filed. An acceptable follow-up, since main did the same.
- The path reader's refusals of a thin prism: filed. My 14ε triangles met the same refusal when the plug or foot was cut.
- `system-libm-calls` is red and is this PR's, by the body's own report; it is still to be fixed.
- **Silent:** the closing no longer uses the plane's position, which the code it replaces did. The body says "the closing section stays exact". That is finding 1.
