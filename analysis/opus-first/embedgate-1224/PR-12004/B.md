**Verdict: APPROVE-WITH-FIXES.** No body that must refuse passed. The fixes are to two rows and to text that says something untrue. Head `00070fe275`, run in `topo` only.

I read "the gate" as confirm, then ties, then sides, then the question, passing only if all four do.

## Findings

**MINOR 1. The leaning row, and the PR body, claim more than the gate gives.** Sure, demonstrated at ε 1e-9.
- `record_ties.rs:4650-4675` discards `got.sides`. Its comment at 4663 says "The gate asks the question of a body whose ties are read".
- On the row's own body (upper end at height 0.8, ±ε/2 off the wall), the sides at both ends are `BoundaryCrossesItselfUndecided { InBand }`, so the gate refuses. The question alone says Embedded.
- Across the rim (upper end at 1.3) ±ε/2 does pass. So do 0.01ε, and both ends ε/2 out.
- "The far end ε/2 off the wall, either way, is read" is therefore true of the question, not of the gate. The row should assert the sides, or say it asks the question alone.

**MINOR 2. A false sentence, and an assertion loosened to match it.** Sure, demonstrated at three ε.
- `record_ties.rs:4565` says that across the rim "the finish still refuses, by the sides … undecided". On the same body the confirm, ties and sides are all empty, and the question says Embedded.
- `across_the_rim` (4596) still admits undecided sides, so the row would stay green if the side reading there regressed. It should require empty sides.
- The PR body itself credits PR 10301 with reading those sides.

**MINOR 3. On a cylinder, any recorded meeting at a bound names the slit's end.** Sure, demonstrated.
- `ties.rs:555` says the meeting is `e`'s "with an edge of the rim". `BoundAt::Unsaid => true` (619) never checks that.
- I crossed the rim with the slit's edge and recorded only its meeting with a second part's edge through that point. `self_ties` returned one slit and nothing unread. The plane code requires the crossed edge, and would say `EdgeFaceAcrossRim`.
- It still fails closed: the confirm refuses (1 finding), the sides cross, and the question answers `Unsupported`. What is lost is the name.
- `bounds_face` on the meeting's other edge would make the sentence true.

**MINOR 4. Stale premises, one class.** Sure, by inspection.
- `clearance.rs:8320-8328` argues that the seam-skipping readers "serve a cell holding a curved wall or a chart, which no fixture's slit face has in reach". This PR puts slits on charts, so the argument has lost its premise. I found no body it harms, but it needs a new argument.
- "Planar face's interior" survives at `ties.rs:109`, and at `rest_facts.rs:380` and `:642`.

**NOTE 5. A valid body refused where the edge passes the closed rim's own vertex.** Refusal demonstrated at three ε and three radii; cause likely, by inspection.
- The part's edge lies on the ruling at azimuth 0 and runs past the top, with the rim's vertex recorded inside it. The ties and sides are clean, and the confirm refuses.
- `cut_on_boundary` (`census.rs:14268`) seems to name the circle as crossed, not the vertex, and so wants an edge–edge record.
- This is outside the diff. Ending at that vertex passes.

**NOTE 6. Valid near-tangent bodies refuse, one-sidedly.** Demonstrated.
- With a leg 1e-2 or 1e-3 rad off the tangent plane and the edge across the rim, one handedness passes and its mirror is `Uncertified`.
- Below about 1e-4 rad most refuse, some only after 80–120 s on the pair budget.

**NOTE 7. An edge leaning around the axis by 1e-9 rad or more is refused at ε 1e-9.** Demonstrated.
- The confirm or the end sides refuse it; 1e-12 rad passes. The PR body does not mention this.

**NOTE 8.** `a_slits_end_at_the_rim_and_recorded_on_the_wall_alone…` is red under none of the six breaks I ran, and the PR body names none for it.

## The claims
1. **Ruling: holds.** The readers I read take a wide `iso.at` outward: `present_two_sides` cuts at the far bounds, `within_touch` needs the whole enclosure past the side, and `move_side` goes outward. A wide value makes the two parts overlap. At body level NOTE 7 stops the case first, so only the unit row guards the hull.
2. **Slip: holds.**
   - Distance from the axis is convex along a line, so nothing between the ends is farther out than they are.
   - Squared distance is quadratic. With ends and middle within ε, the worst dip is about 1.25ε in, a quarter past ε. "At most half" is safe for a radius over about 2.5ε.
   - So the concession is up to 1.25ε, not one. The doc says so; the PR body's heading "the edge's one ε" does not.
3. **Slit ends:** MINOR 3 and NOTE 5. The seam was fine: a slit 1e-3 or 1e-7 rad from it passes, and one on it refuses.
4. **Sides: no miss.** Rod legs dipping 3ε to 1e5ε below the wall, and bore legs through it by 3ε to 1e-3, all refuse at three ε.
5. **Records: all refuse.**
   - A missing end is refused by name.
   - A missing edge–face record refuses on the pair budget, unnamed. I found no text claiming otherwise.
   - Tested on the unturned rod: the slit recorded on a cap, and the far end recorded on the wrong rim.
6. **Crossings: none passed.**
   - 56 block cases at each ε, rod and bore, upright and turned: beside the slit, and past its end by 3ε to 0.1.
   - A cavity 0.5ε, 0 or −3ε behind the slit refuses. One 20ε behind passes.
   - About 380 random must-refuse bodies (1e-9 and 1e-12) refused, all before the question. Asked anyway on 75 of them, it said crossing 59 times and refused 16.
7. **Planes: no difference found**, by reading `one_overlap` and `cells_in` against the old code, and by five plane slit rows, green. I did not run the merge base.
8. **Breaks:** all five bold ones are red where the table says. So is "no line on the chart". I did not run the two "every bound a vertex / no bound a crossing" breaks.

## Ratings
- **Idiom and structure: 4.** `cells_in` and `reads_inside` give one home each; `Unsaid` drops a check the plane makes.
- **Test quality: 3.** The breaks bite, but two rows overlook the sides (MINOR 1, 2).
- **Honesty of docs and comments: 3.** The derivations hold; four texts are untrue or stale.

## Style
- **Q2/Q4 (sure, matters most):** MINOR 4. The clearance comment is longer than its code and defends it by what fixtures happen to hold.
- **Q3 (sure):** MINOR 2, NOTE 8.
- **Q5 (sure):** MINOR 1, 3.
- **Q1 (likely):** `cut_on_boundary` already says what bounds a run on a curved face, for the confirm. `one_overlap`'s `Unsaid` arm answers the same question by another rule. NOTE 5 and MINOR 3 are the two disagreeing with each other or with the plane.
- **Q7 (unsure):** `Unsaid` as a third state makes each reader choose a default; resolving it in `cells_in` would not.
- **Q8 (likely):** `every_visit_at_a_tied_edges_end…` now asks four questions in one test, and is hard to read.

## Not checked
- `sweep`, its three bodies and every Boolean; `finish` itself, since these grafts have several outer shells.
- Walls with partial, oblique or glancing rims; `Interval` bodies; tier 3 on my bodies.
- The gate's listed reds; clippy. `work.py lint` is clean.
- Random bodies at 1e-6: the run stopped after 7, when the fixture refused a sliver. At 1e-9 and 1e-12 I stopped it at 309 and 362 of 400.
- My record-dropping and past-the-end sets timed out; I reran their must-refuse cases as a smaller set, all refused. In that set the bore ran only with slits ending inside the wall, since my bore has material above its rim.
- Scratch code is out of the clone, and none of my processes is running.
