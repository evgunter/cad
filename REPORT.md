# Review of PR 10930 at d0706226e5 (reviewer r1)

## Verdict: NOT-MERGEABLE-AS-IS

What the shell builds beside an opening is right wherever I could check it from outside. The check that keeps an end out of the rest of the body has two holes. Through each, an operand that opened correctly on main now opens to a body that overlaps itself, with no error. Separately, more openings are lost than the body lists.

All probes are on `shell/review-10930-r1`, under `r1-probe/`. Scripts are run with `r1-probe script <file>`. "Winding" is the generalized winding number of the result's own mesh at a point: 0 is outside, 1 is inside, 2 is material counted twice. "Main" is the merge base, 62b8bc499b.

## MAJOR

**M1. A wall's end that runs into another solid of the same body opens in silence.** `crates/topo/src/shell.rs`, `rims_clear`. DEMONSTRATED, sure. Regression against main.
- Input (`scripts/lid.txt`, `clo`): a trough 30 mm wide at the floor, 50 mm at the mouth, 10 mm high, 40 mm long; a separate block (a lid) in the same body, its underside 0.2 mm above the mouth. Open the mouth at t = 2 mm. The leaning ends rise 1.41 mm, into the lid.
- Head: `Ok`, winding 2.0 at (-9, 10.6, 20), at (39, 10.6, 20) and at (-9, 10.6, 5) mm. Main: `Ok`, flat rim, no overlap.
- The same with a block over one side only (`cbo`), a flared round cup under a lid (`fllo`), and 22 of 24 pyramids standing point down over the mouth (`needle2.txt`, `needle3.txt`; the other two were read at a point outside the overlap, so I claim nothing for them). The overlaps are up to about 1 mm deep.
- Cause: the exemption for another solid that *rests* on the opening tests for `Crossing::Coincidence`. `clearance::embedded` also answers `Coincidence` when two faces cross transversally, since a crossing always holds two coincident points. So a real crossing with another solid is exempted too.
- Shown by a mutant: with the exemption removed (M20), the lid is refused at t = 0.5 and 2 mm and still opens at t = 0.1 mm, where the ends stay clear. No existing row goes red under M20, so nothing covers the exemption either way.
- README O4 says "The faces of two solids are never read against each other". That was safe while a shell stayed inside its operand. An end that rises above the opening ends that premise.

**M2. The part of the inner wall that is lengthened above the opening is never checked.** Same function. DEMONSTRATED, sure. Regression against main.
- `rims_clear` asks about the end faces and the steps only. Where a mouth widens, the inner wall also grows, from the opened plane up to the end's inner edge, outside the operand. Nothing asks what it meets there.
- Input (`scripts/inner2.txt`): one solid. A trough with 45° walls, 20 mm high; an arm fixed to its closed end reaches over the mouth and carries a point that hangs down into the space between the end and the lengthened inner wall. t = 2 mm.
- Head: 22 of 24 such bodies open with winding 2.0 at points up to 0.13 mm inside the doubled material (for example `j22`, at (-18.558, 21.045, 25) mm). In that one the doubled stretch is more than 1 mm long.
- Control: in the 2 that refuse (`j19`, `j20`) the point also crosses the end, and the message is the right one ("its end runs into another part of the body").
- Main opens all 24 with no overlap.
- The body discloses that a pair the question cannot answer is let through. This is not that case: the pair is never asked.

