

**Verdict: APPROVE-WITH-FIXES.** I found no pair certified wrongly. The fixes are to doc text and one missing test.

I ran topo's lib test binary at the frozen head at 1e-9, with my own scratch tests and run-time mutants. The checkout is restored.

**Oracle.** I drew about 6,500 random pairs:
- The plane face was the disc or the face outside it, in either sense, at any chart turn. About a third to a half of the turns were on or near multiples of 45°.
- The other face was either a plane sector through V at any angle and width, or a round wall. The wall had radius 0.01 to 5, its axis tilted up to 1.4 rad, its centre on either side, one-sided or both, reaching up to 3 rad round.
- Cells were 0.0005 to 0.3 wide. Ties and sides were computed from the true curvatures.
- "Meets elsewhere" means the plane section of the other face lies more than 5e-9 inside the trim, in both cells.

**Result.**
- About 2,250 pairs met elsewhere, and **none was certified**.
- About 1,300 clear pairs were certified only because of this PR.
- No pair changed its answer with the order of the faces.
- The first 1,800 draws used an oracle that missed a rim lying in the plane. The last 4,700 include it.

## Findings

**MINOR 1. The list of separators was not updated.** `injective.rs:25751`, sure, by inspection.
- `departure`'s doc calls itself "the one place they are listed", in the order tried. `planes_through`'s doc sends readers there.
- `halves_part` is a new reading with its own place in that order, and it is not in the list.

**MINOR 2. Two docs this PR made stale.** Sure, by inspection.
- `held_to_facts` (`injective.rs:25010`) says of `toward` that a part running on through `v` "holds both ends, and every edge is asked". `halves_part` now passes a `toward` for exactly such a part. Its soundness rests on why that is allowed, so the two texts contradict each other at the key step.
- `As::Over` (`injective.rs:13893`) names `across_the_line` as its only user.

**MINOR 3. The reason given for trying both axes is the rarer one.** `injective.rs:26886` and the body. Sure, demonstrated.
- Both say that along a column near the tangent "no plane parts" one half.
- I replaced the column with the bisector, so neither half is near straight, and allowed one axis only. The rows go red in the same places: `U` only reds both, `V` only reds the first.
- In one run of 2,200 draws, one axis alone failed 209 times on newly certified pairs. In 204 of those the bisector failed too.
- So the usual cause is likely that the curve is no graph over that axis (inferred, not traced). The stated reason accounts for the other 5.

**MINOR 4. No row guards the cut along the column.** `injective.rs:19639`, `:26933`, rows at `:49727` and `:49869`. Sure, demonstrated.
- With `cut_corner` given `None` (the bisector) in place of the column, both rows stay green.
- The first row's doc says that turning the chart puts the column "at any angle to the rim". It does, but nothing there depends on the column being the ray.
- The choice does matter: 6 of 414 newly certified pairs were lost with the bisector. One is the disc against an upright wall of radius 0.188, chart turned 1.957 rad, cells 0.05.
- The body's mutant table does not list this one.

**NOTE 5. The `parts` conjunct at `injective.rs:26944` is also unguarded.** Dropping it leaves both rows green, and changed none of the 414 pairs. It matches the two sibling arms, so I would keep it. Sure, demonstrated.

**NOTE 6. The body's own mutants check out.** I ran all five: off, each axis alone, no fact, both ends asked, far half taken as parted. Each reds what the table says.

## The claims

1. **The halves hold the face:** holds.
   - By inspection, `ray·n > 0` for both edges keeps each quadrant under a straight angle.
   - I cut the lower arc short inside the cell and gave it a spur bulging out past the circle. Every such pair refused when the cell's local boundary listed the spur.
2. **Own edge's fact only:** holds, and more strongly than the doc says.
   - `tangent_at` bounds the bend over the whole conic, so the far half's depth is bounded as well. Only the tier 3 fact is taken per edge.
   - "Two edges on one circle within ε but not equal" does not arise: `one_conic` compares exact values, and anything else is read as a run, which `runs_on` rejects.
3. **Plane half:** holds.
   - The wall leaning towards the far arc is certified from 0.07 rad down to 1e-6 rad off its ray, and refused at half the band.
   - The column is a point value, so rounding the ray changes nothing.
4. **One ε:** holds where tried. I moved the arcs' ends up to 0.9ε off V, separately or together, and the wall's corner into the disc. Offsets of 0.95ε certify in the readable poses, and 1.05ε and above refuse in every pose. Both ends 0.9ε along their own arcs refuses even a valid pair, which `present_cut_corner` admits under "What is lost".
5. **Tie side and sense:** holds, by the rows and both face orders.
6. **Must refuse:** no counterexample.
7. **Order in `first_order`:** sound, by inspection. The arm needs no shared edge, so the later cusp, arc-pencil and seam exits do not apply. A pair that `TangencyUnread` names cannot pass, since the ray inside the corner would have to be both on the carrier and strictly off it.
8. **Rows:** see MINOR 4 and NOTE 5.
9. **Docs and tracker:** see MINORs 1 to 3. `work.py lint` passes, with one unrelated warning.

## Style

- **Most important (Q1): the same conjunction is now written three times.** `tangent_at`, then `parts`, then `held_to_facts`, at `injective.rs:26421`, `:26606` and `:26943`. They differ only in where `toward` comes from. A fourth arm would copy it again. Likely.
- **`cut_corner`'s `by` (Q7).** `by.map_or([e.2, f.2], |by| [by, by])` (`:19699`) validates a given ray by adding it to itself. `ray_between` now does two jobs, choosing a bisector and checking a ray, and its doc describes only the first. Sure.
- **Redundant checks (Q7).** Inside the axis loop, `matches!(q.map, Map::Chart)` always holds for what `present_curved_as` returns as `Of`. Likely.
- **`halves_part`'s doc (Q2, Q8).** It is about as long as the code.
  - The first two paragraphs and the bullets read well to a newcomer.
  - "Where `y` lies under both halves" repeats the bullets and gives history ("is tried before this one").
  - The last sentence of "What is conceded" needs several readings.
  - The strongest fact, that the bend is bounded over both edges, is one trailing sentence in a bullet.
- **Line lengths.** `:26898` is about 117 characters, which rustfmt evidently leaves alone, and the doc line at `:49867` was not wrapped. Sure.
- **Tracker (Q5).** `two-walls-tangent-…-pair-budget` is filed already closed, at P1, and holds measurements that belong to the open TANG row. This PR does not edit that row, so whoever fixes it will not find the note that a sweep pin turns with the fix. Likely.
- **Test setup (Q8).** The first row builds a wall, ties and twelve turns in one function of about 140 lines, and its doc is a single paragraph listing every case. Unsure.

## Ratings

- **Idiom and structure: 4.** It reuses the existing cut, curve and fact readings. The third copy of the order-two check and the doubled `by` cost a point.
- **Test quality: 4.** The refusal cases are strong and the listed mutants are real. The cut direction, the one new parameter, is unguarded.
- **Honesty of docs and comments: 4.** The body is candid about what stays red and which runs predate the head. It misses three stale or incomplete docs and gives the lesser reason for the two axes.

**Style questions exercised:** Q1, Q2, Q3, Q4, Q5, Q7, Q8.

## Not checked

- 1e-6 and 1e-12.
- The three boss tests, sweep and step-import, and topo's fast set. The body's counts are unverified.
- Sphere, torus, cone and spline partners.
- A hole inside the cell. By inspection, `reach_holds_only` refuses it.
- Cost on real bodies.
- Clippy and the gate scripts.
