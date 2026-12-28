

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate and no pair made worse. The fixes are docs that the change made stale.

My scratch tests and mutants (switched at run time) ran on the frozen head. "Reading off" means `tied_rim` returns `None`.

## What held up

1. **Region (claim 1).** Demonstrated.
   - I read 20,000 random corners on a cylinder: a ruling onto or off the face side, a flat edge on the same or the opposite side, rims up to slope 1e4, and in half of them a third edge.
   - 8,467 were read from the rim. In 1,063 of the cases with a third edge, that edge was in the cell's reach; I did not count how many of those were read.
   - In every corner read, the rectangle held the cell, and every sampled boundary point in it was on the face's side, within ε.
   - A reflex corner was never read (0 of 2,775).
   - By inspection: a vertex passed twice has four edges and is refused; a closed rim is refused.
2. **Run past the vertex (claim 2).** Demonstrated and by inspection. `tied_parted` reads the face side only from the rectangle, which is a superset of the face. The extra run adds arms and widens `level`, `steep` and the bends.
   - Oracle: I solved for common points of two bounded cylinder walls and measured margin × sine.
   - 33,000 random pairs with skew axes, both rulings and flat edges, and both faces read so. Cells were 1e-6 to 0.2, at ε 1e-9, 1e-6 and 1.37e-12.
   - 6,420 were certified, all through this arm, and none crosses. The deepest reading was 0.50 ε. 5,671 of the pairs do cross, and none of those was certified.
   - The oracle can fail: with "two rims read are parted", 73 of 586 certificates were wrong.
3. **Two terms of 0.6 ε (claim 3).** Demonstrated for one case. I tried to add a corner's own dropped strip (`bends_onto_face`) to the rims' depth. It cannot be spent here: `bends_onto_face` needs its rate at the vertex to hold zero, so a flat edge 0.6 ε across the run is not read. The vertex's miss along the parting is still uncounted. That is main's open gap, and PR 12028's.
4. **`As::Past` (claim 4).** By inspection. Every changed guard is behind `read_on`, and `far_through` stays shut because the corner is `OnShared::Alone`. No other `As` changes.
5. **Order (claim 5).** By inspection. The arm runs only after `pieces_parted` fails, and returns only `Certified`. A pair it can't read pays two `present_curved_as` calls and one `tied_parted` per cell pair. I did not time that.
6. **Bodies (claim 6).** Demonstrated.
   - Six boss-beside-hole poses of mine (other azimuths, radii, two-axis leans, two and three arcs), each also turned, are `Embedded` at ε 1e-7, 1e-9 and 1e-11.
   - The claim about the three tilts is right by geometry too: `A`'s exposed wall is under `B`'s cut, `B`'s is over it, and the shared ruling meets the cut at one point.
   - `A ∪ B` at (0, 0.7), (0, −0.2) and (0, −1.1) is also embedded, as built and turned.
   - I could not build a body whose walls cross in arcs. `bosses_leaning_across` with two arcs fails certification in my edit of it. That case rests on the oracle above.
7. **Re-pin (claim 7).** Demonstrated at tilt (0, 0.3).
   - The merge base's row with the reading off is red at `B ∖ A` with `TangentContact … AgainstTheParting`. So that refusal is main's own.
   - The re-pinned row passes at head. It still catches what it was written for, since a `Crosses` on `B ∖ A` fails its assertion.
8. **Mutants (claim 8).** Demonstrated.

   | Broken | Result |
   |---|---|
   | Reading off | 4 of 5 unit rows red; the body row red in exactly the five new poses; the crossing row red |
   | Any curved edge read | red |
   | Ruling's side forced | red |
   | `GraphRun::Alone` guard dropped | red |
   | Parted without `tied_parted` | red (2 rows) |
   | `Refuse` taken as a parting | red |
   | `on_its_tie`, `th.stops`, or `closed`/`is_curved` dropped | green, see finding 3 |

## Findings

**1. MINOR, sure, by inspection. Docs that state what this PR made false.**
- `injective.rs:17583`, `OnShared::Alone`: "`read` is the straight wall where one of the two is straight". `tied_rim` builds an `Alone` corner that reads the curve beside a straight wall.
- `injective.rs:14315`, `Curved::past`: the side runs on "over the face's next arc of the same conic or along its next edge, so the face has points on it off the shared cell". Under `As::Past` the face has none there. This is the invariant other separators rely on, so it is the one that matters most.
- `injective.rs:5727`, `tied_curve`: says its curve is one that a conic reading reads on.
- `injective.rs:27455`: "Three more readings … of a face presented another way" lists the re-presentations, and omits this one, which is the same kind.

