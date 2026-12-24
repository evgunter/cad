**Verdict: NOT-MERGEABLE-AS-IS**, on one MAJOR about cost. I found no certificate of a crossing pair. If the coordinator accepts the cost as the body's own 1e-6 case was accepted, this drops to APPROVE-WITH-FIXES.

Head 217c8d4c80, topo unit binary at opt 1, scratch tests and run-time mutant switches in one build. `file:line` are at the PR head.

## Findings

**MAJOR 1. A valid disc a little narrower than its hole now spends the pair budget, where the base refused at once.** Sure, demonstrated.
- Fixture: the PR's own `boss_over_a_rim(boss, false, None)` with `asked` on the pair (`crates/topo/src/tied_vertex/across_rows.rs:759` pins only `boss = 0.5`).

| Boss radius (hole 1) | Default ε | Rim block off (base path) |
|---|---|---|
| 0.5 | Embedded, 0.9 s | Uncertified Departure, 0.3 s |
| 0.9 | Embedded, 12.9 s (41.6 s at 1e-6, 18.6 s at 1e-12) | Uncertified Departure, 0.3 s |
| 0.95 | Embedded, 77.8 s | not run |
| 0.97 | Embedded, 169 s | not run |
| 0.99 | `Refused(Budget { Pairs 65536 })`, 243 s (343 s at 1e-6, 244 s at 1e-12) | Uncertified Departure, 0.4 s |
| 0.9999, 0.99999, 1 − 1e-8 | Budget refusal, 192 s, 164 s, 155 s | not run |
| 1 − 1e-9 | Uncertified Departure, 0.4 s | not run |

- With only the `Smaller` split disabled, 0.99 and 0.9 also refuse typed in 0.3 s.
- So claim 6 is false: what `Smaller` splits does not always close, and does not end typed at the old cost. The body's "refuse as they did" and `injective.rs:25150` ("every reading above is of an enclosure that closes") say otherwise.
- No row, no tracker file and no line of the body covers it. I did not trace whether the vertex cell never parts or the cells beside it spend the budget.

**MINOR 2. `Smaller` is returned at every cell size where a reading fails for a reason no cell size changes.** Sure, demonstrated at unit level.
- The PR's own "vertex off the rims" case (`injective.rs:42059`) answers `Split` at every half-width from 5e-2 to 9e-14, at all three ε. With the rim block off it answers `Refuse` at each.
- The same holds for a wider disc with ties turned.
- By inspection (likely), the same follows wherever `curve_bends_to` is structurally false (a rim that is no harmonic form), `on_surface` fails, or the depth fails, while the ties hold (`injective.rs:25181`, `:26617`).

**MINOR 3. Two rows' "Red if" claims do not hold.** Likely, demonstrated with my formulation of the mutant.
- With `t.side == flip(side)` dropped, the unit rows go red, but `record_ties.rs:4962` and `across_rows.rs:749` stay green.
- Their overlapping poses are refused at another pair or budget (`Sliver SelfGap`, `Crosses(Coincidence)`, `WitnessCells`), whatever the vertex cell answers.
- `record_ties.rs` also weakened the overlapping poses from a typed refusal to "not `Embedded`".

**MINOR 4. The closed tracker row and the body disagree on the residue.** Sure, by inspection.
- `work/embedgate/two-faces-tangent-to-a-plane-through-their-vertex-have-no-separator.md:26` sends the two-arc poses to `a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie`.
- The body sends them to `a-disc-whose-rim-runs-through-a-vertex-…`, which is not in this tree.
- The row is closed while both tests it names stay red.
- The 510 to 550 s at 1e-6 has no row here.

**NOTE 5. Claim 4: the two concessions can add.** Likely, by inspection (`injective.rs:25140`).
- The face's points lie below its rim's ψ, which is at most +ε. The other face's lie above −depth, which is at least −ε.
- A common point then lies within ε of the cylinder on either side, so the two faces can overlap in a sliver up to 2ε deep along the rim near the vertex.
- The carrier arm has the same shape. I did not build a case.

