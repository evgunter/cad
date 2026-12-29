
**Verdict: APPROVE-WITH-FIXES.** I found no false certificate, and the cause and the cure both hold on the real die. The fixes are to one claim that is false on a second path (the strip), docs that no longer match, and two rows.

## How it was tested

- **Piece-level oracle** (`r12119-oracle.rs`): coaxial balls, cylinders, cones and planes sharing an arc.
  - The arc is 11 to 400 ε in radius, and up to 1000 times that in some runs.
  - Each face stands up to 0.95 ε off the arc. Cells lie on it, beside it and off it.
  - About 70% of the pairs have a partner bent to come back, 0.3 to 6 ε at the widest.
  - Poses are on and off the axes, and both orders are asked.
  - I had already seen the PR's rows in the diff when I wrote it, so it is not blind.
- **Main's behaviour** is the same build with the new code switched off, not a separate build of the merge base.
- **Final runs:** about 111,000 pairs, 43,376 near the arc and the rest on the strip, at 1.37e-12, 1e-9 and 1e-6.

| | result |
|---|---|
| Near pairs newly certified | 5,237 |
| Near pairs that lost a certificate | 0 |
| Certified pairs whose faces meet or cross by more than 1.02 ε in the cells | 0 |
| Deepest unread meeting among the newly certified | 0.95 ε (0.99 ε in an earlier run) |
| Deepest unread meeting among those main certifies | 0.99 ε |
| Pairs where the order changed whether it certifies in violation | 0 |

