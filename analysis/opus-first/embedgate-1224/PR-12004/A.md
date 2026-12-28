**Verdict: APPROVE-WITH-FIXES.** I found no body that runs through itself and passes. The fixes are one duplicated reading and several statements that are not true.

**How I ran it.** I grafted parallelepipeds onto a drum (rod), or into a drum-shaped cavity of a brick (bore), as `record_ties` does. "Passes" means: the records confirm, the ties read, no sides finding, and the question answers `Embedded`. That skips the census's discovery sweep, so it is weaker than a finish. `finish` itself was only reached on two all-cavity variants; both refuse (last NOTE).

## Findings

**MINOR 1. What sits at a cylinder bound is already read elsewhere, and the new reading is weaker** (`census/ties.rs:619`, `:622`, `:667`). Sure; the effect was run, the duplication is by inspection.
- `cells_in` answers `BoundAt::Unsaid`, "the reading does not say". But `census::cut_on_boundary` (`census.rs:14268`) says it on curved faces: a vertex, or the rim edge crossed. `confirm_line_in_curved_face` can use it on these same runs.
- With `Unsaid`, any recorded meeting of the edge at the bound names it. The doc says the meeting is "with an edge of the rim"; nothing checks that.
- Demonstrated: an edge crossing the top rim, with a second part's edge touching it at the crossing, and only that meeting recorded. The slit is read as ending at that meeting, with no unread tie. The body is refused later, as "a face a vertex tie punctures where the puncture does not read". By the code, a plane would say `EdgeFaceAcrossRim`.
- It refuses, so this is not a MAJOR. Using `cut_on_boundary` would appear to remove `Unsaid` and `at_a_vertex` too.

**MINOR 2. A row's comment is false, and its assertion is looser for it** (`record_ties.rs:4565`, `:4596`). Sure, run at the three ε.
- It says "Across the rim the finish still refuses, by the sides…, which are undecided". The same body (up 0.8, no block) has no sides finding and is embedded at 1e-9, 1e-6 and 1e-12.
- `across_the_rim` therefore admits an undecided side that no longer occurs, and would hide its return.

**MINOR 3. "ε/2 off the wall, either way, is read" holds for the question, not always for the gate** (PR body; `a_slit_leaning_off_its_ruling_is_read_within_eps_alone`, `record_ties.rs:4663`). Sure, run at the three ε.
- With the far end inside the wall and ε/2 out or in, `self_ties` returns `BoundaryCrossesItselfUndecided`, so the gate refuses before the question. The row drops both `got.sides` and the confirm's count.
- With the edge crossing the rim, the ε/2 cases do pass. So do both ends at ε/2.
- Say in the row and the body what is proved, or assert the sides.

**MINOR 4. Text the PR made untrue.** Sure, by inspection.
- `clearance.rs`, the "A use each way" comment in `boundary_of` (about 8314–8329), still says the chart readers serve cells "which no fixture's slit face has in reach". Its new last sentence describes exactly such a face.
- "Planar face" still describes slits in `ties.rs:109` (`self_ties`), `ties.rs:903` (`planar`), `rest_facts.rs:380` and `:640`, and the `slits` field of `PointTies` (about `clearance.rs:7331`). The PR swept `UnreadTie` and the README but not these.

**MINOR 5. A good body is refused at half a turn on a seamed wall.** Sure that it happens; cause unknown.
- On `seamed_drum`, an edge on the ruling opposite the seam that crosses a rim is refused `Uncertified { arm: Departure }`. That held at radius 0.3, 1 and 2, turned or not, and within 1e-12 of π.
- It passes 1e-6 away, on the seamless drum, and when the slit ends inside the wall or on the rim.
- Not a regression, since every such edge refused before. It belongs in the tracker's list of what does not read.

**NOTE 6. What really bounds the ruling's width is not named** (`clearance.rs`, `slit_on_a_cylinder`; `ties.rs:678`). Sure, run.
- "Rulings are the only lines on it" is true exactly, not in band. The three-point check alone admits a lean round the axis of order √(Rε), about 1e-4 at R = 1 and ε = 1e-9.
- What stops it is the confirm's `EdgeFacePose::AxisParallel` with the sides at the ends. In my poses 0.1ε round passed; 0.5ε and more was refused.
- The doc credits `line_on_quadric_carrier` alone. If that rung were loosened, the wide case would open unnoticed.
- The rows' bodies only lean radially. The lean round is held by the unit row alone.

