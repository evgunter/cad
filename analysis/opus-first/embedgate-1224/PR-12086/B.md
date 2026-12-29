# Review report, PR 12086

**Verdict: APPROVE-WITH-FIXES.** The fixes are to docs only. I found no cell certified wrongly and no valid body lost. Head `655a24d7dbc`, whole diff.

**How it was run.** One patched build of the head, with each mutant switched by an environment variable, and my own oracles in `r12086-probe.rs`. "Main-like" below is the head with four parts put back as they were: the slack, no corner clip, own-lift readings, and no pole run-on in `on_edges`. It is not a merge-base build. On seven of the eight slow rows I ran, it gives the body's stated main receipts. The eighth, the coaxial seam, gives 2,464 where the body's older main gives 2,476.

## Findings

**MINOR 1. A second copy of the concessions list still grants what this PR removed.** `crates/topo/src/clearance.rs:123-124`. Sure, by inspection.
- It says a presentation drops face points "each within a few ulps, in the chart, of a line the boundary is placed on", and cites `injective`'s list.
- The PR took that item out of the list it cites (`injective.rs:109`) and out of `geom-core/README.md`, but not out of here.
- The text reasons about the direction of the verdict's looseness, so it matters.

**MINOR 2. The pole rule concedes up to ε, and its stated reason does not cover that.** `injective.rs:11090-11094`, and the body's table ("nothing"). Sure, demonstrated.
- The doc says the chart "has no place past a pole", so the edge covers its line to the window's end. That answers for places past the pole, and not for those between the image's end and the pole.
- On the octant row's face, a meridian ending 0.1, 0.5 or 0.9 ε short of the pole now reads `on_edges = true`. At 1.1 ε the face is refused. Main-like says `false` at all three, so this reading is new for the zero side.
- I think it is sound. The strip lies within ε of the vertex named by key, as `ends_on_collapse` argues at `:11115`. But it is a concession at the band, and the text should say so.
- For an apex the sentence contradicts `joint.rs:217`: "a cone's runs on past the apex, onto the other nappe". The proof there is `Behind::end_of_face`, and not the chart's end.

**MINOR 3. The module docs' cover item leaves out two rules.** `injective.rs:141-150`. Sure, by inspection.
- It says an edge reaches "its own joint's far bound". The box is now the hull of *every* edge's reading of that vertex (`readings_at`, `:10671`).
- It does not say that two copies join by a vertex's key across the turns' rounding (`Copied::joins`).
- `Along::on_edges` (`:6627`) still says "with no run-on past a vertex". The run-on to a collapsed side is now read there.

**NOTE 4. Two of `bounds_at`'s guards were never decisive in my runs, though its doc gives them as the soundness argument.** `injective.rs:13041`. Likely, demonstrated on my polygons only.
- *Convexity*: dropping it lost no face point. It only refused 876 more of 600,000 cells, because `sides_are_the_faces` asks `convex` of the same clips again.
- *The half-edge count*: dropping it left the tally identical over 240,000 cells. `Behind` seems to catch what it catches.
- The count's row (`cover_end_rows.rs:353`) turns red only through added edges that close no loop, so it pins a face no body has.
- Keep both guards, but say which check carries what.

**NOTE 5. "Concedes nothing" is not so for a pose.** `bounds_at`'s doc says both edges begin at one vertex "wherever in its enclosure". `Behind`'s own doc says that a pose's two edges may read it up to 4 ε apart, and that a clip may then drop a strip that high. Likely, by inspection.

## The claims

1. **`covered`: holds.** Checked against exact 2⁻¹¹⁰ fixed-point arithmetic, with ranges shuffled, moved by turns, a float short, or joined by key. About 330,000 answers of "covered" at each of 1e-9 and 1.37e-12, and none had a gap other than a turn's rounding at a shared key. The same oracle catches the slack, nearness and outward mutants.
2. **One joint, once: holds.** In the polygon run, no gap on an `on_edges` side was wider than one joint.
3. **`readings_at`: no hull of another place found.** At a pole, readings at any azimuth may enter the hull, but it is measured in metres. By inspection.
4. **`run_onto_collapse`**: see MINOR 2. The cone, the spline and a twice-reached pole were read and not run.
5. **`bounds_at` with `Behind`: holds.**
   - *The oracle*: random polygons of coordinate lines on cylinders and a torus, with holes, pinched vertices, facing lines closer than ε, enclosures from zero to wider than a joint, and rows stored on other lifts. Cells end on, inside and floats beside the lines, up to two turns on. Each presented or empty cell was checked against several true placements of the lines.
   - *The result*: about 2.4 million cells in each of six runs, two at each ε, and no face point lost past a vertex's joint.
   - *Its power*: with `Behind` granted for free, the oracle reports losses.
   - *The three-way split*: the point I expected to slip is a part of the face left of `c` and below `d`. It takes away `c`'s own `Behind`, so `d`'s side gets no run-on and the cell is refused.
