# Review of PR 12187 at 979c0c0471e

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no wall pair deeper than the coincidence band that the new
gate lets through, by a search that does find them once the code is broken. What wants fixing is text, and one
decision that the text hides (MINOR 1).

## Findings

### MINOR 1. A touch at a corner that is no joint now passes, for straight edges too, and the gate's doc says both that it refuses and that it is a joint
`moved_walls_cross` doc, `MovedWall::cut_counting` (`crossing`), `crates/topo/src/shell.rs`. DEMONSTRATED at the
gate, not on a body. Sure.

- `bin/direct` at ε 1e-9. Wall B is a rectangle in `z = 0`. Wall A, in `y = 0`, has a tooth whose tip dips
  0.9 ε under `z = 0`, and the walls share no vertex. The tooth's side rises at slope `m`, and B ends between
  the place where that side meets `L` and the tip.

  | side | m | true overlap along L | main | this PR |
  |---|---|---|---|---|
  | straight | 1e-2 | 80 ε | crosses 80.0 ε | clear |
  | straight | 1e-3 | 800 ε | crosses 800.0 ε | clear |
  | straight | 1e-4 | 8000 ε | crosses 8000.0 ε | clear |
  | arc | 1e-2 | 80 ε | crosses 14.6 ε | clear |
  | arc | 1e-3 | 800 ε | crosses 55963.5 ε | clear |

- The depth is under one ε, as the author says, so I do not call it a wrong body. But three texts disagree:
  - The same doc, higher up: "and so does Zero, a touch away from where the faces are joined" (it refuses).
  - The new paragraph: "an overlap that shallow is a touch **at the joint**". There is no joint here.
  - The tracker row's "What is owed": "A touch away from the vertex must still refuse."
- `only_a_band_deep_overlap_is_a_touch_at_the_corner` pins the lenient answer for an arc, on such an unshared
  corner. So it is chosen, but not reported as a change of what the gate refuses.
- The straight-edge half is wholly silent. The title, the row and the brief speak of arcs. `crossing` moves the
  place for line and conic edges as well, from the edge's own root to the corner's height.
- Owed: say in the doc that a touch no deeper than ε at any corner, shared or not, passes, and fix the other
  sentence. Or keep the root as the place where the corner is not shared.

### MINOR 2. Three things the rows do not pin
`ArcPiece::sure_height`, `cut_counting`. DEMONSTRATED by mutants (table under claim 9). Sure.
- **The units.** With the last `* width` dropped, `sure_height` is metres per parameter and not metres. All 16
  unit rows and 28 body rows stay green. Every unit row's arc runs over `[0, 1]`, where the first piece's width
  is 1. The audit row claims metres, and nothing holds it to that. A row over a window of another length would.
- **`Stand::clear`.** Letting a piece leave towards an end that is not decided off `L`: green everywhere, and no
  miss in 1200 random pairs. It is nearly implied: a Positive `sure_height` is already over 10 ε. See Style 2.
- **The bend doubled**: green. It is the safe direction, so this is only a note on tightness.

### MINOR 3. A closed row still says that a reflex wedge refuses here
`work/shell/a-cone-wedges-apex-corner-beside-two-moved-caps-is-read-as-a-pole.md`, "Closed": "A reflex one
refuses at the crossing gate". This PR makes that false. BY-INSPECTION, sure.

### NOTE 1. An arc nearer to along `L` is still told that its walls cross
DEMONSTRATED at the gate (`bin/direct`, arc, slope 1e-4, ε 1e-9). The walls are 1000 ε apart along `L` and the
answer is "crosses 61066.7 ε" (main 43285.7 ε). The corner piece should clear. By my reading, the stretch after
it, which lies closer to `L` than a piece is long, spends `ARC_SPLIT_BUDGET`. The doc admits this only for "an
arc along `L` at the corner", and the row is closed without it. I met it on no body, so it may stay, but the doc
should say it. Sure of the answer, likely of the cause.

### NOTE 2. "Every edge there names the corner's own height" is not so for a conic
`cut_counting` passes `at(from.0)`, the conic's own point, where lines and arcs pass the vertex's. The two differ
by what the weld allows. Harmless, but the sentence is wrong. BY-INSPECTION, sure.

### NOTE 3. A few near-touches change their words
On 13,889 random pairs read by both sides, 103 went from `OffsetsCross` to undecided, each with a true overlap
of 77 ε or less along `L`, and 5 went from undecided to `OffsetsCross`. None that main cleared is refused.

