# Review: EMBEDCORNER strip-middle (PR 9056), single FULL

- **Head reviewed:** `2d27a15e6d` (frozen), base `main`. The bracket ruling is applied at this head.
- **Verdict: APPROVE-WITH-FIXES.** 0 MAJOR · 3 MINOR · 6 NOTE · 11 style.
- **Soundness of the arm: no counterexample found.** Reading, three counterexample searches of my own and five mutants all agree with the PR's argument.
- **The fixes are in the tests, not the arm.** The body pin cannot see a wrong presentation, and about half the middle fuzz's presented cells cannot see a cap that is too low.

Confidence words are `sure` / `likely` / `unsure` throughout.

## How I ran things

- A private worktree at the head, a private `CARGO_TARGET_DIR`, dev profile, this box (4 cores).
- **Mutants ran through one env switch**, `RSM_MUT`, patched into `present_plane` so one build serves all of them. With the variable unset the code is the head's. The patch, probes included, is `review/strip-middle-probes.patch` on this branch (not for merge).
- **Baseline:** `topo --lib injective::` is 576 of 576 green at the head (40.7 s). The PR body says 575; the merge with main added one.

## Claims

| # | claim | verdict | confidence |
|---|---|---|---|
| 1 | The strip presentation is sound | HOLDS | likely |
| 2 | No reading answers `Vacuous` before deciding convexity | HOLDS in `present_plane`; chart and curved readings only skimmed | sure / unsure |
| 3 | The lean and the rise are certified at the band | HOLDS | sure |
| 4 | No verdict moves outside the families, except the bracket | HOLDS for the bracket and the corner; the `print_rk_probe` move is UNVERIFIED | sure / unsure |
| 5 | Both edges shared is `Local`, and that is complete | HOLDS | likely |
| 6 | The tests can fail | PARTLY FALSIFIED (the body pin, the fuzz's slack) | sure |
| 7 | The endpoint census | HOLDS | sure |

### 1. The strip presentation is sound: HOLDS (`likely`)

**Each step against the code** (`crates/topo/src/injective.rs`):
- **"No vertex"** is `piece.local.vertices.is_empty()` (line 7253). `Local::of` lists every vertex the cell's ball is not decided clear of, so empty means every vertex is certainly outside the ball.
- **The frame** is the base's own: origin at its start, `a` its whole chord, `b` its quarter turn toward the face. `y ≥ 0` is the face side in either orientation.
- **The lean** is linear in `x` and read over the cell's whole `x` interval, in metres. **The rise** is `h · len` over the same interval, `h` the cap's height with `x` appearing once.
- **The region argument holds.** Two disjoint chords cut the disk in three. With the base on the cap's face side and the cap above the base, the middle region is the only one on both face sides.

**Probes, all green** (none found a face point outside a presented rectangle, or inside a `Vacuous` cell):
- **A finite cap ending near the cell** (`rsm_probe_a_cap_ending_near_the_cell`). An L-shaped face whose cap ends at a reflex vertex `E`, turned at random, real balls by `Local::of`, face membership by point-in-polygon. 96,000 cells about `E` over two seeds; about 13,800 held exactly two edges and no vertex and were read (base and cap in both runs; base and the edge into `E`, or that edge and the cap, in the second). 0 failures. The PR's fuzz skips every cell near an edge's end, so this is ground it does not cover.
- **The other sense** (`rsm_probe_other_sense`). A clockwise strip with `sense = false` presents capped at the strip's width; a slot of that sense is `Local`.
- **A strip at the band** (`rsm_probe_a_strip_at_the_band`). See claim 3.

**The candidates in the brief:**
- *A hole, a slot, a notch:* slots and holes refuse at the lean or the rise (the PR's rows, and the mutants below). A notch is the L-shape above.
- *A third edge:* three line edges never reach this arm; a curved one goes to `curved_walls` first; null scaffolding is only listed with its vertex.
- *Lines that cross outside the cell:* on a valid face two edges with no common end do not cross. See NOTE 5.
- *A cap that turns over in the reach:* the rise is decided over the whole reach, so it refuses.
- *Off-face points where the partner is another strip:* the rectangle is a superset of the face's part, so a separator signed over it signs the face. Capping only shrinks the rectangle the lone-edge reading already used.

**Why `likely` and not `sure`:** the cap's span is never asked, only the base's. See NOTE 1.

### 2. No `Vacuous` before convexity: HOLDS in `present_plane` (`sure`); the rest `unsure`

- **Every `Vacuous` in `present_plane` on the head** (lines 7279, 7406, 7579, 7689, 7758) comes after its frame's decisions. In `along` the cap's lean and rise are at 7267 to 7270 and `Vacuous` at 7279.
- **The earlier hole's probes go red on the mutant.** With `Vacuous` read before the cap: `a_face_laid_over_a_slots_far_side_is_not_certified`, `a_cell_past_a_far_edge_facing_away_is_not_vacuous`, the middle fuzz and the end fuzz. That is the PR's row exactly.
- **`present_chart`'s `vacuous`** (line 5540) has a different shape. It answers only where no near line has the cell on its face side (`inside`), so it folds the other lines in first (`likely`).
- **The curved readings I did not read.** The PR's blind spot stands as stated (`unsure`).

### 3. Lean and rise certified at the band: HOLDS (`sure`)

- Both are intervals over the whole reach, decided by `interval_sign_as` at `SELF_INTERSECTION_CORNER`. Only a definite `Positive` passes.
- **In band refuses.** A strip `[0, 10] × [0, w]` in a cell across it: `w` = 0.1, 0.5, 0.9 and 1.0 `Kε` are `Local`; 1.1, 1.5, 2, 3 and 10 `Kε` present, capped at `w`.
- **`corner` bounds what it bounded on main.** `capped` now returns the interval; `corner` takes `h.hi()` where certified and infinity otherwise (line 7400), which is main's body moved to the caller.

### 4. Verdict moves: bracket and corner HOLD (`sure`); `print_rk_probe` UNVERIFIED (`unsure`)

- **The bracket is right.** The plate is 0.5 thick and every edge is filleted at 0.249, so each side wall keeps a plane strip `0.5 − 2 × 0.249 = 0.002` wide between its two bands. That is the width the PR body says was not measured; it follows from the fixture (`crates/sweep/tests/band_mixed_corner.rs:282`). A mirror of an embedded body is embedded.
- **The re-pin strengthens the row.** Every pose now expects `Embedded`; the per-pose exception is gone.
- **It passes at the frozen head on the hosted gate:** slow-set run 49041097639, 69 s, with the body pin (1.6 s).
- **The attribution holds.** With the arm off (my run, 273 s) the mirrored pose reads `Refused Budget { Pairs { 65536 } }` on `4v1/25v1`, the old pin, and the other four poses read `Embedded`.
- **The corner:** the body pin passes in 5.0 s with the arm on. With the arm off it is red in 46.5 s and names `5v1/11v3`, `7v7/12v1` and `2v1/5v1`, as the PR says. I could not see `Embedded` against `Budget(Depth)`: the pin reports only pair-budget refusals.
- **`print_rk_probe` I did not run.** Its asks are only visible through the measurement hook, which is not on this branch. See MINOR 3 and NOTE 2.

### 5. Both shared is `Local`, and complete: HOLDS (`likely`)

- **Two partners is read.** `near_edges` holds only the edges this pair shares that both cells hold (`Near::of`). A strip between `B` and `C` shares one long side with each, so each pair reads it on its own shared side, capped at the other.
- **One partner, partner's cell holding one side** is read on that side. That is sound: the partner's ball is decided clear of the other side.
- **One partner, both sides in both cells** is the filed remainder. I found no third case.

### 6. The tests can fail: PARTLY FALSIFIED (`sure`)

- **The fuzz logs its seed and takes `CAD_FUZZ_SEED` and `CAD_FUZZ_EFFORT`.** Green unmutated at two seeds of mine.
- **The mutants reproduce the PR's table**, each run singly over `injective::`:

| mutant | red rows |
|---|---|
| arm off | `a_cell_across_…`, `a_strip_turned_…`, `a_strip_and_its_end_…`, `lines_not_of_one_convex_end_are_local`; body pin red |
| lean dropped | `a_cap_lean_inside_the_band_is_not_read`, `a_cell_past_a_far_edge_…`, `lines_not_…`, the end fuzz |
| rise dropped | `lines_not_…`, the end fuzz |
| `Vacuous` before the cap | the two hole probes, the middle fuzz, the end fuzz |
| uncapped | `a_cell_across_…`, `a_strip_turned_…`, `lines_not_…` |

- **What falsifies the claim** is MINOR 1 (the pin) and MINOR 2 (the fuzz's slack).

### 7. The endpoint census: HOLDS (`sure`)

- **Green on the head merged with current main** (`24b17a2555`): `geom-core::all certified_endpoint_census`, 5 of 5. That merge does not touch `injective.rs`.
- **The PR's +2** are `h.hi()` and `y.hi()` at line 7271 and the lone edge's `y.hi()` at 7265, less the one read that left the `Presented` literal. `capped`'s own `h.hi()` moved to `corner` and nets nothing.
- **PR 8898's +2** are `at.lo()` and `at.hi()` in `corner_cut`'s `within` closure (line 3474), the twin of the closure above it. They ask nothing.
- **Disposition at the site is thin.** The comment above `along` names the rise; nothing at line 7271 says `y.hi()` is covered by the span's ask ten lines later. The roster sentence carries it (`likely` fine).

## Findings

### MINOR

1. **The body pin cannot go red on a wrong presentation** (`sure`). `crates/topo/tests/a_corner_reads_only_its_own_sectors.rs:320` collects only `Budget { stop: Pairs }`. A wrong `Embedded`, a `Crosses`, or a depth refusal all pass. It does not assert the 9-face ask is `Embedded`, which is the result the PR reports. Two of its three traced asks still refuse after the unit, by depth, and the pin is green on them.
2. **About half the middle fuzz's presented cells cannot see a cap that is too low** (`sure`). `holds` (`injective.rs:26357`) allows `1e-7` in frame units; the base is 40 long, so that is `4e-6` m, and strips are sampled down to `0.3 Kε = 3e-9`. With the cap forced to height zero, 2,207 of 4,442 presented cells failed; the rest passed. The near-band strips, the population the arm exists for, get no containment check. The fuzz also samples `Vacuous` rarely: 10 of about 7,700 cells.
3. **The two tilted-plane `print_rk_probe` asks moved their refusing pair with no trace** (`unsure`). The PR body says so itself: 672 exits at the lean, "the rest not a presentation exit". A pair that used to finish and now spends the budget is a cost the arm added somewhere, and nothing shows where. The verdict class is unchanged (a pair-budget refusal before and after).

### NOTE

1. **The cap's span over the reach is never asked** (`unsure` that it matters). The base has `inside` (line 7281). The cap rests on "an edge listed with no vertex listed crosses the ball whole", which is two different predicates agreeing. They do not quite: an edge's distance enclosure is looser than its end vertex's. I measured cells holding an edge whose end is decided clear, the window up to `6.9e-15` m wide, on an edge the cell passes beside. For a cap whose line cuts the cell the window was exactly 0 in 1,340 configurations. So I could not reach a wrong rectangle, but nothing in the arm rules it out.
2. **The brief's premise on the `print_rk_probe` move differs from the PR** (`likely`). The brief says the two asks moved from `1v1/5v1`. The PR's table reads as a move from `1v1/3v1` (nine became seven) with the `1v1/5v1` ask unchanged.
3. **A cell wholly past the cap is presented, not `Vacuous`** (`sure`). Its rectangle lies outside the cell. Sound, and it costs separator work on a cell that holds no face.
4. **The PR body's "their width was not measured"** is answerable from the fixture: 0.002 (claim 4) (`sure`).
5. **The argument assumes the face's loop is simple** (`likely` pre-existing). The lean and the rise are decided over the cell's reach, not the ball's, so two edges crossing inside the ball but outside the reach would pass. The other arms rest on the same premise.
6. **Not re-run by me:** `print_rk_probe`, the two fillet rows and the conic rows of the before/after table.

## Style

Questions exercised: Q1 (prose sweep and constants grep over lines 7100 to 7800 and the test rows), Q2, Q3, Q4 (tree-wide grep for the retired row's name and premise), Q5, Q6, Q7. **Q8 not done:** `injective.rs` is 56,700 lines. I read `present_plane` (7114 to 7800) and the presentation rows (25080 to 26420) whole, and nothing else end to end.

1. **`injective.rs:26348` against `26168`: the fuzz's `holds` closure is copied whole** from the end fuzz, slack constants included, with no sentence saying so (`sure`). MINOR 2's slack is therefore in both. I would look at every `…_at_random` row in `presentation_rows` for a third copy.
2. **`injective.rs:26233`: the middle fuzz's doc says it is "red where the cap's lean or rise is dropped"** (`sure`). It is not: both mutants leave it green, and the PR body says as much. The doc promises what the test does not do.
3. **`injective.rs:25396`: `lines_not_of_one_convex_end_are_local` now asserts a presented strip** (the rim and the hole) (`sure`). The name says the opposite of its last block.
4. **`injective.rs:7229` and `7400`: `capped` hands back a height its two callers treat differently** (`likely`). The end turns an uncertified height into "no cap"; the middle refuses on it through the rise. "Each caller decides" is a convention in a comment.
5. **`injective.rs:7200` to `7218`: the argument block asserts "every other edge is clear of the cell's ball, so the disk meets the boundary only in these edges' whole chords"** (`likely`). For the cap nothing enforces it (NOTE 1). The comment is longer than the code it defends.
6. **`injective.rs:7771` to `7779`: with neither edge shared the base is `e1` by index order** (`unsure`). On a tapered strip the two choices give different rectangles. It just isn't how I'd pick a frame.
7. **`a_corner_reads_only_its_own_sectors.rs:352`: a strip's pin lives in a file about a corner's sectors** (`likely`). It is there for the pose builder, and the file's name no longer covers it.
8. **The same file, line 309: `generic_corner_bodies_asked` restates the gate's budgets** (`65_536`, the default depth) by hand (`unsure`). If the gate's budget moves the pin measures something else.
9. **The PR's sweep table is a hand-kept list of `Vacuous` sites** (`likely`). It is the shape the unit closes (an unguarded `Vacuous`), recorded as instances. `present_chart`'s returns at 5414, 5420, 5541 and 5613 are outside it, as the PR says. Nothing would catch a new `Vacuous` return added to either function.
10. **`certified_endpoint_census.rs:863`: the roster's sentence for `injective.rs` grows a clause per unit** (`unsure`). It now explains a cap height and a far side in prose that nothing reads against the code.
11. **`work/embedcorner/a-strip-middle-…md` is `status: dispatched` with a "Built and measured" section**, while the PR body says it is left open for the tight rim (`unsure`). The row's title still says "is read by no presentation".
