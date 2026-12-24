# Review report, PR 10376

**Verdict: APPROVE-WITH-FIXES.** One hole in the covering argument (claim 1), shown on the presentation but not turned into a wrong pair or body verdict. Everything else I ran held. Line numbers are at the frozen head, in `crates/topo/src/injective.rs` unless another file is named.

## Findings

**MAJOR 1. A visit that passes the rim once and leaves into the other cut loses part of its sector.** `:9531-9533` (doc), `:9659-9670` (`parts_beside`), cut at `:9577-9586`. *Likely; demonstrated on the presentation, not at pair level.*
- **Fixture** (`r10376_bent_slit`, a variant of `every_visit…`): unit cylinder, `V = (0, 1)`. The shared ruling `u = 0` below `V` is used twice. A second twice-used edge runs along `v = 1`, `u ∈ [0, 0.5]`, to a tip. One loop makes two visits at `V`: (ruling+, arc+), a 270° sector, and (arc−, ruling−), a quadrant. The face is all about `V`.
- **Result**: `present_chart` on the cell ±1e-3 gives two pieces, `x (−1e-3, 0) × y (0.999, 1.001)` and `x (0, 1e-3) × y (0.999, 1.0)`. The face point `(2e-4, 1 + 8e-4)` is in neither.
- **Cause**: the reflex visit's part is cut to `u ≤ 0`. Its other edge lies wholly in the other cut and never reaches the part's span, so it clips nothing and `convex` is never asked. The doc's sentence "Its sector lies there, since a part is read only as a quadrant or a half of its cut" is false here.
- **In scope**: the same doc names this configuration ("Another the face lies on both sides of is, at `v`, a boundary of each visit's part").
- **Why no wrong certificate**: the wall running up past `V` is refused (`Split` / `Cusp`), because the line `u = 0` is in the half's closure. A plane or coaxial quadric through an iso rim meets the face only on the cut line. A non-coaxial cone or spline partner could enter the lost quadrant; I did not build one.
- **Slanted variant**: with the other edge a harmonic curve at 45°, the part refuses `Structural` at `V`, which is fine.

**MINOR 2. `parts_beside` falls back silently where the plane's reader refuses.** `:9645-9657` against `sectors` `:12207-12229`. *Sure that they differ (inspection); the fallback was not shown unsound (run).*
- With no walk, or both ends of the rim in the cell, the parts are by use with the whole boundary.
- The plane's `sectors` answers `Structural` with no walk, and checks that every use is made by exactly one visit.
- Run: forcing the fallback refuses the good case of `every_visit…`. A cell holding both ends gives `Local(None)` on all five fixtures.

**NOTE 3. Claim 4 is not literal: some parts carry no use name.** `Zero::beside` `:5278-5282`, `turns_beside` `:27532`. *Unsure of consequence; observed in runs.*
- A part is named only where its zero is a `Side` or `Corner` on exactly `[edge]`.
- `use None` appeared on `NoArc`'s `u > 0` part and on the bent fixture's reflex part.
- Those parts keep the name's class. `held_to_turns` only refuses, so I see no certificate risk.

**NOTE 4. Claim 3 holds.** *Run.*
- Unit: a full-turn cylinder face with its own seam shared, 2,000 seam angles × 4 cells. Each reads one piece, the whole cell, named by the right use.
- Body: the drum row made 561 calls, all two parts; the cells straddle the seam.
- Cost: with seams a turn apart excluded, the drum row takes 3.7 s against 4.3–4.4 s (two runs each), about +15%.
- No new refusal found.
- My stand-in for 10349's exception was wrong: the plate's tied ruling also has its uses a turn apart, so excluding seams turned the plate row red.

**NOTE 5. Claim 7: the body's table reproduces.** *Run, default ε.*

| Broken | Red in my run |
|---|---|
| reading left out | three unit rows, plate row |
| parts by use alone | `every_visit…`, `a_slit_up_to…`, plate row |
| a non-passing visit left out | `every_visit…` only |
| other visits' edges kept | `every_visit…`, plate row |
| plus side dropped | `a_cone_with…`, `a_slit_up_to…` |
| minus side dropped | those two and `every_visit…` (the table omits it) |