These are one class: text naming who may set `past` or build an `Alone` corner. Sweep for others.

**2. MINOR, sure, demonstrated. "Where `A` is cut flat" is wider than what is true.**
- `sheets_part_on_slanted_rims.rs:252` says `A ∪ B` is `Embedded` "where `A` is cut flat". At (0, 0.05), (0, 0.004) and (0, 1.3), `A` is cut flat, the walls' check passes, and the union is still refused (`Uncertified`, `Departure`, depth 40).
- At (0, 0.05) the pair is the flat cap against the outer wall, and the refusal is the same with the reading off. So it is no regression, but another blocker that the tracker row already names.
- The second tracker row says "at the three where `A` is cut flat" and is right. The test's doc should say "at these three tilts".

**3. NOTE, sure that the rows stay green, likely that the guards are redundant.** Three guards have no row: `on_its_tie` in `tied_rims`, `th.stops` in `present_curved_as`, and `closed`/`is_curved` in `tied_rim`. For a rim that was read, `on_its_tie` is true by construction, so it only checks the fallback side. Nothing marks any of them as a defence, which this file usually does.

**4. NOTE, sure, by inspection. The unit rows leave out one shape the PR frees.** `tied_rim_rows` has only rulings as the other edge. The crossing rims are an arc and a flat rim, held only by a slow-set body (12.7 minutes here in an unoptimized build). A flat-edge corner would be a cheap addition; my fuzz certified such pairs in both orders.

**5. NOTE, sure, by inspection. The pieces are hand-made, and their edges' space curves are placeholders.** `tied_rim_rows.rs:171` writes `Local` by hand, and the rims' and rulings' space curves are stand-in lines. When the rectangle grows, `Local::of` measures against those, so the "nothing else in reach" step is not exercised by any row.

**6. NOTE, likely, demonstrated; not this PR's.** A valid boss with an internally tangent hole under it answers `Crosses(Coincidence)` at a distance of 1e-15 at the tangency. The faces are the exposed cap and the boss's wall. It happened in 3 poses, each also turned, and the verdicts are the same with the reading off. A valid body told it crosses may want a row.

**7. NOTE, sure, by inspection.** The PR body says what is conceded "is a distance, within ε", and does not mention the vertex's miss along the parting, which `tied_parted`'s own doc marks *Not yet*. It names PR 12028 without saying that the pairs newly certified here inherit the gap.

## Ratings

- **Idiom and structure: 4.** One small caller of an unchanged decision, with a reading named for its one user. The cost is another flag threaded through `present_curved_as`.
- **Test quality: 4.** The must-refuse rows and certifying twins go red on every substantive mutant. Findings 3 to 5 are the gaps.
- **Honesty of docs and comments: 4.** The claims I tested hold, and the limits are stated. Findings 1 and 2 are the exceptions.

## Style

- **Matters most: finding 1** (`injective.rs:14315`), sure. `past` now has two meanings. Whether the face lies on the run past the vertex is told only by which arm holds the value, so the invariant is kept by convention and not by type. The class is other `past` readers.
- `tied_rim_rows.rs:340-351`, sure. In the region row the loop's side assertion does not depend on the point, so 81 points test only that the rectangle holds the cell. No point is compared with the curve that was read.
- `tied_rims` repeats most of `tied_apart`'s body (`tie_alone`, the vertex's point, both `on_its_tie`, `tied_parted`), likely worth sharing.
- `two_curved_rims_tangent_at_a_vertex_alone.rs:8`, sure. The edited header line is unwrapped, at about twice the width of the lines around it.
- PR 10402 carries a second copy of `As::Past`. The body says so, but I saw no tracker row for merging the two; unsure.

**Questions exercised:** Q1 (nearby code only, no repo-wide sweep), Q2, Q3, Q4, Q5, Q6, Q7. Q8 only around the tied arm and the curve reader.

## Not checked

- Planes, cones, spheres and spline charts in this arm; a chart's seam; a plane's horn read from its curve (`horn_graph` is now reachable at a vertex shared alone).
- Two ties at one vertex, and a tie recorded at the wrong end, beyond reading the code.
- Bodies at ε 1e-6 and 1.37e-12, the 1e-6 pin, and the PR body's suite counts.
- `B ∖ A` with the reading off at the other eight tilts.
- Clippy, the gate scripts, and the merge with PRs 10402 and 12028.