**NOTE 6. A valid pair in the PR's own family still refuses.** Sure, demonstrated.
- Two drums beside each other, radii 1 and 1000, touch at φ = 0.3: `Uncertified Departure` on the same pair as the base, at 1e-9 and 1e-6. At 1e-12 the radius-1000 fixture panicked, so nothing is read there.
- At φ = 2 the same radii embed at 1e-9 and 1e-6. The row runs φ = 2 only.

**NOTE 7. `coplanar_faces_touching_…` took 0.31 and 0.45 s alone here**, against the 0.25 s bar for a fast-set test the diff adds. Unsure: the box was loaded.

**Claims that held**
- **Claim 5 (no crossing certified).**
  - Unit oracle in the plane: 7,200 asks at each of three ε. Radii 1e-3 to 1e3, ratios 1 ± 1e-12 to 1e3, disc and plane in all four pairings, closed or two arcs, truthful and turned ties, three cell sizes. Zero overlapping pairs certified, and the order of the pair never mattered.
  - Bosses 1 + 1e-9 to 2 and discs outside the rim: none embedded. The wider ones to 1.1 refuse typed in 0.2 s.
  - Turned and far frames: 0.5 embeds, 1.25 and 1.001 refuse.
  - Drums over each other: never embedded at any ε.
- **Claims 1 to 3**, by reading plus the sweep.
  - The other face is read by its edge's bend along the curve and ψ's rate across the whole rectangle.
  - A side off the plane is skipped only inside `held_on`. `unread_tangency` still runs after a `Smaller` split.
  - Turned ties alone never certified. The geometry refuses on its own.
- **Claim 9, the body's six mutants**: all killed, each by a unit row.
- **My mutants**: `past` not asked, `Smaller` without ties, and `Smaller` on ties alone are killed by unit rows. `Smaller` never dispatched and the old `Refine::disc` rule are killed only by the slow row `a_disc_is_embedded_…` (the old rule in 92 s).
- **Claim 7**: by inspection, the new rule leans in a subset of the cells the old one did.
- `work.py lint` passes.

## Ratings

- **Idiom and structure: 3.** `held_on` is a clean generalisation, but the three-valued read is computed twice per piece pair and its precondition lives in the caller.
- **Test quality: 3.** The unit rows kill every mutant, but the body rows pin one valid width and two of their "Red if" claims are false.
- **Honesty of docs and comments: 2.** "Closes as the cell shrinks" and "refuse as they did" are contradicted by runs, and the cost on near-equal radii is undisclosed.

## Style

- **Q2, most important.** `injective.rs:25006`: `held_on` needs every edge of `sep` at `v` to lie on ψ, and only `rim_cylinder`'s `alone` enforces it. The long argument stays on `held_to_facts` and speaks of "its own surface". Likely.
- **Q4.** `clearance.rs:9772` and `:9935` still say a one-rim face is leaned past the bound, without the new exception at `injective.rs:2525`. Sure. I would also check other prose citing `Refine::disc`.
- **Q3.** `injective.rs:41980` and `:41998` assert only `!= Parted`. Both cases are probably `Smaller`, which the test's name ("only where one parts") denies. Likely.
- **Q1.** `rounds_part` (`injective.rs:41793`) is `parted_near` with a half-width and ties. `Round` is a third disc fixture. Likely.
- **Q5.** The `rim_cylinder_read` doc says it is "for two faces of one plane". The code asks no such thing of the other face. Sure.
- **Q6.** The split counts and the 0.39 s trial cost live only in the body, and nothing takes them again. Unsure whether that matters.
- **Q7.** I would have had `Smaller` say what it expects to close, so a structural failure reads `Unread`. Taste.

Exercised: Q1 to Q7. Q8 only around the touched functions.

## Not checked

- The three boss tests at 1e-6 (510 to 550 s). I did not build `sweep`.
- The fast-set red counts and the slow-test census.
- The split table for `Refine::disc` beyond the one topo row.
- Ellipse, spline and chart-face rims: by reading only, no fixture.
- Claim 8 beyond reading the order of the arms.
- The 2ε case as a run.