- The plate row passes with either side dropped, as the body says.
- The slit-tip file was not run.

**NOTE 6. Claim 5: I built no body that goes wrong.** *Run.*
- On the seamed drum: eight blocks through the wall (gap down to 5e-4, 5e-4 above the seam's foot, both sides) and chords at ±0.02 and ±1e-3.
- All read `Crosses` unbroken and under each of the seven breaks.
- Chords at ±1e-4 refuse `BracketBudget` after 479 s.
- These bodies pass without the reading (the carrier signs them), so they are weak evidence.
- A crosser grafted into the plate's tied-ruling body was not attempted.

**NOTE 7. Claim 6.** *Run, with one part by inspection.*
- 1,267 default-filter tests under `injective::`, `record_ties::` and `clearance::`: one red, `a_line_crossing_a_drums_rim…`.
- It is also red with the reading off and never enters `present_two_sides`. I did not compare it on a base build.
- Planes: `Along::side` is set only on `Zero::Side` (`:11695`, `:11981`), so `use_of`'s corner arm changes nothing there (inspection).

**MINOR 8. Docs.** *Sure, inspection.*
- `:10145` (`posed_use`) still says "`present_chart` passes it by" of a seam.
- `:5869-5872` (`Presentation::Sectors`) still says a plane face's parts only.
- `crates/topo/README.md`, "The embedding question", has nothing on a chart face on both sides of a shared edge.
- "What still does not read" has three items with no tracker row that I could find in `work/embedgate`.
- `.config/nextest.toml:3165-3166`: both body rows are outside the fast set.

## Style

- **S1 (Q1, matters most).** `sectors` and `parts_beside` are two spellings of "visits to parts" with different guards (finding 2). Probably one of several plane/chart pairs. Sure.
- **S2 (Q2, matters).** The soundness doc of `present_two_sides` holds an invariant nothing enforces, and it is the one that failed (finding 1). Sure.
- **S3 (Q7).** `with_visit` marks "bounds nothing" with `arc = None` (`:1430`), which elsewhere means null scaffolding. `Boundary::collapsed` (`:2186`) would count both ends of such an edge; nothing reaches it today. It also blanks an end with `VertexKey::default()` (`:1445`). Both hold by convention. Likely.
- **S4 (Q1).** The `placed_line` match is copied at `:9571-9577` and `:9772-9783`. `parts_beside` is already the name of another idea at `injective/near_run.rs:132`. Sure.
- **S5 (Q3).** `every_visit…` does not see the plus side dropped. The drum row cannot go red for this change (disclosed). Sure.
- **S6 (Q6).** The undisclosed-schedule items in finding 8. Likely.
- **S7 (Q8).** Three new rows each rebuild the same `v3` / `line` / `on` / `piece` closures; the file is 88k lines. Unsure it matters.
- **S8 (Q7).** `on_both_sides` reads `piece.local.edges`, not `walls()`, so a piece presented toward the edge keeps the old path (disclosed). Unsure.

## Ratings

- **Idiom and structure: 3.** Small and readable, but sentinels stand in for types and there is a second visit reader.
- **Test quality: 4.** Every break I reran went red where the table says; one-sided gaps remain.
- **Honesty of docs and comments: 4.** The body names its own weak spots accurately; one soundness sentence is false and two docs are stale.

## Style questions exercised

Q1, Q2, Q3, Q4 (stale-premise search), Q5, Q6, Q7, Q8.

## Not checked

- DESIGN `[topology.tiers]` (not read).
- The PR's comments.
- A base build.
- sweep's fast set, and ε at 1e-6 and 1e-12.
- The four slit-tip tests.
- clippy, rustdoc, `run-gates.sh`. `work.py lint` is ok.
- A cone or spline partner against finding 1.
- A crossing body on the tied-ruling plate.

My scratch rows and switches are in a scratch patch; the tree is back at the frozen head.
