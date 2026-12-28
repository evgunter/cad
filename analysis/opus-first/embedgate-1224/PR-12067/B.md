
**Verdict: APPROVE-WITH-FIXES.** I found no crossing that passes. The tie reaches much less than its documents say: every body I got to build is a circle's edge ending a touch line on a **planar** face. A leaned rod and every cylindrical face still refuse, and neither the PR body, the README nor the tracker row says so.

Unless marked, runs are on the frozen head at ε = 1e-9. I used bodies made through the operations, and joined shells asked through `topo::test_support::asked_on_records`.

## Findings

**MAJOR 1. A touch on a cylinder's face made no usable tie in any body tried, and the documents say it does.** Sure; demonstrated.
- Places: `crates/topo/README.md:803`, tracker row `:15`, `crates/topo/src/link.rs:3624`, `census/point.rs:493`.
- *Circle square to the cylinder's axis.* The rim is tied, but the touch line's end then needs `cut_whole_at`, which takes only a stored plane.
  - Through the unions, two parallel rods of unequal length joined by a block refuse (`BoundaryCrossesItselfUndecided`, `Curved(Unreadable)`), for radii 0.5/0.5 and 1/0.5. So does a short rod in a longer bore, at radius 0.5, 0.9 and 0.999 of 1.
  - Controls at full length build for the equal rods and for bore radii 0.5 and 0.9.
- *Oblique circle.* The confirm reads `Pose::Isolated` as `Apart`, so the record is stale and no tie is made, even for a disc that never goes through the wall.
- The row's "What still refuses" lists an oblique circle only where the cylinder is the edge's *own* face. The link README does not mention a cylindrical face.

**MAJOR 2. A rod leaned on a plate, touching at one point, refuses.** Sure; demonstrated.
- This is the plainest case of the clause at `README.md:803`. The tie is made and the sides raise nothing. The question then refuses the plate's side against the rod's own wall (`Uncertified`, `Departure`).
- Joined shells refuse at leans of 0.001 to 1.4 rad. Bridged through the unions, leans of 0.05, 0.3 and 0.8 refuse at 1e-9, and also at 1e-12.
- At 1e-6 the one lean asked runs out its pair budget after 160 s.
- A cuttable circle edge always has a cylinder on one side, so this probably covers every isolated touch (likely; by inspection).
- Neither major is a regression: the merge base makes no tie of these records (by reading).
- **Fix for both:** state the real reach in the README clause, the PR body and the tracker row, and file the two gaps.

**MINOR 3. `an_arc_through_the_wall_further_round_is_no_tie` cannot fail for its stated reason** (`edge_touch_rows.rs:338`). Sure; demonstrated on an equivalent body.
- The same disc, small enough never to reach the wall again, also makes no tie, because every oblique circle on a cylinder is refused first.
- So the PR body's "an arc that goes through it further round must refuse" is untested as a property of the arm. On a plane a tangent circle cannot come back through.

**MINOR 4. The turned and mirrored sweep rows do not move a tie** (`a_rim_touches_a_face.rs:106`, `:113`). Sure; demonstrated.
- `hung` places the *parts*, before any touch exists. The doc says the mirrored row checks that "the side each touch keeps is its mate's". With the reflection of the sides dropped, or the point left unmoved, all five rows of that file stay green.
- Only the topo row `a_touch_moves_with_its_body` catches these. No row moves the finished body and asks the gate, as `a_touch_line_ties_two_faces.rs` does.

**MINOR 5. The missing-record row asserts only `is_err()`** (`a_rim_touches_a_face.rs:139-146`). Sure; by inspection. Any refusal satisfies it, including one from an unrelated gate. Its touch-line sibling names the findings.

**NOTE 6. The arm refuses valid rods that end near the plate's rim.** Sure; demonstrated. A rod of radius 0.5 whose end is 1e-6 from the rim refuses `EdgeFaceFlat` through the unions; one at 1e-3 builds. As joined shells, 1e-4 refuses at 1e-9 and 1e-6, and passes at 1e-12. With the arm not cut at the rim, 1e-4 passes at 1e-9. This is safe, but should be listed.

**NOTE 7. "One distance within ε" is not what the code does.** Likely; by inspection. `one_epsilon` is asked of cut corners and of a rim's cylinder only. A whole corner, or a rim run on through the point (this PR's case), holds place and depth within ε *each* (`injective.rs:26908`). The base already tracks this as P1 (`a-whole-corner-and-a-run-on-rim-hold-place-and-depth-within-epsilon-each`). The PR widens who reaches it.