## The claims

1. **No crossing let through: held past the band, fell within it** (MINOR 1).
   - `bin/fuzz` draws two walls on a common line, reads them by the gate, and reads them again by an oracle that
     shares only the carriers' point evaluation: dense sampling, bisection, parity, distance to the boundary.
   - It draws lines, polynomial and rational Béziers, splines with a simple knot and with a crease, whole and
     parted spirics, one-corner loops, holes, several corners on `L`, corners of both walls on `L`, a shared
     corner, reversed carriers, slants from 1e-6 to 1, and offsets up to 0.98 ε.
   - 8000 pairs at ε 1e-9 and 8000 at 1e-6: **0 misses** deeper than 3 ε.
   - The search can see: over 1200 pairs a zero bend gives 160 misses, "always leaves" 160, a doubled slope 4.
     Over 900, half the bend's factor gives 3.
   - 382 pairs that main refused or left undecided now clear. Their largest true overlap is 7e-15 m.
   - Not drawn: circle and ellipse edges, and periodic splines.
2. **`sure_height` is a lower bound: held.** The proof is right: `C′` is Lipschitz with the bound across a piece
   short of a crease, and `accel_upper_bound_over` counts a crease at the run's very end, so a one-sided `C′` at
   a creased corner is never trusted. The result is metres, unpinned (MINOR 2). A spiric reads its period's
   bound, which is looser and safe. At `f64` a rational bound is rounded and not certified, as elsewhere.
3. **Known to the band only: held for the depth.** A point that is in both walls but missing from a reading is
   missing from one wall's set, so it is within ε of that wall's edge. Two errors do not add. "At the joint" fell.
4. **A corner counts once: held**, by the unit rows and the fuzzer. A corner in band still escalates
   (by inspection: the same `?` as before).
5. **Its own height: held.** One `line` serves both walls, and a shared vertex holds one point. NOTE 2 excepted.
6. **An undecided piece only grows the set: held.** Anything but Positive falls through to the ball, which holds
   the arc, its chord and the corner.
7. **Nothing newly refused: held.** Bodies (`bodies/`): a cone or a frustum with one or two slanted bites, at
   six walls, on both sides.

   | ε | seeds | body-walls | built, main | built, PR | lost |
   |---|---|---|---|---|---|
   | 1e-9 | 11, 12, 13 | 12,564 | 3498 | 3510 | 0 |
   | 1e-6 | 14 | 1614 | 444 | 444 | 0 |
   | 1.37e-12 | 14 | 924, not all | 221 | 221 | 0 |

   - The 12 gained match my reference to 9e-6 or better. It integrates chords of the shrunk cone less the grown
     bites, on a grid.
   - The other built bodies agree to the grid's error, and the ones that stood out converge as the grid is
     refined. Two (12/570, 13/651) do not: there the bite misses the body, so my reference takes away something
     that is not there.
   - No body built where two bites that were apart had grown into each other.
   - Six bodies still refused `OffsetsCross` where my grid saw little or no overlap. A convex search shows all
     six truly cross, 6e-5 to 3e-4 m deep.
   - 120 wedges of a slim cone, turns 200° to 359°: 89 build, to 1.2e-6 or better of the repo's closed form, and
     31 are refused by other doors. The crossing gate refuses none.
8. **The time: no change that I can measure, on my family and not the author's 400.** 200 bodies at six walls:
   main 37.7 and 41.0 s, PR 38.0 and 39.3 s. The gate alone, 700 pairs: main 16.0 and 22.7 s, PR 18.2 and
   19.5 s. The machine was shared, so differences under about 20% are not settled.
9. **The rows go red: mostly.** I ran 16 unit rows on the walls, copied out of `mod tests` into a plain binary,
   and 28 body rows (`sf2b_r2_probes`, `an_opened_face_is_no_wall`, `a_cone_cavitys_cap_…`).

   | mutant | unit rows red | body rows red |
   |---|---|---|
   | slope ×2 / sign dropped (no `abs`) | 1 / 2 | 0 / 0 |
   | slope read as the speed / at the other end | 2 / 2 | 0 / 0 |
   | bend 0 / quarter for half / doubled | 2 / 1 / **0** | 0 / 0 / 0 |
   | the final width dropped (units) | **0** | **0** |
   | always leaves / never leaves | 2 / 3 | 0 / 3 |
   | the place at the root / at the wrong end | 2 / 6 | 0 / 6 |
   | `on_line` never set | 3 | 3 |
   | the other end need not be clear | **0** | **0** |
   | no halving / halving stops in band | 7 / 1 | 3 / 0 |
   | the ball always misses | 6 | 0 |
   | a half keeps the whole arc's speed | 0 | 2 |

   The order of the two attempts I did not mutate. By inspection it changes only the statistics.
