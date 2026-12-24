
**Verdict: APPROVE-WITH-FIXES.** I found no pair that crosses by more than ε and is certified, and no tie under a wrong piece or end. The fixes are one missing row, one sentence of the PR body, and the README.

Runs are at head dbe6bf1d30e, 1e-9, f64, topo lib only. The question was asked of grafted, unfinished bodies, as the PR's own rows do.

## Findings

**1. MINOR (first to fix), sure, demonstrated. No row holds which piece a foot tie names.**
- Where: `clearance.rs:7782`; `tied_vertex/across_rows.rs:988`.
- I made `boundary_of` name the opposite piece (`pieces.leaving(.., !along)`). All 21 rows I ran (`across_rows` and the brought tie's) stay green.
- The likely reason: both ways part alike in these bodies, so the reader still finds a tie of the right sign.
- The PR body says "The body rows and the `swapped` mutant are what hold it". That holds only for the mutant that swaps `inside`.
- My oracle compares each named piece's end tangent with the tie's ray. It goes red on every configuration under this mutant (4 of 8 or 10 sides bad) and is clean on the head, so the code is right and the guard is missing.
- The guard already exists for meetings: `record_ties.rs:5134`, `assert_ties_on_their_pieces`. Foot ties need the same.

**2. MINOR, sure, demonstrated. `leaving_end` has no row** (`clearance.rs:7554`).
- It names a vertex's side whose own edge is also cut.
- Three mutants leave the 21 rows green: wrong end, raw edge key instead of the piece, and `turned` ignored.
- My oracle catches the first two. The `turned` one also survives my bodies, so that branch is checked by inspection only.
- Dropping the filter on ties between one face's own edges (`clearance.rs:7749`) is green as well.

**3. MINOR, sure, inspection. The README was not updated** (`crates/topo/README.md:709`, `:721`).
- It lists the kept ties as those "between the edges that leave two vertices a record makes one".
- Its "A vertex inside an edge" bullet says nothing of the tie the edge's two ways now bring. That page is the present-tense design, and the question now certifies on this fact.

**4. NOTE, sure, demonstrated; not caused by this PR. A mirrored body with a cut rim does not lift.**
- After `mirror_body`, a drum with a vertex inside its rim refuses "a face whose rim a tie cuts where the cut does not read". It does so for three mirror planes, with no foot ties at all.
- So `a_tie_at_a_foot_moves_with_the_body` (`across_rows.rs:1079`) compares records that no question can read on that image. It is fail-closed. I did not run the base or find the cause. It deserves a tracker row.

**5. NOTE, likely, inspection. The "own edges" filter compares raw edges, not span classes** (`clearance.rs:7749`).
- Say a face holds `e2`, tied along a span to `e1`, and also the arc tangent at the foot. The tie of arc and `e1` then passes, though its piece is one of the face's own rims.
- The comment says such a tie is left out. The fact is true geometrically, so I see no wrong certificate.

**6. NOTE, sure, inspection. "At the first one's foot" is not the question's rule** (`tied_vertex.rs:972`; `clearance.rs:7354`).
- `ties_at_feet` takes the first in record order. `PointTies::cuts` keeps the lowest parameter. They differ by about the class's own spread, so it is harmless, but the text claims one reading.

## The claims

1. **Two sides: held.** The oracle found no bad side over:
   - rims touching inside and outside;
   - the unit rim also cut by a meeting;
   - the vertex's own rim cut once and twice;
   - a span on the edge, both key orders and both directions;
   - three rims at one point.
2. **The arm: held, by inspection.** Every cut the question makes is a resting vertex or a meeting, and both are read. Span and slit ends reduce to those, and punctures cut no edge. An undecided order drops the tie. A missed cut would only lengthen the lever of the sagitta test; the reader still proves the bend and depth over its own cell.
3. **Concession: the brief's "one epsilon" needs correcting.** The README holds the shared point's error and the order-two depth within ε *separately*, so on paper a pair may cross by nearly 2ε, at a vertex as at a foot.
   - I tried to reach that by moving the vertex along the rim and radially, with short arms so the tie is kept.
   - The deepest crossing certified was 0.9ε, a purely radial offset. Every case with a tangential offset (0.6ε to 1.9ε) refused, with the tie kept or without.
   - My sweep was cut off by its time limit in the last cases, at 0.97 of the band and above. The out-of-plane offset is held by the PR's own row.
4. **Third order: only at the point.** The sagitta is a jet fact, not a bound over the arm. What holds the rest is the reader's one-signed second derivative over the cell. Same standing as at a vertex. Inspection only; no ellipse or spline was run.
5. **`Facts::recording`: held.** Brought names before this were only meeting keys that no vertex has, so without a vertex inside an edge nothing changes. A contradicting tie makes the side unheld.
6. **Turned and mirrored: held for the records.** I checked both sides inside, one, and the other after a mirror, plus a second mirror back. Finding 4 limits what this means for the question.
7. **Mutants, over the 21 rows:**

| mutant | red |
|---|---|
| meetings passed over as cuts | 1 (the meeting row) |
| a lune to a meeting not seen | 1 (the meeting row) |
| no lune skipped | 1 (the meeting row) |
| mirror leaves `inside` | 1 |
| opposite piece named | **0** |
| `leaving_end`, three mutants | **0** each |
| own-edges filter off | **0** |
| "far end is not here" dropped from the lune test | 0 |

So the meeting row does its work. The last mutant leaves a closed rim's rows green, so that clause has no row either.

Three overlapping pairs with a foot tie kept (coplanar top and floor, wall and wider floor, top and wider floor) are not certified.

The audit row and tracker row read true, and `work.py lint` passes.

## Ratings

- **Idiom and structure: 3.** Clear and fail-closed, but it adds a second copy of the cut rule and of an enum.
- **Test quality: 3.** Real bodies and tight thresholds. The property the author calls the first to attack is unguarded.
- **Honesty of docs and comments: 4.** Limits and unrun mutants are disclosed. The `swapped` sentence overclaims, and the README is stale.

## Style

- **Q1, sure, matters most.** `enum Far { Vertex, Meeting(usize) }` (`tied_vertex.rs:924`) is `TiePoint` (`rest_facts.rs:584`) variant for variant.
- **Q1, Q2, likely, matters.** The `cuts` closure (`tied_vertex.rs:1011`) restates `PointTies::cuts`: foot, one cut a class, meetings. Only prose keeps them in step, and finding 6 is the first drift.
- **Q1, sure.** `is_pieced` (`clearance.rs:7276`) is a third spelling of "resting, meeting, span or slit", beside `cuts_face` (`:7286`) and `pieced` (`:7680`). A new kind of tie must be added to all three.
- **Q7, unsure.** `ties_at_feet` is one function of about 170 lines with seven closures, and it rebuilds an edge's cuts for every side.
- **Q3:** findings 1 and 2. **Q4, Q5:** finding 3.

## Not checked

- 1e-6 and 1e-12, `Interval`, the sweep and step-import crates, the boss tests, and the merge with the moved gate.
- The PR's own mutant table, apart from the mirror one.
- Finished bodies built through the boolean.