6. **What was lost: no verdict.** Eight slow rows at `f64` (the rod and wedge rows also at `Interval`), at 1e-6, 1e-9 and 1.37e-12: every body is embedded, here and main-like. The slow set at 1e-6 is one the body lists as not run.

| Row | Main-like → head, 1e-9 | 1.37e-12 |
|---|---|---|
| bar on the meridian plane | 8,540 → 8,593 | 8,673 → 8,726 |
| coaxial seam | 2,464 → 2,815 | 2,489 → 2,840 |
| notched half donut | 3,553 → 3,576 | 3,578 → 3,601 |
| vertex on the box face | 5,204 → 5,213 | 5,309 → 5,318 |
| cut rod | 4,025 → 4,057 | the same |
| wedge beside the seam | 2,920 → 2,960 | the same |
| wedge at other scales | 3,517 → 3,571 | the same |

   - The notched rod also holds, and its receipts match the body's.
   - I also walked about 3,900 random faces, cutting cells much as the engine does, at each of two ε. About ten at each ε stayed unread here and not main-like. The six I looked at are all torus faces whose vertex boxes my generator made wider than a joint in metres, so they are not valid bodies.
7. **Numbers: confirmed.**
   - With the slack back, the crossing is certified at 0 to 8 ulps and split at 9, at azimuths 1 and 6.2.
   - By arithmetic the radii are about 2,250 km, 360 km and 490 m.
   - All eleven mutants are red at all three ε, and the unmutated rows pass. A twelfth of mine, no pole run-on in `on_edges` alone, is red too.
8. **Tracker**: `work.py lint` passes. The closed row, the new P2 row, the changed row and the two README lines agree with the code. The docs are not complete: MINORs 1 and 3.

## Ratings

- **Idiom and structure: 4.** Joins by name replace a width, and `Copied` and `Turned` keep the two readings apart. `Cover` now carries two parallel arrays of options.
- **Test quality: 4.** Every mutant is caught at every ε. The count's row uses a face that does not close.
- **Honesty of docs and comments: 3.** The body is candid about what was not run. Three code texts and one table cell say other than the code does.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **Q1/Q4 (matters most).** The concessions are listed in full in `injective.rs`, again in `clearance.rs`, and in part in `geom-core/README.md`. This PR updated two of the three. The class is a hand-kept restatement of that list, so look for others. Sure.
- **Q2.** `bounds_at` has more doc than code, and the argument is told again in `present_chart`'s bullets, at the loop, and in the module docs. Finding 4 is what that hides. Likely.
- **Q5.** `covered`'s doc does not say that a key join concedes the turns' rounding. Likely.
- **Q7.** `starts` and `ends` in `covered` are one rule written twice, mirrored, as is `joint_reaches`' match. `run_end` (`:11060`) fetches the same edge twice (`:11081`). Unsure that either is worth changing.
- **Q7.** `from_a_corner` builds a `Clip` that may be thrown away, and carries its vertex beside it. A named struct would read better. Unsure.
- **Q3.** Nothing beyond finding 4.

## Not checked

- A build of the merge base itself.
- The slow `Interval` rows of the reflex-corner module, the off-grid coaxial row, and the other slow modules.
- Lofts, including the P2 row's list of bodies, which I took from the file.
- Random spheres, cones, splines and poses.
- A whole pair certified across a random crossing. My polygon oracle reads presentations, and not pair verdicts.
- On the torus, my allowance along `u` was up to 10 ε in metres, so the polygon check is weaker there than on cylinders.
- The body's fast-suite, clippy and CI claims.