10. **Structure:** see Style.

## Deviations from the PR and its row
- Silent: straight and conic edges change place too, and an unshared corner's touch passes (MINOR 1).
- Silent: the remainder in NOTE 1, with the row closed.
- Reported in the row: neither of the two remedies that it asked for was taken. The one taken is better.

## Rubric
- **Idiom and structure: 3.** The idea is small and right. It lands in a function that was already long, with
  three flags, a tuple closure and a second copy of a formula.
- **Test quality: 4.** The rows state exact cuts and name what reddens them, and they pin the unsafe direction.
  The units are not pinned.
- **Doc and comment honesty: 3.** The proof is honest and right. Two sentences of one doc contradict each other.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The ones that matter most are marked **\***.

1. **\*** Q1, sure. `sure_height` (`crates/topo/src/shell.rs`) and `run_along`
   (`crates/geom-brep/src/curve_pair/beside.rs`) are one formula, `(C′·d − ½·A·h)·h`, the same bound with `C′`
   read at the corner or at the middle. `beside.rs` even names its question `BesideRead::Leaves`. I would look
   for more in `face_boundary.rs`, `face_reading.rs` and `curve_pair/walk.rs`, which read `accel_hi_over` too.
2. **\*** Q7, sure. `Stand` is a side and three states written as three flags. `on_line` and `clear` are never
   both true. A conic's crest that reads Zero is given `on_line: false`, against the field's name. An enum of
   {off the line, corner on it, not placed} beside `up` says it, and `corner` becomes one match.
3. **\*** Q2 and Q8, sure. The doc of `moved_walls_cross` is now 84 lines and about 1000 words, over a function
   of some 25 lines. Most of it is about `MovedWall::cut`, which points back to it. The corner paragraphs belong
   there. This is the header that grew by one reasonable section for each PR.
4. Q8, sure. `cut_counting` holds four local closures, two edge kinds, the refinement and the sort. The arc arm
   would stand alone. It runs twice, and `sure_height` and the balls are the same in both runs.
5. Q7, likely. `PieceWay` with `read_in_turn` puts one yes-or-no through an enum, an iterator chain, an
   `Infallible` and an `Ended`, and then reads only whether it was Positive. The question `WallPieceClear` exists
   for that shape alone, and its audit row says that it has no margin.
6. Q7, unsure. The gate cuts an arc by a line in its plane. `geom_brep::curve_face` reads where a span meets a
   plane, and the other wall's plane cuts this one in `L`. I did not work out whether its answers would serve
   here. If they would, the refinement would go.
7. Q5, sure. In `docs/predicate-dimension-audit.md` the new rows are named `ShellRead::…` beside neighbours named
   `shell_…`. The `shell_moved_wall_side` row still tells the old story, without the corner's own place.
8. Q3, unsure. `an_arc_that_meets_the_line_again_is_read_there` ends on `!matches!(got, Ok(None))`, which any
   error passes too.

## What I ran, and what I did not
- **Ran:** all of the above, in a crate of its own (`probes-12187/`), on a copy of the head with a probe module
  and switchable mutants (`RV_MUT`). Main's side ran the same probes on 56f1beb5163.
- **Not run:** topo's own test build, `verbs_shell`, the rest of `sweep`, the 400 bodies, `Interval`, the draft
  door that shares `walls_cross`, and any body that shows MINOR 1.
- **A deviation of mine:** one 1.4 s `cargo build` went without the build slot, by mistake.
- **Early pairs that I leave out:** my first fuzzer runs showed "misses" that came from my own fixture (one
  corner read on two sides, one vertex number used twice). They are fixed in the runs counted here.
- **Isolation:** I saw the name of an `analysis/…` branch in `git worktree list`, and opened nothing of it.
- **Branch:** `shell.rs` on it carries the probes and mutants, and is not for merging.
- **Time:** 14:03 to 15:40 UTC, 2026-12-29.
- **Tokens**, my own transcript up to just before this report, each message id once: input 184, output 80,031,
  cache write 287,946, cache read 22,198,729.