**NOTE 8. The surviving mutant's check is redundant.** Sure; demonstrated. Dropping either the check at `link.rs:6246` or the later one alone leaves the topo rows green, and dropping both is caught. A second guard, `_ if link.seamed()` at `link.rs:5915`, also survives the topo rows and the seven sweep rows I ran. It only turns a `Crossing` into an `Unread`.

## The claims

1. **Side: holds.** I found no wrong sign accepted. A fact is only one condition: the piece's own bend and depth must also certify. With one side turned, every hung rod asked refuses.
2. **Arm: holds.** The proof reads past it. Plate holes 0.1, 0.01 and 1e-3 below the touch build. An arc ending 0.01 rad from it passes; one at 1e-4 rad refuses, being in band.
3. **How the fact is read: holds, by inspection.** Edge, end and face must all match.
4. **Distances: see NOTE 7.** Rod 0.6 ε in with its end 0.6 ε further refuses; so does 0.6 + 0.3. An edge off its own faces was not planted.
5. **Ray behind the line: no verdict found resting on it.** `clear_of` refuses any sheet or horn along it.
6. **Which points become ties: holds.** Taking the point without `Read::Met` is caught.
7. **Moving and mirroring: holds in topo's row**; see MINOR 4.
8. **Changed expectation: right.** The short record set leaves the line's lower end unnamed. The row keeps its purpose, and the refusal has its own row.
9. **Bodies: holds.** Hung rods of radius 0.05, 0.5 and 1.5, turned or not, match my closed-form volume to 1e-14. Two rods, and a rod touching both walls of a slot, build. Pushed in by 2 ε, 5 ε and 100 ε, all refuse through the unions. As joined shells, 0.95 ε passes and 1.05 ε to 1000 ε refuse, at all three ε.
10. **Rows and mutants.**
    - The 39 topo rows in the two touch modules, and 34 sweep rows (this unit's, `face_face_touch`, the touch line's), are green at all three ε.
    - Of my 14 mutants, 11 are caught: 9 by topo's rows, and 2 (no puncture; facts not brought) only by sweep's. The other three are in NOTE 8.
    - "Two sides exchanged" was not run. Against one face both sides are normally the same, so I expect it to be equivalent.
11. **Time: not slower from this tie.** Instrumented, the row reads no edge touch at 1e-9 (125 s, pass). At 1e-6 none had been read after 16 minutes, when I stopped it.

## Ratings

- **Idiom and structure: 4.** One reader for the point (`edge_touch`), and `bends`/`clears` reused rather than copied.
- **Test quality: 3.** The link rows are strong. MINORs 3 to 5 are rows that do not test what they say, and no topo row asks the question with this tie.
- **Honesty of docs and comments: 3.** Careful on what is conceded, but the headline clause and "What it doesn't reach" miss both majors.

## Style

- **Matters most (Q5), sure:** `README.md:803` promises a general tie, and the code delivers the end of a touch line on a plane. The PR title and the tracker's new title repeat it.
- **Q3, sure:** MINORs 3 and 4 are one class: a row whose "Red where…" sentence was not tried. The other "Red where" lines deserve the same check.
- **Q1, likely:** a meeting or a resting vertex on an edge tied end to end refuses by name (`census/ties.rs:408`). A touch has no such check. I expect a safe but unnamed refusal, and found no valid body that reaches it.
- **Q4, sure:** the `Named`, `cuts` and `Cut` docs in `clearance.rs` still say "meeting" where a touch is now read too.
- **Q7, unsure:** `TiePoint::key` puts meetings on even slots and touches on odd, by a comment. A third kind would have to re-split them by hand.

Exercised: Q1, Q3, Q4, Q5, Q6, Q7.

## Not checked

- Two touch lines ending at one point, and a line ending where another edge passes.
- A touch at a closed circle's join, and an edge with its direction reversed.
- The rest of topo's and sweep's sets, clippy and the doc gates.
- The merge base was read, not built.
- `forced` facts of tier 3 are absent from the joined-shell runs; I relied on bodies through the operations for the majors.

Tracked files are restored and `target` is deleted. The scratch files, including the mutants as `scratch-mutants.diff`, are in `(scratch)`.
