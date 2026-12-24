Review report, PR 10411

# Review report, PR 10411

**Verdict: APPROVE-WITH-FIXES.** I found no crossing pair certified. The covering conclusion holds, though two steps of its written proof do not. One finding loses good face pairs in wide cells, and several statements are false.

## Findings

**1. MAJOR (sure, demonstrated on faces; no body found). A wide cell still refuses for good what a small cell now certifies.** `injective.rs:12209` (`unread_corners`), `12320` (`beside_curve`), `18438` (`visits_unread`).
- `unread_corners` was not told of the new reading, so four walls at V with three or more curved are still "read at no depth".
- When the cell also holds a far vertex or a fifth wall, `visited_alone` is `None`, so that `Structural` stands.
- If both faces pass V more than once, both are `Structural` there. `stuck_together` (`26019`) then returns `Refuse`, not `Split`.
- Run: two perpendicular plane faces with two visits each, V shared alone, locals from `Local::of`, in cells `±half`:

| half | presented | pair |
|---|---|---|
| 0.6, 0.55, 0.4 | Structural / Structural | `Refuse(Uncertified Departure)` |
| 0.2 down to 0.01 | Ok(2) / Ok(2) | `Certified` |

- It happens with four arcs or three on the first face. With a partner that passes once, the wide cell only splits.
- `stuck_together` says it "only refuses what exhaustion would, PROVIDED each part's locus is true". This PR makes that locus false, as it does the docs of `unread_corners` and `beside_curve`.
- It is no regression, since main refuses at every size.
- I crediting `visits_at` in `unread_corners` as a run-time switch and asked 672 verdicts of real bodies (the curved notch against corner pinches, all ops). No verdict changed.
- If you know no such body reaches the walk, this drops to MINOR with a tracker row.

**2. MINOR (sure, demonstrated). "A reflex visit refuses" is false for a visit of two lines.** `injective.rs:18474`, and the body's "Still refused: a face with a reflex visit".
- On a plane, two lines go to `pieces`, which reads any angle. Beside a curved visit, two-line visits of 180°, 200° and 230° return `Ok(3)`.
- With one arc they return `Local` in the cell run, so "is `Structural`" is not what the caller sees either.
- The reading is sound: `pieces` covers a reflex sector. Only the text and the test's premise are wrong.

**3. MINOR (sure, demonstrated). Two steps of the covering proof are not as written; the conclusion holds.** `injective.rs:18487-18498`.
- *"Beside `V` … it is zero there."* This assumes that each loop pairs the edges bounding one sector. The `sectors` comment (`10896`) says the opposite: "however the walks pair the edges".
  - A walk paired across (arrive 60°, leave 120°; arrive 170°, leave 0°) is read, `Ok(3)`, and there the difference is 1.
  - All the proof needs is that it is never negative, which holds because some point beside V is off the face.
- *"Does not come back ([`leaves_line`])."* This is stronger than needed. If a wall did re-enter R inside Q, an integer side count that is 0 off Q still gives the result.
- The other cases I checked hold: overlap, crossing or tangent walls, a ring, an edge leaving the cell, and a closed edge. `visits_at` refuses closed edges, slit ends and twice-used edges by its count.

**4. MINOR (sure, demonstrated). The widening guard can have a row; the body says none can.**
- Take a cell whose side ends 1e-3·ε past V, and the second visit slid 0.9ε. The first piece's `x.1` is 3.39e-11 with the widening and 7.1e-13 without it, so asserting on the piece's range would catch its removal.
- The proof does need the guard: without it the regions share only the cell, and nothing ties the count to V.

**5. MINOR (sure, demonstrated). Guards whose removal leaves all eleven visit rows green:**
- `visits_unread` always returning the visit's error, or always `Local`. The Structural/Local choice of claim 8 is untested, because the rows assert `.is_err()` (`visit_rows.rs:252, 253, 289, 294, 306`). The doc above `252` says "as its walls together are read", which is not asserted.
- `Among::near` using the cell's middle, and the per-corner turn shift in `read_visits`. The only cylinder row sits at u = 1, away from the seam.
- `visited_alone`'s shared-wall and `v != held` tests.
- Either half of `visits_at`'s check, removed alone.

