# Review of PR 10982 (`shell/round-used-up`, frozen head 29e181d8577)

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR. The general door still leaves one kind of edge unread, and the
part that shows it is an ordinary rounded block, which is this unit's own
subject. No body is built or refused differently from main in anything I ran.

Line numbers are the frozen head's. My probes are on `shell/review-10982`:
`crates/sweep/tests/review_10982.rs`, and a runtime switch `REVIEW_MUTANT`
in `crates/topo/src`. **Main is emulated by that switch (20), not by a second
checkout.**

## Findings

### MAJOR

**M1. The general door does not read an edge that it carries rather than
derives, so a rounded block still gets the old sentence about the wrong
face.** `replace_face.rs`, `offset_charts_staged`, 2718-2731. `turned_over`
is asked only where `plan.ends.is_none()`. The next branch
(`rooted(plan.start) || rooted(plan.end)`) reads the ends again and asks
nothing.
- Input: a block 60 x 5.5 x 30 mm, its front, left and right bottom edges
  rounded at 4 mm, shelled closed. The bottom flat is 1.5 mm wide. Build:
  `topo::shell(body, 0.0018)`.
- Gave: `ReplaceFaceError::Op`, about the **top** face: "the moved faces could
  not be put onto their offset surface: edge 23v1's description does not
  certify: this edge's parameter interval runs backwards by 0.0003 m". The
  same as main. No recourse.
- Also at depths 4.5 and 6.5 mm, at each of the thicknesses tried past the
  limit, and in the random block sweeps: one block at 1e-9, three at 1e-6,
  one at 1.37e-12.
- With the same `turned_over` and `used_up` read added in that branch (probe
  30), all four poses tried name the bottom flat: "a wall this thick leaves
  the flat face, 0.0015 m across, no width". So the reading is available there.
- It contradicts the PR's "All three offset doors read whether a moved edge's
  two corners reach or pass each other", and the tracker row's "Done when ...
  names the face ... from any door". The row would close on it.
- DEMONSTRATED. Sure.

### MINOR

**m1. With no face named, the sentence is about another face and advises
something that cannot be done, on ordinary parts.** `shell.rs` 1117-1122,
`replace_face.rs` `used_up` 6200. The fallback says "or turn a round wall so
that its seam stands farther from the other corner". It appears, on bodies
with no round wall or none with a seam to turn, for:
- a flat that tapers, just past its limit: it runs out at one end only, so its
  ring does not yet reverse. 60 mm long, 1.5 mm wide at one end and 0.01, 0.1
  or 0.5 mm wider at the other, at t 0.2% past the limit. The refusal is about
  the five-cornered end cap. At 1.2 times the limit the flat is named. A
  larger taper (12 to 16 mm) is not named there either;
- drafted or skewed blocks: 21 of 81 `MovedCornersPass` at 1e-9;
- the top of a drafted square box (40 mm cube, 20 degrees): both spans reverse
  together, so the area keeps its sign;
- any full-turned land or band. A disc of radius 14 mm with a 1 mm land
  between two chamfers has a seam on every wall, so `used_up` has no ring.
  In the turned sweep about half name none (22 of 44 at 1e-9, 30 of 48 at 1e-6).

"Use a thinner wall" itself was always true. DEMONSTRATED. Sure.

**m2. Where both faces beside the edge turn, storage order picks, and it can
pick the end face, which has not run out.** `used_up` 6247-6249
(`[a, b].find`). It needs a three-cornered end face with a long arc, because
only the chords are read.
- An ordinary part: a shaft of radius 10 mm cut to a D by two milling passes,
  the second taking the corner off. At t = 0.0074942 it says "the flat face,
  0.0039837705 m across", about the end cap. An independent grid integral
  leaves 12.4 mm2 of the cap's 296 mm2. The narrow side face ran out. The same
  shape made by extrusion names the side face.
