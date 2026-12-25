# Re-read of the fix pass, by B

**Head reviewed:** e6fabef20fdc93c3c565ab8fa63430bcd15f20dc. **Probes:** `review/10782-X-delta` (af52fca4b), the `r1d_` rows in `crates/editor-core/tests/review_10782_x.rs`. Nothing pushed to the PR's branch, nothing posted on the PR.

## Verdict: APPROVE-WITH-FIXES

My MAJOR is resolved. One fix went too far: the correction deleted from `eval/wire/pose.rs` was not dead (finding 1). The other findings are words.

## Findings

**1. MINOR, a regression made by this pass. A flag read off an edge no longer holds its face's plane.** DEMONSTRATED, sure.
- `flag_off_an_edge` (`crates/editor-core/src/eval/wire/pose.rs:908`) stands the flag on `line.origin`. The deleted lines first moved that point onto the face's own plane. An edge may stand off its face's plane by up to the tolerance, and a glued face is where that happens.
- **Case:** two blocks side by side, tops at 1 and 1 + 0.9 ε, joined by a union into one top face. The flag of that face and the far edge stands 0.9 ε off the face's plane. `PoseDef::Plane` of the same face stands on it.
- **What it costs:** give the lid the same step, with both seating edges off by 0.9 ε outward. The flag mate then seats the two faces' planes 1.8 ε apart, where a plane mate of the same faces seats them at 0. The at-rest check on the flag's assembly answers "whether they lie on one plane is within the tolerance band, so where their boundaries meet cannot be read". On the plane mate's it reads two faces lying against each other.
- It also contradicts `PoseDef::Flag`'s doc ("the face's plane") and `[variables.poses]`. The old head could not do this, by inspection: it projected onto the face's plane.
- No row in the PR covers it. My `r1d_a_flag_off_an_edge_beside_its_faces_plane` prints the offsets and does not assert, so it needs an assertion if you adopt it.

**2. MINOR. One recourse names something the user may not have (your claim e).** DEMONSTRATED, sure. A flag of a round cap and its rim ends "Recourse: read a straight edge of the face" (`crates/editor-core/src/pose.rs:1597`). A disc has no straight edge. The two neighbouring recourses offer the cut, and this one should too.

**3. MINOR. One copy of the "rests" sentence is left.** BY-INSPECTION, sure. The module header of `crates/editor-core/src/mate.rs:10` still says "`Flag`–`Flag` rests two faces with an edge of each on one line". The user-facing copies are all fixed.

**4. NOTE. Two mistakes that still get only the general overconstraint words.** DEMONSTRATED, sure. Beside a flag mate, `Coord.spin()` alone, and `Coord.slide()` with `Coord.slide("x")`, answer "each of constraints 1, 2 (or 1, 3) fixes an equation…, delete one". Nothing in it is wrong or impossible to write.

**5. NOTE. DESIGN `[placement.values]` does not say what a flag's slide runs along.** BY-INSPECTION, sure. The new first sentence is right, and the PR body names the change. But its list of what a slide runs along is all about the chart, which a flag does not have. `ASSEMBLY.md` and the spec do say it. Whether the re-wording needs Ev is yours to decide; I agree with the body that it changes no decision.

**6. NOTE. The PR body lags the head.** BY-INSPECTION, sure. It gives its test runs at 9616f363209 and says the `distance_from` conflict awaits the next merge. That merge is e6fabef20fd, and the body states no run for it.

## What the author was asked

1. **Done and right.** The flip inside and outside a cut now slide alike, and both refuse a sensed read of the plane. The fence flip is still admitted.
2. **and 3. Done**, except finding 3. The guide, stub and `ASSEMBLY.md` agree with what I measured before.
4. **Done**, except finding 2. `NoCarriedAxis` fires for `slide("x")`, for `slide("x")` with `slide("y")`, and for `slide("x")` with a spin, and names `Coord.slide()`. The edge, vertex and read-slide recourses are right.
5. **A row now addresses each of the seven**, by reading. I did not replant the faults.
6. **Done.** The tangent row moves the target, and the box moves the target and the value.
7. **Done.** See finding 5.
8. **Holds.** Tangents match differences with the line exactly on an axis, in both dual lanes.
9. **The slide's half is right. The `pose.rs` half is finding 1.**
10. **Done.** The settle, the read-back and the gesture's seat all go through `FlagSlide`.
11. **Done.** My width probe for the pivot, spin ±0.1:

| Axis | Before | Now | Axis mate |
|---|---|---|---|
| x | 0.90 | 0.174 | 0.174 |
| z | 1.33 | 0.360 | 0.360 |

12. **Done.** The split reads well: one resolver and two readers, with no wildcard kind.

**The merge resolution** in `distance_from` is right: the flag arm answers through its line, in main's new `Reached`. The branch merges cleanly with main as last fetched.

## The claims

- **a. Held.** 32 random gestures match the old formula to 1e-9, half with the target on the space's axes and half turned, with either side flipped at random, edges and cuts mixed. I did not run an instance's copy.
- **b. Held.** In both senses, with the target on the axes and turned, the box lane at a point contains the `f64` placement, which still uses the measured path. The widest such enclosure is 2.9e-14. Tangents by the spin match differences for this mate, and by the target's turn in my earlier pivot probe. Boxes contain their sampled members.
- **c. Held.** For an oblique line: values match the reference, tangents match in both dual lanes, and boxes contain their sampled members. The boxes are no wider than before: 9.76e-4 against 1.13e-3 for a target turning ±1e-4.
- **d. Held where run.** 24 random nests, up to a cut of a cut, with flips, slides and plane roles, each carried by a copy. The slide runs along the line that the nest has with its counted flips taken out; in 12 of them those flips reversed the line. A part inside a part, through real instances, was not run.
- **e. Fell once** (finding 2).

**`BothSides`:** I could not reach it. I looked for a flat face on both sides of an edge in every single-body node of every corpus document, and in two bodies revolved a full turn, and found none. I did not try an imported STEP body. A refusal with no row is acceptable here, and the body says so.

## Style

Questions exercised: Q1, Q2, Q3, Q4.

- **Q4** (sure): finding 1 is this question. The deleted line's comment, "The line as it lies in the face's own plane", was the only record of why it was there.
- **Q3** (sure): no row reads a flag off a face whose edge is off its plane, so the deletion could not turn anything red.
- **Q2** (unsure): in `FlagSlide::settle` the axis case carries a long comment and a second way to compute the same point. It has a row that holds it, so I would leave it.

## Ratings

- **Idiom and structure: 4.** The three flag paths are one, and the reader is split properly.
- **Test quality: 4.** Moves, roles, real boxes and a turning target are now held. The glued face is not.
- **Honesty of docs and comments: 4.** The user docs say plainly that an unflipped flag stands the block inside the plate. One stale header remains.

## What I ran

- The PR's flag and pivot rows, the pair table, and my probes from both rounds, at ε 1e-9, 1e-6 and 1.37e-12: all pass. The off-plane row only prints.
- The whole Python suite at this head: 1,162 run, 2 skipped as slow.
- About 20 Python calls for the refusals and the glued seats.
- Timings under CI's compile settings, for the gesture row and five of the new ones: the slowest, the gesture row, is 0.203 s at best of five, under the bar.

## Not checked

- Hosted CI: still a draft, with its jobs skipped at this head.
- The full editor-core fast and slow sets, the viewer, clippy, the wasm build, and demos.
- The parts of the merges of main outside the flag and pivot code.
- 