**6. MINOR (sure, inspection). README bullet, `crates/topo/README.md:767`.**
- It says any face passing a vertex more than once is read. Not read are a reflex visit with a curve, four coordinate lines on a cylinder, and a curved wall there that is shared.
- CLAUDE.md asks for a *Not yet* with a tracker link beside such a rule. I found no row for the reflex curved visit, though a ring touching the outer loop at a vertex is one.

**7. NOTE (sure). Tracker rows.**
- `a-quadrants-frame-…` cites `slides_within` as already in `present_curves_corner`. No source at this head has that name.
- It and the closed row cite `probes/small-balls-and-pinched-walls/…`, which is not in the tree.
- `a-chart-face-pinched-…` gains "It is `Structural` there", which this PR makes stale.

**8. NOTE (sure).** The body's results are for `30b0db8de09`, not the frozen head `f49d455de93`.

## Claims that held

- **No crossing certified (7).** I used my own polar-angle oracle on faces with 2 or 3 visits: lines and arcs, sectors from 1e-6 rad to nearly π, bends to 25/m. Partners were aimed 1e-5 to 0.3 rad off a wall, cells were off-centre, and some sectors overlapped.
  - Planes: 6,500 pairs, 2,497 crossing, none certified; 468 clear pairs certified, 49 of them with a sector under 1e-3 rad. Partners included faces of two visits.
  - Cylinder, near the seam and a turn away: 1,789 pairs, 526 crossing, none certified; 501 clear pairs certified.
- **The grant (6).** In the runs above, every multi-visit certificate also held for each visit alone. With slides to 1.3ε, 2,356 certificates gave one exception. That face was read as one half-plane, not by visits, and the uncertified lone pair shared no point.
- **Region (3).** `leaves_line` is asked over the widened region.
- **Other visits' walls (4).** Each visit holds its own walls over a region containing the hull, and any refusal or missing wall refuses the face. A vacuous two-line visit is sound.
- **Cylinder turn (5).** Moving the cell a whole turn changed no reading.
- **Cells read before (8).** By inspection, `read_visits` runs only on an `Err`, and `sectors` is a straight extraction.
- **Bodies.** Against the reading switched off, 7 bodies go from Refused to Embedded and none is lost. Unchanged refusals took up to about twice as long, but machine load differed between runs, so I draw nothing from that.
- **Rows (10).** I reran five of the body's removals:

| removed | red rows |
|---|---|
| whole reading | 10 |
| a visit dropped | 10 |
| unread visit skipped | 3 |
| reach not asked | the row named |
| walls not held in the quadrant | the row named |

- `visit_rows` passes at 1e-9, 1e-6 and 1e-12. `curved_notch_pinch`'s new row passes at 1e-9 and 1e-12. Topo's fast `injective` tests: 871 passed.

## Ratings

- **Idiom and structure: 4.** It reuses the existing readers and shares `each_visit`. Against that, an `Option<&Among>` runs through five functions with two new `too_many_arguments` allows.
- **Test quality: 3.** The geometry rows are strong and held to closed forms, but refusal types, the seam and two-visit partners are untested.
- **Honesty of docs and comments: 3.** The conceded gaps are mostly named, but findings 2, 3, 4 and 6 are statements the code contradicts.

## Style

- **Q4, matters most** (sure): finding 1 is a premise ("no corner reading reads this at any depth") that the PR invalidated and did not sweep. Look also at other callers of `corner_read` and `beside_read`.
- **Q1** (sure): the covering argument is now written twice, at `sectors` (`10885`) and `read_visits`, by different proofs that disagree on pairing. "Which corners are readable" also lives in two places, the readers and `unread_corners`.
- **Q2** (likely): `read_visits`' doc is longer than its code, and its false steps are in the longest part. `quadrant` takes `walls`, then shadows it with `among.walls` halfway down.
- **Q3**: finding 5.
- **Q5** (sure): `stuck`'s comment "A plane's pieces" (`24805`) now covers a cylinder's `Sectors` too.
- **Q6**: finding 6.
- **Q7** (likely): `among: None` at every old call site suggests passing the region and the admitted walls instead of an option.
- **Q8**: read `departure`, `sign_on`, `stuck_together`, `beside_curve` and `walk_from_vertex` around the change.

## Not checked

- Finding 1 through `clearance::embedded` on a body.
- Slow sets, the rest of sweep, clippy and the gates.
- My oracles at 1e-6 or 1e-12, and slid visits on a cylinder.
- Whether main's known reds are unchanged; I met no red.