- Random sections at 1e-9: 3 wrong picks in about 114. Two of them (seed 10982,
  #2 and #61) say "the flat face" where a cylindrical side ran out. In #15
  5.6% of the section is left.

DEMONSTRATED. Sure.

**m3. The width in the sentence is the passing edge's length, not the face's
width.** `used_up` 6250-6256. A strip 2 mm wide whose ends lie at 45 degrees
is "0.0028284271 m across". A round is given by its chord, and a triangular
bar's end by one side's length, "0.03 m across". On square-ended strips it is
the width. The field's doc says "along the edge whose corners pass"; the
sentence does not. DEMONSTRATED. Sure.

**m4. `unlogged` is given a predicate's name where it asks for the ledger row
that argues the case.** `replace_face.rs` 6235. The parameter is `ledger_row`,
and its doc asks for an F-numbered row of `docs/predicate-dimension-audit.md`.
All the other production calls that I listed pass one, and `draft.rs`'s
`turned_over` passes F75. No ledger row argues this one. The audit table's "recorded
nowhere" is also not exact: by `unlogged`'s doc the K samples still reach the
sink. BY-INSPECTION. Sure.

**m5. Two readings that a row should pin are not pinned.** Swapping the order
of the two sides (mutant 11) and dropping the recourse from the non-shell
sentence (mutant 15) leave every row that I ran green. The first is the pick
of m2. DEMONSTRATED. Sure for the 76 sweep and 52 editor-core rows; I did not
run topo's own suite.

### NOTE

**n1. The one-face door's new sentence is false where the neighbours stand
still.** `replace_face.rs` 1347-1354 says "the faces on either side of it move
in past each other". A drafted box whose top alone moves **out** by 0.02 gets
it. The top was moved, and its sides stood. DEMONSTRATED. Sure.

**n2. In one spot a flat bar in the band loses its name.** Planar door, 8 eps
past the limit: the edge is decided, the face's width (area over length) is
still in the band, and the sentence says to turn a round wall on a bar with
none. DEMONSTRATED at 1e-9 and 1.37e-12. Sure.

## A wrong body that main also builds, found on the way

**Not introduced here, and it needs its own row. The axial door builds a
cavity whose boundary crosses itself, because its cone-and-cap conic arcs have
no run to read.** `offset_axial.rs`, `offset_charts_together_staged`:
`arc_ends` is the domain of an arc that was minted *between the moved
corners*, so `forward_window` always sees it run forward.
- Input: the D-section with a cut corner of m2, revolved part of a turn about
  an axis 60 mm away (0.4, 1 and 2 rad), shelled closed.
- The extruded twin refuses at t = 0.00749. The turned one returns `Ok` up to
  0.00858 (0.4 and 1 rad) and 0.00885 (2 rad). At t = 0.0085, in (radius,
  height), the cavity's cut corner is at (0.061490, -0.000173) and its
  neighbour at (0.062252, -0.000500): they have changed places. That neighbour
  is 7.7 mm from the outer round, under a wall of 8.5 mm.
- An independent integral agrees with the cavity's volume to 1e-5 before the
  cut runs out, and parts from it after: 7% at 0.0085 (8.254e-8 against
  8.856e-8 m3).
- With a test of the moved chord against the old one (probe 31), t = 0.0076,
  0.0080 and 0.0085 refuse and name "the conical face", and 0.0070 and 0.0074
  still build.
- The bodies at 0.0076 and past it pass `validate_geometric`, and
  `validate_pseudomanifold` refuses them ("two edges crossing at (0.0608, ...)
  is an unrecorded contact"). Those at 0.0074 and less pass both. The emulated
  main gives the same at every size.
- It also falls under the PR's "all three offset doors read ...". For this unit
  I grade that as a claim to narrow or a gap to mark *Not yet*, and not as a
  blocker. DEMONSTRATED. Sure.

## Claims

| # | Verdict | By what |
|---|---|---|
| 1 no body changes | **held** | 0 flips against the emulated main. At 1e-9: sections 150 bodies, 1350 walls; blocks 47, 282; turned 60, 300; splines 3, 20. At 1e-6: 149, 1341; 51, 301; 60, 296. At 1.37e-12: 60, 540; 57, 337; 60, 300; 3, 20 |
| 2 the named face is the one that runs out | **fell in part** | m2. Every wrong pick found is listed there. Right on every strip and round between creases |
| 3 the width is that face's | **fell in part** | m3. Metres and the house's digits are right |
| 4 thinner wall is true; the older sentence is right | **first half held, second fell** | no named refusal in any sweep lacked a thinner wall that builds; m1 |
| 5 all three doors read this, and nothing else keeps an old sentence | **fell** | M1, and the turned D-section. No apex, seam or pole was read as a face used up |
| 6 in band stays undecided and says so | **held** | from 30 eps short to 30 eps past the limit at each door, at 1e-9 and 1.37e-12: escalates or refuses, never builds where main refused. n2 is a hole in the advice only |
| 7 off the decision record is right | **half held** | off the record is in the spirit of F75; m4 for how it is declared |
| 8 the rows can fail | **held, two survivors** | table below; m5 |

Mutants, run on 76 sweep rows (`shell_rounded_box`, `verbs_shell`,
`sf2b_r2_probes`, `shell_general_door`, one `shell_pipe_tee` row). `C`, `F`
and `R` are the new chamfer, flat-beside-round and round-beside-crease rows,
`A` is `an_adjacent_pair_crossing_...`.

| Mutant | Red |
|---|---|
| none | - |
| the other face / always the first / never | C F R / F / C F R A |
| planar / axial / general read off | C A / F R / F |
| planar, general: never name | C A / F |
| shell's sentence loses "thinner wall" | C F R |
| subject taken from the edge's plus side | F |
| `Zero` not counted / `across` read after the move | F / C F R A |
| **order of the two sides swapped** | **none** |
| **non-shell sentence's recourse dropped** | **none** |
| main emulated | C F R A, and the conical wedge |

Editor-core's 52 refusal and shell rows stayed green under the mutants tried
there (3, 9, 10, 14, 15). They pin the shape of the sentence and not its truth.

## Deviations

- Silent: the doors' coverage (M1, and the axial conic arc).
- Silent: the PR says that no face is named for "a seam sliding past a corner"
  or "a face with a seam or fewer than three corners". Tapered and drafted
  flats are neither, and get no name (m1).
- Silent: only the outer loop's chords are read, so an arc-sided end face can
  tie (m2); and the one-face door's sentence is new too (n1).
- Reported: the axial door's change of variant, the planar door as a third,
  the two re-pinned rows, and the scope left off the record.

## Rubric (1 to 5)

- **Idiom and structure: 3.** Typed, functional, fail-loud; but one question is
  asked in three ways at three doors, which is how M1 got through.
- **Test quality: 4.** Three rows go red for the right reason at each door; the
  tie and the edges carried whole have none.
- **Doc and comment honesty: 3.** `used_up` says what it leaves out; the PR and
  the row overstate the coverage, and m3, m4 and n1 say more than the code does.

## Style

Exercised: Q1 to Q5. Q6 and Q7 only in passing. Q8: I read the three doors,
`draft.rs`'s wall reading and the k_stats contract. The ones that matter most are **S1, S2 and S3**.

- **S1 (Q1). Three doors, three shapes of one question.**
  `offset_together.rs:452-469` decides the run inline, `replace_face.rs:2721`
  asks `turned_over`, and `offset_axial.rs:987-996` lets `forward_window`
  construct `MovedCornersPass { used_up: None }` and patches it in a
  `map_err`. The `None` that leaves `forward_window` means "not asked yet",
  and the same `None` leaving a door means "asked, and no face". The class is
  one reading with several homes, and both coverage gaps above are members.
  Sure.
- **S2 (Q5). The type says "width" and holds an edge's length.**
  `UsedUp::across` (`replace_face.rs:311-313`) has an honest doc, but its
  `Display` prints "{kind} face, {across} across", which a reader can take
  only as the face's width. See m3. Sure.
- **S3 (Q4). `turned_over`'s doc was written for derived edges and is now cited
  for all.** `replace_face.rs:6160-6175` is headed "Whether a derived edge's
  ends ...", and the enum's doc (522-526) speaks of "a moved edge". The gap
  between those two words is M1. Sure.
- **S4 (Q1). A second `turned_over` and a second turning test.** `draft.rs:1756`
  has `Wall::turned_over` with the same idea, an area that reverses, under F75.
  In `replace_face.rs` the name means an edge that reverses, and the local
  `turned` is the face. Likely.
- **S5 (Q2). `Option<bool>` whose two negatives are never told apart.**
  `used_up`'s `turned` (6209-6246) returns `None` for "no ring" and
  `Some(false)` for both "did not turn" and "could not be decided", and the one
  caller compares with `Some(true)`. The doc explains distinctions that the
  type does not carry. Sure.
- **S6 (Q1). The two refusal sentences are written twice.** `shell.rs:1109-1122`
  and `replace_face.rs:1347-1359` have the same two arms and differ in subject
  and recourse. The seam advice stands three times in `shell.rs` and three
  times in `replace_face.rs`. This is the house's present pattern, so the class
  is older than this change. Likely.
- **S7 (Q4). A module doc still names the retired refusal.**
  `offset_axial.rs:177` lists "the window's no-forward-window refusal", with
  the conical wedge as its row. That row now asserts `MovedCornersPass`. Sure.
- **S8 (Q3). Two rows assert the variant and not what is new in it.**
  `sf2b_r2_probes.rs:317`, re-pinned here, and `shell_pipe_tee.rs:216`, which
  is the PR's own example of the older sentence, match `MovedCornersPass { .. }`.
  Whether a face is named there can change unseen. Likely.
- **S9 (off target). The tracker row carries a "What `shell/round-used-up`
  changes" section**, a PR's account in a page that outlives it, while its
  "Done when" was widened to "from any door". Likely.

## PR 10916 (`shell/cavity-face-simple`)

Nothing here stands in its way. Two things to know when it is cut to fit:
its `corners_passed` should cover the edges carried whole that this unit leaves
unread (M1) and the cone-and-cap arcs on the axial door, where this unit's
reading cannot fire. If it maps to `MovedCornersPass { used_up }`, it inherits
the pick and the width of m2 and m3. I know that PR only from the brief and the
open tracker row, and have not read it.

## What ran and what did not

Ran: all rows above, through `with-build-slot.sh`; volumes near the limit (480
walls at 1e-9, 180 at 1.37e-12, worst excess past the pad 3.2e-14); the
one-face door; two independent Python integrals.

Not reached:
- a separate checkout of main: the comparison is against a switch;
- topo's own test suite, with or without mutants;
- run-out edges of spline walls beyond one bumped cap (a loft refused earlier,
  at `Fit`), shells with open faces past the limit, faces with holes;
- the interval and dual scalars, and a mutant of the editor's `across` fold;
- the gates, clippy and the rendered docs.

A killed build on 25 December was the machine's memory and not a source error.
I saw none of the material that the brief's isolation rule excludes. I wrote
nothing on GitHub and nothing on the unit's branch.

Times (UTC): started 25 Dec 04:12, stopped by a usage limit at 06:29. **There
was a break.** Resumed 26 Dec 07:13, ended 07:39.

Tokens, from my own transcript, each message id once: input 106, output 82,953,
cache write 2,803,908, cache read 9,813,778.
This leaves out the last step, which sends this report.
