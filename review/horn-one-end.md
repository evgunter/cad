# Review: horn-one-end (PR 9069), single FULL

- **Reviewed:** frozen head `2bf79fe077` (code head `10a52e4626`), against its base `embed/corner-order-up` at `42d8d1c18d`.
- **Verdict: APPROVE-WITH-FIXES.** MAJOR 0 · MINOR 3 · NOTE 6. Style findings: 9.
- **The short of it:** the new reading is sound, and its soundness does not rest on the tie's direction at all. Every claim in the brief HOLDS. The fixes are two missing rows and three doc sentences that still name `leaves_line` as the only reader.

## What was run

All in a private worktree and target directory. Scripts are in `review/horn-one-end/`.

| what | result |
|---|---|
| topo `injective::`, `tied_vertex`, `tier3` at the head, default ε | 702/702 (the PR says 701) |
| same at ε = 1e-12 (`--profile ci`) | 696/696 |
| same at ε = 1e-6 | 692/696, the four named rows red |
| the four rows at ε = 1e-6 with the base's own `injective.rs` | all four red, same assertions (`Local` against `Structural`, θ 1e-7) |
| endpoint census at the head and with the base's `injective.rs` | 373/147 both; `order_two.rs` 2/2 unrostered both |
| sweep `a_box_along_a_fillets_line_arc_junction::*` at the head | 4/4, 18 s |
| gate-log artifacts of runs 49031751804 and 49036323427, compared ask by ask (`cmp.py`) | matches the PR's table exactly |
| 12 horn probes and 4 one-ended `lens_runs` probes (`probe.py`) | all as expected, below |
| 7 single mutants (`mut.py`) | 5 red, 2 survive, below |

## Claims

### 1. Each new reading is sound; the side is taken from a kept fact before anything is cut — HOLDS (sure)

- **How the tie is found.** `tied()` matches the vertex's list for exactly the pair `[E, O]` in either stored order, and `lens_leaves` then finds the same tie again by `line`/`o.key` and takes its sign from the order. A tie of another edge at that vertex matches neither. Ties are keyed by vertex, so the same pair's tie at the other end is not read.
- **The side does not rest on the tie alone.** `lens_parts` requires both the tie's direction toward the face and `lens_bends` on the carrier itself. With `E` a line, `parting·n` and `H″(t_V)` are the same quantity, so a wrong or foreign tie cannot certify a side the geometry does not have. What the tie supplies is the licence and the arm. A larger arm than the true one makes the slope guard stricter and leaves `H″ > 0` enclosed over the run, so the dip stays under a quarter of the band whatever the arm.
- **A closed `O′`.** A `Tie` names edges, not ends, and `End::of` picks the start of a closed edge. The reading is still made at the end it walks, and the other end comes back into `R` outside the run, so it refuses.
- **Reach holding both ends, or neither.** `V` is always in `R` (`rect(&[vx])`). With `O`'s far end in `R` and the whole arc there, the one run is the whole curve and `H″` is enclosed over all of it; the probe reads it, `y = (0, 0.3)`, rightly. Where the curve leaves `R` and comes back, a piece outside the run meets `R` and it refuses (`lens_runs` probe: `None`).
- **Probes** (`plane_horn` generalised; tie parting, bend, plane normal, loop sense, cell):

| case | read |
|---|---|
| tie +y, bend +y, face +y | presented, `y = (0, 0.01)` |
| arc the other way, honest tie −y, face claimed +y | `Local` |
| arc the other way, lying tie +y | `Local` |
| arc +y, lying tie −y | `Local` |
| plane normal reversed, sense false (the same face) | presented |
| plane normal reversed, sense true (face on the other side) | `Local` |
| normal +z, sense false (face on the other side, a slit) | `Local` |
| mirrored: bend −y, tie −y, face −y, either normal | presented |
| cell holding both ends of `O`, either bend | presented |
| no tie, large cell | `Local` |

### 2. `Tie::parting_dir` is the side needed on a plane face — HOLDS (sure)

- Both carriers lie in the plane, so the parting, square to the ray, is along `±n`. Only its `n` component is read, so even a carrier a rounding out of the plane changes nothing.
- The reversed-normal and mirrored probes above read rightly: `n` is built from `toward_face` and the frame's own axes, so it is the 3D direction toward the face whatever the normal's sense.
- The plane lens already read this same quantity at two ends. The PR adds no new reliance on it.
- **The doc.** `Tie`'s doc stays true as written: what is stored is the whole parting. The sentence is in `lens_leaves`' doc, which is where the reading is. A pointer from `Tie`'s doc would help a reader who starts there (NOTE 1).