**M3. The openings lost are a much wider class than the body lists.** `crates/topo/src/shell/rim.rs`, `corner`/`step` ("two walls beside it end at different heights, and the edge they share inside is curved"). DEMONSTRATED, sure of the fact, likely as a blocker.
- The body lists a wedge of a cone, a wedge of a ball's zone, and a round bar with a flat. The class is any extruded part with an arc side, opened at a side next to that arc, unless they meet at a right angle.
- Smallest case (`scripts/plate.txt`): a 30 x 20 x 20 mm block with one side bulged (bulge 0.2, a 3 mm rise, or 0.02, a 0.3 mm rise), opened at the neighbouring flat side at t = 2 or 1 mm. A hollowed side does the same (-0.2). Main opens all three; the head refuses all three.
- Survey of 200 seeded operands (stars, drafts, holes, slants, wedges, turnings), 1,756 openings tried on both. Main opens 714 and the head refuses 93 of them, all with this one message. 61 of the 93 are plain extruded prisms, out of 166 such openings on main. The other 32 are cone wedges.
- The gain is real as well: 245 openings refuse on main and open here.
- README's *Not yet* states the class rightly ("a step along a joint that is curved"). The body's "What is lost" does not, and the reader is asked to weigh that list.

## MINOR

**m1. An opened cup with drafted walls and rounded corners cannot be shelled again.** Not listed as lost. DEMONSTRATED, sure. The cups with r4 to r6 corners that I got to (4 of 4) refuse a second shell of 0.3 mm, either undecided in the band or "would meet a fitted neighbour". A sharp cup whose four drafts differ refuses too ("4 planes meet"). Main shells each of them again. `cups use`.

**m2. The band decisions of this PR are held by no row.** DEMONSTRATED for the 214 shell rows of `sweep`. Turning an undecided answer into Zero in `square_end` (M9), in `rim.rs` (M10), or into "not one surface" in `one_surface` (M23) leaves every row green. The behaviour itself is right today (claim 5).

**m3. Steps are held by no crossing row.** Leaving the steps out of `rims_clear` (M22) turns nothing red. DEMONSTRATED.

**m4. The user-facing text of `Node.shell` in Python is now false.** `crates/pncad-py/src/py/doc.rs:3508-3513` says "the chart's rim is its FIRST designated face" and "a dome's cap keeps every face as a branch of a seamed band, each named for its own designation". Neither exists any more, and `docs/GUIDE.md` now says otherwise. BY-INSPECTION, sure.

## NOTE

- **n1.** An end that lies on a face of the same solid to within the band opens in silence: an arm's underside 5 to 9 nm below the end's plane gives `Ok`, and from 11 nm on it refuses (`nearco.txt`). This is the disclosed let-through, and at that size I see no harm. DEMONSTRATED.
- **n2.** The body cites `work/shell/asking-whether-a-rim-crosses-a-face-is-most-of-an-upright-opening.md`, which is not in the tree at the frozen head. The body has moved past it (the round bar with a flat as well). Sure.
- **n3.** Splitting an r4 to r6 cup with a box across a corner, the two parts add to the whole within 1e-3 to 1e-2 mm³, against 1e-11 on main. That is about 2e-6 of the volume, and I take it for the quadrature over the patches. Unsure.
- **n4.** Between the band and square there is no smooth change of face count: 14 faces at a lean of 5e-7 on all four walls, 11 at 1e-9. Expected from the design. Names change there too (`Rim` against `RimEnd`).

## The claims

