# PR 11970, the delta's review at 6d03ca24288: decisions, and the report

One MAJOR (D1), two MINOR that are taken, one row. Probes: boxfinish/probe-11970-delta at 67bafc616875d973161419664d54ae1662c217f8, `probe/review/11970-delta/` (`hunt repro` prints D1's table, `hunt loud` its error).

| Finding | Decision |
|---|---|
| **D1**, a plane that all but touches a curved wall along a short held edge is refused | **Cured here, before anything else.** The steps are below the table. |
| **D2**, `unreachable!` in `strut_before_next_real` | **Cured here**: what does `own` 15210.1 pass, and is the run that it finds a true one? If the corner's sides are wrong, they are put right. If the pose can't be read, it refuses by a typed error as main does (`ConsecutiveOnSectors`). A panic does not stay. The five poses go into a row, or the smallest of them. |
| **D3**, `short_side` names a vertex that has nothing to do with the failure | **Cured here**: among the held short sides, the one that its two ends read differently comes first. Where none is, the word of the refusal and the doc say "a short side", and not that it is the cause. |
| **D4**, half of "by bearing only under half a turn" is not pinned | **A row**, from `keels` 12.2. |
| NOTE, the arm "beside an edge off the plane" at a straight corner | One line in the code that says why a straight corner gives the same either way, or a row if it does not. |
| NOTE, `sweep` asked at one end alone survives | Goes with D1's cure. |
| Style: `corner_pass.rs`' header promises that the far corner reads what is past it | **Fix**, in the reviewer's words: the crossing falls at that vertex, or the join refuses. |
| Style: one argument in three places | **Fix**: it stays in `link/README.md`, and the other two link to it. |
| Style: the comment in `corner_passes`, `short_side`'s doc, `way_past`'s "No two callers" | **Fix**, with D1 and D3. |

**D1, how to go about it.** What the orchestrator reads in the code is a hypothesis, for the lane to check:

- In the repro the plane stands on the wall's tangent plane, turned by 5e-9 about the ruling that it holds. Rule (a) reads the two apart (`WallReading::Clear`) at the wall's long reach, 10, and a turn about the ruling acts across it alone, where the wall is a hundredth wide. So "clear" is not so there: the wall bends off the plane, and the turn is far under the band. That is the fault of `work/lever/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`, which the collared cylinder's row pins too.
- First look at what the collared cylinder (`a_collared_cylinder_grazed_about_its_seam_is_refused_as_a_sliver`) *returns* with the block off. If its two parts are right, the row was a pin of a refusal and not a guard: the block goes, and the row asserts the parts. The report says that the row goes red and not what comes out.
- If a wrong body comes out, the question is where the block is asked. Where the plane holds the wall's line at the corner, a reading of "clear" over the wall's reach along that line says nothing, and the graze is what tells the side. Either the graze is read there, or the corner reads as main reads it.
- **If neither is at hand within about an hour, a curved wall's corner reads as on main, whole**, and the rule of this PR is for flat faces, which its title and body then say. The curved ones get a row in pointlink. That is a good outcome and not a retreat: the flat faces lost nothing in 30,000 drawn poses at each ε.

**Measured before the push**: the reviewer's generator of prisms with arcs (`curv`), at its three ε and seeds: 0 lost of 15,072, 4,304 and 6,256, and no wrong body beyond main's; `own` and `flat` again, as the corners' code moved.

---

# PR 11970, delta review at 6d03ca24288, against main 4687c92b08d

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR, demonstrated. Claim 1 is false for held curved edges: main cuts these bodies right and the head refuses them. Flat faces lost nothing in any generator, and no wrong body came from a flat face.

## MAJOR

**D1. A plane that all but touches a curved wall along a short held edge is refused; main cuts it right.** DEMONSTRATED, sure.

Smallest repro, at ε 1e-9:
- Body: a prism 10 high over (0,0) (1,0) (1,1) (0.51,1) (0.5,1) (0,1). The side from (0.51,1) to (0.5,1) is an arc of bulge 0.2.
- Plane: through (0.5,1,0), normal (-sin a, cos a, 0), with a = π + 2·atan(0.2) + 5e-9. It holds the wall's ruling at the inner corner and cuts the square from there.
- Main: both parts right by volume. Head: `Reduce(SliverSector { .. SplitRuleRead::Sweep, margin 0 })`. The same by the reversed normal.
- Turns lost on this body (main right, head refuses):

| ε | turns either way |
|---|---|
| 1e-9 | 1ε to 50ε |
| 1e-6 | 1ε to 20ε |
| 1.37e-12 | 2ε to 50ε |

- With an arc 0.02 wide on a prism 1 high, 12ε and 20ε are lost at all three ε.

Cause:
- `corner_passes` (`splitting/neighborhood.rs`, the block `if sector.carrier != SectorCarrier::Plane && !grazed`) asks `sweep` at every held edge of a curved wall.
- Here the short rim arc is held by its length, while the wall reads `Clear` at its long reach. A quarter turn on from the rim is the ruling, which the plane holds, so `sweep` reads zero and refuses.
- With that block switched off, the three poses I checked (`curv` 1.7, 28.3, 28.5) come back right. It cannot simply go: `a_collared_cylinder_grazed_about_its_seam_is_refused_as_a_sliver` then goes red.

Drawn prisms with arcs, main right and head refusing:

| ε | poses | lost |
|---|---|---|
| 1e-9 | 15,072 | 55 |
| 1e-6 | 4,304 | 13 |
| 1.37e-12 | 6,256 | 24 |

- All 55 at 1e-9 are planes through a held ruling, turned slightly off the wall's tangent. Many cut off a large part of the body.
- The body's "No pose that main builds right is refused" is therefore false.

## MINOR

**D2. A panic where main refuses by type.** DEMONSTRATED, sure; the cause is unsure.
- `unreachable!` in `star.rs` `strut_before_next_real`, reached from `splitting/insert.rs`: "the arc (2, 3) of ..'s corner .. left .. or gained a half: no other run's mint touches it".
- 5 of about 63,500 `own` poses at 1e-9, and 1 at 1e-6. Main gives `ConsecutiveOnSectors` on all five at 1e-9.
- Repro: `CAD_TOLERANCE_EPS=1e-9 hunt-head own 15210 1 x`, pose 15210.1. Also 21.6, 12055.5, 12914.6 and 14925.1. All are Booleans of a slab and a block. I could not reduce it to round numbers (about 31,000 tries).
- It is a crash on a valid body, so I would fix it in this PR.

**D3. The refusal after a failed join can name an unrelated vertex** (claim 4). DEMONSTRATED, sure.
- `short_side` takes the first held short side, not the one that its two ends read differently.
- Of 654 such refusals where some edge is read differently at its ends, 25 name a vertex that is on no such edge.
- Pose `blame` 1029.6 names (-9.451,-3.025,1). The only such edge runs from (-9.886,-3.870,1) to (-9.790,-3.842,1), in another chain 0.9 away.
- Either prefer the edge whose two ends disagree, or have the doc and the body say "a short side" and not the cause.

**D4. `sides_passed` reading by bearing only under half a turn is half pinned.** DEMONSTRATED on the rows that I ran, sure of those.
- Reading by bearing at a straight corner too passes the 5 unit rows and the 7 files listed below. It is not equivalent: `keels` 12.2 goes from a build to `SliverSector`.

## NOTE

- **Mutant that may be equivalent.** The arm "under half a turn beside an edge off the plane", let fire at a straight corner too, passes every row I ran and changed none of 2,392 poses. Either a row or a line saying why it cannot matter.
- **`sweep` asked at only one end of a curved wall** also survives those rows, and changed none of the same poses. It bears on D1's cure.

## Claims

1. **False (D1).** Flat faces hold:
   - A's `flat`: 5,394 poses at each of the three ε, 0 lost, 0 wrong.
   - Mine (`own`: chains of 1 to 4 short edges at any bearing, slanted planes, Booleans): about 18,000 at each ε and 45,304 more at 1e-9, 0 lost, 0 wrong.
   - Slit tips held (`keels`): 3,200 at 1e-9, 0 lost, 0 wrong.
   - Main against head I did not run B's generator; I ran it on the head only (claim 3).
2. **No pose found** where both ends leave a side out and a wrong body comes out. My chains and slits hold such ends, but I did not count them. By reading, an edge classed differently at its ends makes the join refuse; likely, not proven.
3. **Holds.** I judged by volume, first moments and every vertex's side, then on the same pose turned in space, then by second cuts.
   - A's: 18,006 builds over the three ε, 0 wrong. A turned pose agrees except for about 23 flips between an answer and `Finish(Merge)` at 1e-9 and 1e-6.
   - B's, every eighth pose at 1e-9: 3,933 poses, 0 wrong, 0 panics.
4. **Partly false (D3).**
5. **Holds on what I drew.** 343 poses at 8 boxes each, 0 partings. Few boxes of real width close: 58 at width 1e-4, fewer when wider. In 40 tries, a corner that passes half a turn inside a box built no body beyond about ±3e-10, which agrees with the body.
6. **Partly.** On the named arm, firing only for the next edge, or only for the own edge, goes red in the unit row; the straight-corner mutant survives. Elsewhere, bearing at reflex corners and dropping the curved-wall question both go red.

**Limit of my curved judge.** It flags 5 volumes on head and 5 on main in the last 1e-9 batch, and 26 on each in the last 1.37e-12 batch. Most miss by about 1e-5 relative, which I put down to my quadrature. Two are NaN volumes at zero-size cuts. I did not run these down.

## Old findings

- A M1: cured. Its row is green at all three ε, and A's generator loses nothing.
- A M2: cured. The cone file is green at 1e-6 (the pin takes the new word).
- A m1, B MINOR 1 (`parting` of two bent walls): cured, the reading is out. By inspection.
- A m2, mutants 2, 3, 7, 9, and B MINOR 2, 3, 4: I saw rows or changed code for horn, trim and in-band ray, but did not re-run those mutants. Not verified.
- A m2, mutant 8: not looked at; disclosed.
- A m3 (`germ_line`'s argument): cured. The doc now covers whole corners and the face's reach. By inspection.
- A m4, B NOTE (row still open): cured, `status: closed`, `pr: 11970`.
- A n1 (comment on the in-band ray): cured. It now says what happens where the reaches differ. By inspection.
- A n2: a row is filed in `work/leafrecord`; seeds 95 and 114 not re-run.
- B NOTE, conic branch cut: a row is filed in `work/leafrecord`; its priority not checked.
- B NOTES, `entered_faces` and the accuracy of `parting`'s lines: not looked at.

## Style

Exercised: Q1, Q2, Q4, Q5.
- **Q5/Q4, `corner_pass.rs` header**: "whose own corner reads what is past it" promises too much. A far corner under half a turn beside an edge off the plane passes nothing. The result is right because the crossing falls at that vertex or the join refuses. Say that. sure
- **Q2/Q1, why a distance is not asked** is argued in three places: the `corner_pass` header, `link/README.md` ("An edge that a plane holds") and `work/pointlink/plan.md`. Keep the argument in the README and link to it from the other two. sure
- **Q4, the comment in `corner_passes`** ("no reading here does, however far the corner turns") defends the refusal that D1 shows is too wide. It should change with the cure. sure
- **Q4, `short_side`'s doc** does not say that the side may have nothing to do with the failure (D3). sure
- **Q2, `way_past`'s "No two callers read one corner"** is a statement that nothing enforces. likely

## Ran, and only read

- **Ran**: my crate with A's and B's generators, on head and main. The 5 `corner_pass` unit rows, compiled alone. 27 rows at 1e-9, 1e-6 and 1.37e-12, plain and under five mutants, from seven files: topo's `m3_pr2_reduce`, the two short-side files and the reflex-corner file; sweep's cones-apex, long-cylinder and short-ruling files.
- **Only read**: `short_side`, `leaves_past_the_band`, `insert.rs`, the README, DESIGN and audit diffs, the tracker rows.
- **Not run**: whole suites, slow sets, sweep's `all`, clippy, the gates, editor-core, spline faces.

Probes: commit 67bafc616875d973161419664d54ae1662c217f8 in /home/user/rv-11970, under `probe/review/11970-delta/`, not pushed. `hunt loud` prints D1's error, `hunt repro` gives its table, and `mutants.patch` holds the mutants. Scratch output is in /home/user/rv-11970-scratch/out.
