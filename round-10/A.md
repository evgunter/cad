Designer A, corner fork, round 10 (brief aa8e5f746c)

Nothing new run this round. Below is reasoning on the lane's 09:15Z message and B's round-9 report, checked against both. Your reading of the message matches it.

## 1. What moved me
- **My round-9 rule was too broad (sure).** I said a window's end should be the held line's stored value. Measurement 3a shows that is sound only where the window is a hull of the face widened for rounding. Where `window_of` widens on purpose (a whole turn, where a parallel falls to the floor), snapping drops part of the face and reads crossing bodies as embedded. I withdraw the rule for windows.
- **My symmetry hope is refuted (sure).** The notched donut's v window (−1.5707963267948966, 1.5707963267948972) has no held end, so no correction to its ends makes it halve onto 0. Any fix there is the walk's cut.
- **D's two refusals settle what D does (likely).** Both are a cut at a held line's stored value meeting round 5's corner enclosure 3 to 4 ulps away, on the same line. The vertex-on-face corner reads 3.7850937623830787 against the line's 3.785093762383077. That is two readings of one place, the family this whole fork has been about. D is not wrong to cut there; the corner is read wider than the line it lies on.
- **B's round 9 is answered both ways.**
  - B's seam exception (one sheet's hull across the turn) is borne out in part: 3b embeds more than 3a.
  - B's landing (the correction plus the two slacks) is falsified as a landing, by the same counterexamples as mine. Neither of us has a measured state that refuses nothing main builds.

## 2. The whole-turn seam
- **It is the window's question, not the corner's (likely).**
  - The corner's reading (round 5's joint enclosure, and B's hull across the turn at a seam) is not what fails here.
  - What fails is a window whose two ends are floats: the walk's own ends, widened by the row allowance (the seam window's 3.0105e-15), that are no reading of the seam.
  - A whole-turn window has no ends in the face's sense. Its ends are the chart's identification.
- **Proposed form (likely sound, unmeasured).**
  - A window that is a whole turn wide starts at the seam's stored value `s` and ends at `s` turned one turn. It is held as a count plus a stored value (round 2's turn form), not as a widened float.
  - A corner at the window's end is read on the copy its count names, compared three ways across counts.
  - **Why this avoids 3a's failure:** 3a snapped two ends to two held values and shrank a turn to (2π, 5π/2). This keeps the width exactly one turn by construction, so no part of the face is dropped. Where the face has no seam on that axis, any start is sound, so keep the walk's start.
  - **The pole-cornered guard:** its point at (6.66e-16, −2.22e-16) lands past 0. On a window that is a circle, that point lies on the previous copy and reads as inside. The test's sampled `f64` point is otherwise the test's own problem, not the reading's (unsure).
- **This unit's question, or separate?** It was filed as a separate P2 row in round 5. **It is now this unit's (sure):** every residue in the slack-plus-guard state sits at a whole-turn seam (the rod, the cone top, the collar, the nodes, the pole window), so the unit cannot meet PR 8299 without it.

## 3. What should the unit land now
- **Nothing yet (sure that no measured state qualifies).** Every variant refuses natural geometry at the default ε.
  - **Slack plus guard is the least bad state.** Against main it refuses:
    - the rod ∪ mirrored at every ε: natural;
    - the cone top, 20 legs at default: natural;
    - the wedge–collar at `Interval`: natural body, a less usual scalar;
    - `a_nodes_corners_hold` at `f64`: natural;
    - the pole-cornered window guard: a test artefact, likely.
  - **Round 5 alone, B, and D** each refuse at least one natural body at the default ε.
- **Recommendation: keep the unit open, and take two changes into it.**
  1. **The corner on a held line.** Along the held axis, a corner on a held line reads the line's stored value; the joint enclosure stays for the moving axis. This applies to the corner, not to the window, so 3a's unsoundness does not arise.
  2. **The whole-turn window** in the form in §2.
- **Then D on top**, since D's two refusals are the corner disagreement that change 1 removes.
- **Expected end state:** no slack and no width test. The mint stays at P3.
- **If Ev wants a landing before that,** present slack plus guard with the five refusals above, as natural geometry the unit refuses, and the two changes as the rows that remove them. **I would not land it.** The rod ∪ mirrored and the cone top at default are exactly what PR 8299 excludes.

## 4. The deciding measurements
1. **D plus the corner on a held line,** on 3b plus guard plus slacks. Run the cone wedge −4.72 moved and the vertex-on-face mirrored at 1e-12, then the eight bodies at four ε.
   - Settles whether D's refusals are the corner's.
   - Then drop the two slacks and rerun the notched and seam bodies at 1e-12 and 2e-13.
2. **The turn-exact window,** on the five slow-set residues (rod ∪ mirrored, cone top, wedge–collar, nodes corners, pole window), plus shard 4's soundness guards (the ball, the lune, the base through the cut cone).
   - Settles §2, and soundness first.
3. **The pending bisection.** The cone top and wedge–collar also failed on `069093baf`, before round 5. If they fail on main plus the bullet alone, with no window change, the bullet itself refuses natural geometry at the default ε. Then neither change above is the answer, and that is a question for Ev about the bullet. That result would change my §3.