1. **The body is O4's: held** for what builds. Ten cups, sharp and rounded, narrowing, widening, mixed (drafts to 0.5, t to 3.9 with r4): 0 of 30,000 random points near the surface disagree with a membership test written from the definition. Three bars agree with a 2D version (0 of 3,900). A plate with a tapered round hole, worked by hand: 20847.365976 and 21088.661361 mm³, both equal to the kernel's to the last digit printed.
2. **No wrong body in silence: fell**, M1 and M2. Everything else I tried held: holes, pockets and bosses (straight, tapered, undercut), 2 and 3 opened faces at a corner, voids opened from inside, re-entrant corners, necks, domes, quarter ball, half cone, waist, t up to the radius, parts of about 1 mm at t = 0.025 and 0.05, parts of 10 m, and parts turned and moved 10 m. No overlap in the 866 openings that the survey built.
3. **An end that runs in always refuses: fell.** It holds within one solid when the end itself is what crosses, down to about 10 nm, coincident faces included. It fails for another solid (M1) and for the lengthened inner wall (M2). An end wholly inside another solid is let through as well.
4. **The step: held.** Flat, turned right and at the right height in the cups with three different leans at t = 2. Zero height gives no step. An in-band height refuses.
5. **Decided once: held.** Leans from 1e-9 to 1e-4, put on different walls in turn: the same answer for each wall wherever the operand built, and a refusal wherever the height falls in the band. By inspection there is one reader per adjacent pair, `corner`. See m2 for the rows.
6. **The rational patch: held.** 19 patches, on cylinders and cones, at 61 x 13 points each. The foot on the wall lies in the opened plane to 4e-17 m, the depth runs 0 to t to 7e-18 m, and the patch holds the wall's normal to 1e-14. The test uses only the operand's cylinder or cone.
7. **The body is usable: held in part.** Mesh, mass, booleans through a flat end, a corner and a plane cut: right. STEP comes back for sharp cups and not for rounded ones, as the body says. Shelling again is an unlisted loss (m1).
8. **Nothing lost beyond the list: fell** (M3, m1). Volumes, over the 621 openings that build on both: 317 agree, 150 are larger and 154 smaller. I checked the direction on the five cups that lean one way all round, and it is right on each: less where the mouth narrows, more where it widens.
9. **Names: not settled.** By inspection: `RimEnd` takes the place of `HoleRim` in the enum, so later hashes stay; the sets are sorted; steps are named by the corner alone, and a corner shared by two regions seems always to refuse. I wrote no document probe and ran no duplicate or hop.
10. **`opening_depths` decides no point: held** by argument and by the membership test. It does refuse openings: the neck (body), at 1.299 mm of a possible 1.73. I found no ordinary opening that refuses for it alone. With it off (M14), 9 rows go red.
11. **The rows: held for the geometry, weak for the guards.** Mutants, over 214 shell rows, none red without a mutant:

| mutant | rows red |
|---|---|
| step dropped / height 1% off / turned | 15 / 13 / 14 |
| ends never merged / always merged | 61 / 12 |
| `rims_clear` off | 1 (`an_end_that_runs_into_the_body_refuses`) |
| steps not asked there / other-solid exemption off / own-wall exemption off | 0 / 0 / 0 |
| cylinder patch inner edge at 0.99 t / cone's at 0.98 | 8 / 2 |
| patch turned over | 8 |
| band read as Zero (two places), one surface in band | 0 / 0 / 0 |
| `WallRises` off / `RimRuns` off / nesting inverted | 1, for its wording / 1 / 53 |
| no steepest place / patch not carried past its edge / `outside` inverted | 1 / 1 / 0 (names are tested in `editor-core`, not run) |

  Many of these go red through a kernel certificate and not through the row's own number. I found no removed row that guards something still in the tree; that is by inspection of the names only.
12. **Cost.** Release, `debug-assertions` on, quiet machine, t = 2 mm, median:

| opening | main | 8b2af0c770 | head |
|---|---|---|---|
| plain box | 1.8 ms | 5.6 ms | 5.6 ms |
| upright cup, r4 | 7.3 ms | 58 ms | 60 ms |
| box, all edges but the top's rounded | 42 ms | 88 ms | 90 ms |
| box, all edges rounded | refuses | refuses | 136 ms |
| cup narrowing by 5°, sharp | 1.8 ms | 39 ms | 40 ms |
| cup narrowing by 5°, r4 | 16 ms | 2.53 s | 1.84 s |
| cup widening by 5°, r4 | 16 ms | 2.42 s | 1.80 s |

  The drafts are 5° on two sides and 3.3° on the other two. The head is not slower than 8b2af0c770: the rounded cups are about a quarter faster and the rest is level. The two are 198 files apart under the paths I compared, merges of main included, and I did not find which change did it. Against main the rounded cup is about 110 times slower and an upright one 8 times, as the body says in kind. An earlier run at the head, just after other work, gave 2.3 to 2.4 s, so the cup's figure moves by a third with the state of the machine.