### 3. No verdict moves outside the named witnesses, or the moves are explained — HOLDS (likely)

- `cmp.py` over the two runs' gate logs: at rest 352/352 and turned 352/352 identical ask for ask. On the inflection ruling 414 identical, the 20 `Crosses` among them, and 40 moved.
- The 40 are the PR's two groups exactly: 16 from a Plane/Plane edge `Departure` to a Cylinder/Plane vertex `Departure`, and 24 to a Cylinder/Plane edge `Departure` on the six pairs named. Every one leaves a Plane/Plane pair and lands on a pair with a cylinder. None becomes `Embedded` or `Crosses`.
- The before run's commit holds the base and none of the PR's code; the after run's holds the code head. The summed time is 307 s to 353 s as stated.
- **Why "likely".** The log names only the first refusal, so that the Plane/Plane pair is now passed by the horn branch is inferred from the diff holding nothing else. And since all 40 still refuse, no measured certificate yet rests on the new reading (NOTE 5).

### 4. It composes with the base's reading without deciding a fact twice — HOLDS (sure)

- A tied corner returns `lens_leaves`' result and never reaches `leaves_line`; the match is exclusive.
- The base's order-two arm needs `straight`, the other edge leaving against the line's way. A tie is along the same ray. No corner is both.
- **Between them:** a same-ray corner with no tie kept (two collinear lines, which tier 3 sends to the census; a tie whose arm did not cross). Neither reads it, it is `Local`, and it goes on to `run_from_line` as before. That is a refusal, not a wrong reading (NOTE 4).

### 5. What was left out is the right line — HOLDS (sure)

- `present_plane_corner` returns at once on any surface but a plane, and `lens_leaves` refuses an affine frame over a periodic chart. A curved chart cannot reach the branch.
- `present_line_corner` changes by one `&`. `reading_in` is untouched. `corner_of` changes in its doc only.

### 6. The mutants — HOLDS, with two new branches the table misses

| mutant | red |
|---|---|
| M1: tie branch at `V` off | `a_plane_horn_is_read_from_its_line_at_its_one_tied_end` |
| M12: tie branch at `V′` off | `a_plane_horn_at_the_lines_far_end_is_read_from_its_tie` |
| M3: `tied` matches one stored order | `a_plane_horn_is_read_from_its_line_at_its_one_tied_end` |
| M4: tie direction unread in `lens_parts` | `a_lens_whose_tie_parts_it_off_the_face_is_not_parted`, `a_plane_horn_is_read_from_its_line_at_its_one_tied_end` |
| M13: slope guard in `lens_bends` off | `a_lens_leaving_off_the_face_is_not_parted` |
| **M9: with one end, a piece outside the run meeting `R` is let through** | **none** |
| **M10: `tied` matches any tie at the vertex** | **none** |

### 7. The base's reds are the base's — HOLDS (sure)

- The four rows fail at ε = 1e-6 with the base's own `injective.rs`, on the same assertions as at the head. They pass at the default and at 1e-12.
- The census reads 373/147 with either file, and `order_two.rs` is unrostered in both. The diff moves no count.

## MAJOR

None.

## MINOR

1. **The one-ended run's "the horn's rest misses `R`" has no row** (`crates/topo/src/injective.rs:14044`). M9 survives. This check is the only guard: `O` is an admitted edge, not a wall, so a horn whose rest swings back through `R` below the line is refused by nothing else. The lens rows pin the same line for two ends, so deleting it outright is caught; an arity-specific regression is not. The probe `lens_runs(&hoop(0.1), (0.0, TURN), &ENDS[..1], …)` over `r = ((-0.2, 0.2), (-0.15, 0.05))` returns `None` and is the row. Confidence: sure.
2. **Nothing pins that `tied` asks for this pair** (`injective.rs:13780`). M10 survives. A corner at a vertex that holds a tie of another pair would be sent to `lens_leaves`, refused there, and lose the `leaves_line` reading it has today. A lost certificate, not a wrong one. Confidence: sure.
3. **Three doc sentences still give `leaves_line` as what reads `O` and `O′`**, and one of them carries the soundness argument:
   - `corner_reach` (`injective.rs:13570`): "Each corner then reads `O` (and `O′`) by `leaves_line` from its end, which puts `F` (and `F′`) strictly on the face's side if it is in `R`."
   - `far_corner` (`injective.rs:13605`): "staying there wherever the reading walks it (`leaves_line` from `V′`)".
   - `far_end` (`injective.rs:13512`): "each corner reading that decides `o` strictly on the read edge's face side over its whole length there".

   `lens_leaves` decides the curve onto the side "within the conceded first-order terms", not strictly, and nowhere is it written why a far end in `R` is then strictly off the line. It is (the far end is at least the arm away, where the bend has passed the band), but the argument the docs cite is no longer the one in force. The doc rotted; the code is right. Confidence: likely.

