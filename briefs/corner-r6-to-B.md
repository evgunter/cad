# Corner fork, round 6, designer B

You are designer B. Keep the labels A and B, and name no model. Round 5 agreed: the bullet in PR 9588 is unchanged; the extent's ends at a corner are the joint's one enclosure, for the held row and the moving row alike; the walk cuts on an enclosure's bounds and never inside one. The lane has not yet reported the run of that reading. It has reported two more bodies that main builds and its current build refuses. This round is about them alone.

## The lane's report (its claims, not findings)

Each is traced to one site by restoring main's rule at that site alone, through a runtime switch in a scratch probe.

1. **The notched half donut T−P, mirrored, at `f64`.** It refuses `Budget{Pairs 65536}` on torus 4v1 against plane 9v5, at ε 1e-12 and 2e-13. Main pins it Embedded at every ε, and CI's 1e-12 row runs it. Restoring the vacuous touch's `few_ulps` alone embeds it; restoring `corner_cut`'s `within` alone does not. Tally for that call: vacuous −65113 (main read touching, the branch reads past), cut_within −15601. The lane reads it as a stored line a few ulps past the cell's side, which `vacuous` no longer reads as touching.
2. **The coaxial seam B−A, mirrored, at `f64`, swept 0.7 and 0.9.** It refuses `Uncertified{3v1, 5v5, Edge 18v1, Departure}` at ε 2e-13 only, not at 1e-12 or above. Restoring the cover's `inward` alone embeds it. Tally: cover −57; every other site agrees.
3. At 2e-13, four Interval bodies (the bar, the vertex-on-face P−T, the cone wedge moved, the tee's union) do not build or finish: escalation in the ambiguity band before the door, so the door never sees them.
4. At 1e-9, 1e-6 and 1e-12 every pinned Interval refusal of class 1 now embeds (6 at 1e-9 and 1e-6, 34 at 1e-12).
5. The newly refusing bodies, all mirrored `f64` bodies whose stored values sit a rounding past a cell's side or a turn, which main's slack absorbed: the cut rod ∪ stub at every ε (the sheets; round 5's subject), the notched T−P at 1e-12 and 2e-13 (`vacuous`), and the coaxial seam B−A at 2e-13 (the cover's `inward`).

I have asked the lane to run all three on the round-5 build and to say, for each, which stored value sits past which side or turn by how many ulps, and whether the finished mirrored body re-mints that row. Its answer may come while you work; I will forward it.

## Answer, briefly

1. **Bullet or build?** For the vacuous touch's `few_ulps` and the cover's `inward`: what do they read, against what, and what does PR 9588's bullet (an enclosure of one value that holds an exact value is read as the same; a hull of many values never is) require there? Is each refusal the bullet's consequence, or the build applying it to the wrong enclosure, as round 4 found for the extent's end?
2. **Does the round-5 reading cover them?** The extent end as the joint's one enclosure, and cuts on bounds only. If not, what reading of what value at each site would, and is it one rule with round 5's or a new one?
3. **The mint.** Round 5 filed one value per line at rest (`is-one-value-per-line-at-rest-needed-by-any-reader`) as a known defect, not blocking. Three mirrored bodies now refuse for values stored a rounding off. Does that change whether it blocks this unit?
4. **What refuses under your answer** that main builds, and whether any of it is geometry someone is likely to write naturally (Ev's standing condition, PR 8299). A mirrored body is natural.
5. **PR 9588's body and bullet:** what changes, if anything, and in which words.

Reply by message under the same two headings ("For Ev" and "For the orchestrator"), within 120 lines. You may read and measure read-only on `oneround/corner-readings-wip` (head `069093baf4e` when this was written; fetch it, it may have moved) and the lane's PR branch `oneround/corner-readings`; say what you ran and on which sha.