## Deviations

Reported: STEP, wedges, the round bar with a flat, cost, `HoleRim`, the disclosed let-through. Silent: the width of the lost class (M3), shelling again (m1). "One routine makes a set of faces thick" (O4) is not what the code does; the *Not yet* beside it covers only part of that.

## Rubric

- Idiom and structure: 4. `square_end.rs` is one clean question with one answer. `rims_clear` is where the reasoning about "what is new outside the operand" was left half done.
- Test quality: 3. Closed forms from the drawing, meshed. But the guard has one crossing row, and no row for its exemptions, the steps or the band.
- Doc and comment honesty: 3. The body is candid about what is least sure. Old-rim wording survives in several places, one of them user-facing.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 lightly.

- **(matters most) Q4, class: the old rim's vocabulary outlived the old rim.** Sure.
  - `crates/pncad-py/src/py/doc.rs:3508`, as in m4.
  - `crates/editor-core/src/node.rs:2051` and `:2056`: "re-authored as annular rims", "each designated chart is lifted into a rim".
  - `crates/topo/src/shell.rs:6`, `:1524` and `:1528`: "leaving annular rims", "the designated faces do not become holes, they become rims".
  - `crates/topo/src/shell.rs:1295` and `:1335`: `rims` is "one row per designated CHART". It is now one per opening, and an opening may join several charts.
  - `crates/topo/src/shell.rs:2187` and `:2192`: "a rim face stands for a whole chart", and a link to `RimNaming::ring`, a field that is gone.
  - The body's Sweep section says the old rim's other readers were taken. It swept code and not prose. I would look next in the verb crate and the demos.
- **(matters most) Q5, `rims_clear`'s doc promises more than it does.** `shell.rs:2051`, "No end of a wall passes through another face". It holds neither for another solid (M1) nor for the wall lengthened beside the end (M2), and only the let-through is stated. Sure.
- **Q2, the comment is doing the type's work.** `shell.rs:2119`: "Another solid may rest on the opening ... with a record that says so." The code never looks for that record. It infers rest from the kind of witness. Sure.
- **Q3, an unguarded exemption.** The other-solid and own-wall exemptions can each be deleted with every row green. The own-wall one may only save time; if so, nothing says that. Likely.
- **Q5, `NO_KIND` is slightly untrue.** `rim.rs:79`: "neither straight nor a circle its surface turns with". A slanted plane's cut of a cylinder or cone is neither, and is built. README has the full list. Sure.
- **Q7, `opening_depths` samples a curve.** `shell.rs:3832`: the lean is read at both ends, the middle and one "steepest" place, and "steepest" only for a flat opening. For a curved opening beside a curved wall, three samples stand for a maximum. A short depth can only refuse later, so this is taste. Unsure.
- **Q1, two ways to say "a rim face".** `emit_shell` finds a step's corner by searching the struts for one that shares an edge with the step, although `rim.rs` knew the corner when it made the step. `risers` and `high_vertices` do carry it. Likely.

## Executed, and not

- Executed: the probes above on the head and on main; the cost probe on 8b2af0c770 too; 23 runtime mutants over 214 `sweep` shell rows at opt level 1.
- Not executed: the editor-core, Python, viewer and demo suites; interval lanes; other tolerances; clippy, rustdoc and the gates; any document, name or hop probe (claim 9); opening shared by faces of two solids; the STEP file in another reader; which part of the cost each step takes.
- Isolation: a `grep` over `docs/` printed one line each of `docs/DUAL-REVIEW-LOG.md` and `docs/dual-review-log/rows/PR-4191.md` (the start of an October row on another PR). I opened neither, and nothing here rests on them. No commit carries a trailer. Nothing was posted on GitHub.
- Start 2026-12-25 02:09:57 UTC, end 2026-12-25 03:22:39 UTC.
- Tokens, each message id once: input 222, output 110,441, cache write 551,144, cache read 27,699,455. Read just before this was sent, so the sending itself is not in it.