## NOTE

1. `Tie`'s doc could point at `lens_leaves` for the plane case. Confidence: unsure that it is wanted.
2. The unit file is not in the PR's tree; it is on main. Its status closes when the PR is retargeted. Confidence: sure.
3. The four ε rows are called "slow" in the PR and the brief; each runs in under 0.05 s. The count at the head is 702, not 701. Confidence: sure.
4. A same-ray corner with no tie is read by neither arm (claim 4). Confidence: sure.
5. No measured body yet certifies through the new reading (claim 3). Its evidence is the unit rows, the probes and the argument. Confidence: sure.
6. A `Tie` does not name which end of a closed edge it is at (claim 1). Harmless here. Confidence: likely.

## Style

**Questions exercised:** Q1 (prose sweep and constants grep over lines 12000–14200, and every reader of `Facts::ties`), Q2, Q3 (by mutant), Q4, Q5, Q6, Q7. **Q8 not done:** `injective.rs` is 56,456 lines; I read about 1,600 of them around the diff, not the file.

1. **Q1. One tie is looked up twice for one decision.** `tied()` (`injective.rs:13780`) and `lens_leaves`' `find_map` (`injective.rs:13869`) both match the pair in either order, a few lines apart, and `tied_apart` (`injective.rs:1819`) spells a third. The first lookup's answer is thrown away and re-derived. M10's survival is this. Other places to look: any future reader of `Facts::ties`. Confidence: sure.
2. **Q1. `plane_horn` and `plane_horn_far` are about 95 lines each and mostly one fixture** (`injective.rs:55933`, `56030`): the surface, the `rim` closure, the `Boundary`, the `Piece` and the closing `match` are the same text. The plane lens fixture above them (`injective.rs:55734`) is a third copy of the scaffolding. Confidence: sure.
3. **Q1. The in-plane normal `u_ref * bv[0] + v_ref * bv[1]` is written twice** in `present_plane_corner` (`injective.rs:12369`, `12430`), once for the lens and once for the horn. Confidence: sure.
4. **Q5. The `lens_*` names now read a horn.** `LensVertex`, `LensEnd`, `lens_parts`, `lens_bends` and `lens_runs` keep "a lens's" in their names and in three of their doc headers (`injective.rs:13787`, `13892`, `13906`, `14065`), while `lens_leaves`' own header was re-worded to "a tied curve". `corner_of`'s "which only `lens_leaves` reads" reads oddly beside it. Confidence: sure.
5. **Q2. The new `corner_of` sentence asserts an invariant no row holds** (`injective.rs:10513`): "whose bend past the band at the tie's arm leaves no run from it that comes back to the line". I believe it (a run with `H″ > 0` throughout cannot return), but it is an argument in a doc on a function the diff says it did not touch, and the fixture's circle cannot exercise it. Confidence: likely that it is true, unsure that it belongs there.
6. **Q3. `plane_horn_far` rests on two constants "solved to the last place"** (`injective.rs:56068`). Nothing in the row checks that the two circles meet at `P`; a wrong digit would change what the fixture is without reddening it for that reason. Confidence: unsure.
7. **Q3. The "tied away from the face" negative is a tie that contradicts its own geometry.** It pins that the direction is read (M4), which is its job. No row has the honest opposite, an arc that bends away with a tie that says so; my probe refuses it. Confidence: likely.
8. **Q7. The tie's direction is redundant on a line.** With a straight side, `parting·n` and the bend at the vertex are one number read twice by two lanes. "The direction is the fact's, never chosen from the edges" is the stated design, and the code honours it, but the reading would cut the same way without it. Worth knowing when the curved-chart row is built, where they are not the same. Confidence: likely.
9. **Q6. Deviations.** `present_line_corner` not sharing the decision is scheduled (`work/embedcorner/a-horn-on-a-curved-faces-chart-is-read-by-no-corner.md`, in the tree). `quadrant`'s legs point at `a-plane-corner-is-read-whatever-the-pair-shares`, which is on main and not in this tree. The "no measured verdict moves" for the rounding-read corners is a measurement with nothing guarding it; none is owed, since nothing computes with it. Confidence: likely.