**NOTE 7.** Two cavities of one solid touching along the ruling, or a rod's cavity against its wall, refuse `FaceThroughEdgeWedge`, though the surfaces do not cross. This comes from the census's existing sides reading; by the code, planes read the same. Likely not this PR's.

## The claims

1. **Ruling: holds.** I read `present_two_sides`, `vacuous`, `line_of_use`, `sector_on_its_side` and `visits_of`. Each cut runs to the line's far bound, so the two parts overlap and cover the cell. I found no reader that certifies from a wide value. Asked directly at leans up to about 1e-4, the question said `Crosses` whenever a block went through the wall beside the slit, and `Embedded` only where penetration was under 1ε.
2. **Slip: holds.** The signed residual along a line is a convex quadratic. So nothing stands farther out than the ends. With all three points within ε, the least value is −1.25ε, so "half an ε" is safe but not tight. Beside the partner's own ε this is the shared rim's concession, not a new one. Radius 0.05 behaved as 1 did.
3. **Ends:** see MINOR 1. Ends on either rim, across either, across both, at the rim's own vertex and 1e-7 from it were tried. None certified wrongly. An edge that leaves the face and returns gives two runs, so `EdgeFace` (inspection).
4. **Sides:** 296 random cases over radius, seam, pose and rod or bore, many with legs within a few ε of tangent or cutting a chord. None of the 172 crossing ones passed. Nine of those were refused by the question as crossing, most of the rest by the sides.
5. **Records,** on the rod, five end layouts:
   - Leaving out either end refuses by name.
   - Naming the cap in place of the wall, or as well, refuses.
   - A wrong end record refuses.
   - An edge 3ε or more off the wall refuses.
   - **With only the edge–face record missing, the tie reading says nothing**, as before the PR. I did not get the question's answer on that body: one run had none after 9 minutes.
6. **Crossing bodies:** 64 placements of a block at each of the three ε: 1e-2 and 1e-5 beside the slit, across it, at either end, 1e-3 and 1e-6 past the end; rod and bore, turned or not. All were `Crosses`, by the question itself. A cavity 1e-2 behind the slit passes.
7. **Planes:** `one_overlap` maps case for case to the old code (inspection). The plane slit rows I ran are green.
8. **Breaks:** all eight were run at the default ε. The five bold ones go red as the table says. "Every bound taken for a vertex" and "its ruling from one end alone" each redden exactly the one row named, among the 21 rows I ran.

## Ratings

- **Idiom and structure: 3/5.** Reusing `visits_of` with no change to `injective` is good; `BoundAt::Unsaid` rebuilds a reading that exists.
- **Test quality: 4/5.** Each break has a row that catches it. But the rod rows all sit at azimuth 0.7, unturned, with no bore, and two are looser than they say.
- **Honesty of docs and comments: 3/5.** The body is unusually open about what does not read; MINOR 2, 3 and 4 are plain untruths.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8.

- **Q1, matters most:** MINOR 1. `cells_in` also repeats the carrier check and runs of `sweep_edge_in_curved_face` (`census.rs:5229`). Likely one of a class: `ties.rs` re-deriving what `census.rs` reads. Sure.
- **Q4, matters most:** MINOR 4. The sweep followed the renamed function, not the word "planar". Sure.
- **Q2:** The "A use each way" comment is far longer than the four fields it explains, and now argues against itself. Sure.
- **Q3:** `a_slits_end_at_the_rim_and_recorded_on_the_wall_alone_is_not_embedded` asserts only "not embedded" and discards the confirm's count, so it cannot show which part refused. Likely.
- **Q7:** `slit_on_a_cylinder` returns a tuple that its caller splits again into `Use`'s two fields; building the `Use` there would read more simply. Unsure.

## Not checked

- Union-built bodies and all of `sweep`, including the three freed rows.
- The PR's own rows at 1e-6 and 1e-12, and the suites.
- The gate's listed reds against the merge base; I met none of them.
- A notched wall, or a wall split into several faces.
- The missing edge–face record at a real finish.
- `clippy`, rustdoc and `run-gates.sh`. `work.py lint` is clean.