- **On the die** (my own example, not the PR's test):

| radius, ε | new code off | new code on |
|---|---|---|
| 2.2 Kε, 1.37e-12 | Refused | Embedded |
| 2.2 Kε, 1.5e-9 | Refused | Embedded |

  At 3 and 6 Kε every case that ran was embedded. The off runs of those two radii at 1.37e-12 hit my time cap. The new question took 0.3 s of a run of about 220 s at 1.37e-12, and 6.5 s of about 134 s at 1e-9.

## Findings

**MINOR 1. The strip also widens now, in place of its old reading, so "everything main certifies, it still certifies in the same way" is false there.** `injective.rs:11380`, `strip` at `:2818`. Sure; demonstrated.
- `strip` already sets `toward` on both pieces for a curved edge, and one of the two may hold that edge. That piece now meets the new condition in `present_chart` and is widened on the strip's first reading. The PR body says the question is asked by `departure_of` only where the pair would split.
- The body itself says that replacing the reading loses certificates. It does here: 6 strip pairs certify with the new code off and not with it on. One is a cylinder of 126 ε against a cone at 1e-9, with only the cylinder's cell holding the arc.
- In all 6 the pair's own cells, which the walk asks next, still certify, so I found no lost verdict. It is still an undisclosed change of behaviour with no row.
- Either keep the strip's reading as it was, or state it and add a row.

**MINOR 2. Docs left false or incomplete.** Sure; by inspection.
- `:2811-2812`, in `strip`: "a line the cell stops short of clips nothing ([`present_chart`])". It may now be widened to.
- `:12483-12486`, in `beside_line`: `R` is widened "by no more than its width". That reading goes through `present_chart` with the same `toward`.
- `departure`'s docs call themselves "the one place" the readings are listed. They name `parted_at_one_edge` (`:28772`) and not `parted_past_a_width`.

**MINOR 3. The cure does not reach a sphere read in a pose, and nothing says so.** `present_posed` sets `toward: None` (`:12449`), and `stands_past_its_width` reads only the stored chart's lines. A small ball whose shared arc is no parallel or meridian of its own chart should therefore stay unwidened where it is read in a pose. Likely; by inspection. The tracker row is closed without naming this. It owes a sentence or a follow-up row.

**MINOR 4. Two of the brief's mutants survive all five rows**, at 1e-9 and 1.37e-12. Sure; demonstrated.
- *The refusal is taken too*: "Only a certificate is taken" has no row. A split pair would be refused at once instead of being halved.
- *`stands_past_its_width` always true*: this costs time only, as its doc says.
- The others go red: `way_is_clear` always true, `crossed` put among the clips, and only one face presented (either one).

**NOTE 5. "Kept apart from the clips" overstates it.** `:11308-11311`, `:11404`. A crossed side is pushed into `clips` wherever its edge certainly reaches, and every later reading treats it as a clip. The list does two things: it leaves out an edge that reaches only by its joint, and it asks `way_is_clear`. The mutant that drops the list fails the same single row as the `way_is_clear` mutant, so the joint half has no row. Sure.

**NOTE 6. The strip repeats questions word for word.** On a strip both pieces already have `toward` set, so when the strip splits, `parted_past_a_width` asks the same question again. More than half of the new arm's asks in my oracle were such repeats. The die and `topo`'s `clearance::` rows had none. A cost only. Sure.

**NOTE 7. `way_is_clear` guards no soundness**, as its doc says. In 11,388 pairs, switching it off changed no answer. Whether it earns 45 lines is a fair question. Its line test (`:10985`) wants the enclosure strictly inside the way, though its doc says "meets the way", so a line astride the cell's own side passes. Likely; by inspection.

## The claims

1. **Holds.** The widened rectangle contains the cell, and the readings I followed (sides, corners, points, planes, graphs, carriers) sign the whole rectangle. I did not follow pencils, ties, tori or two-spline readings line by line.
2. **Holds for soundness**, since whatever else is taken in must also be signed. "Passes no pole" is right on a sphere and on one nappe of a cone; a torus has no pole.
3. **Holds.** Both orders and unequal cells were in the oracle. With two shared edges, the widened question is asked near both at once and never near one alone. That can only refuse.
4. **Holds here.** With both faces off the arc in opposite ways, nothing past 1.0 ε in all certified, on or off the arc. `one_spread` still concedes a curved graph ε for each face, a gap with its own tracker row; I did not reach it.
5. See note 5.
6. **Holds.** With the edge ending inside the cell's span, and the next edge running on level, dropping away, or rising short of or past the cell, `present_chart` answered `Local`. The zero never runs past the vertex.
8. **The claim is right.** That test's own doc says an edge lying on both its faces is a premise of the question, and it already asserts that some moved bodies read embedded. I did not run it.

## Ratings

- **Idiom and structure: 3.** A small second question that takes only certificates is the right shape, but the switch is the shared `toward` field, which the strip also sets (MINOR 1).
- **Test quality: 4.** The rows have controls and go red for what they say, bar the two mutants in MINOR 4.
- **Honesty of docs and comments: 3.** The body is candid about its limits and the broken bodies, but its "still certifies" claim fails on the strip and three passages are stale.

## Style

Exercised: Q1 to Q8.

- **Matters most (Q4, Q7):** `Piece::toward` now means two things, "read this wall though it is out of reach" and "widen to this edge". Which one applies depends on whether `local` holds the edge. A distinct type or flag would have shown the strip's change. `:2202-2208`. Sure.
- **Q1:** `way_is_clear` and `beyond` (`:10436`) both build a gap box and walk the edges, with the same seam skip, ball test and copies. A third walk of this kind would want one home. Likely.
- **Q2:** `parted_past_a_width` has about 28 lines of doc over 13 of code. "Each face is presented toward it" is not so for a plane: `present_plane` reads `toward` only through `walls`, which already holds the edge. Likely.
- **Q3:** `a_ball_back_across_the_wall_past_the_circle_is_not_told_apart` is green with the whole feature off. It guards against over-certifying only. Sure.
- **Q6:** the comparison left unfinished in the PR body (`every_poked_crowns_crossing_faces_are_never_read_embedded`) is the test closest to the risk here, and nothing schedules it. Likely.

## Not checked

- Spline and torus faces, non-coaxial pairs, two shared edges by test, holes and seams beyond the PR's own row.
- The brief's 2 to 10 ε radii: a radius that small is refused when the fixture is made.
- The `sweep` and `topo` suites, the PR's before-and-after table, and the unpinned test itself.
- Dies with a ball or cylinder moved a few ε: the cases I finished (a ball moved 0.5 ε) ran out of budget alike with the code on and off.

