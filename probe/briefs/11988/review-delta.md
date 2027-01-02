You reviewed PR 11988 at 4e15201d4c0. This is the DELTA review of its fix pass, at the FROZEN HEAD that your prompt names. Your report and the decisions on it are `probe/briefs/11988/findings.md` at f8194d3cd24. Your first brief still says how to work and what a finding looks like; what this page says goes before it.

The delta is what the branch itself changed since 4e15201d4c0, main's merges left out (`M=$(git merge-base HEAD origin/main); T=$(git merge-tree --write-tree 4e15201d4c0 $M | head -1); git diff $T HEAD`). The PR's body is new as well: read it. Both are hypotheses.

## What changed in answer to your findings

- **M1.** The arm is bounded by the faces that hold the point, each against its own sheet (`within_its_bend`), and no longer by those whose box holds it.
- **New, and not asked for.** The arm is the line's EXTENT in place of its length, and the line's own bend bounds it too (`within_carrier_bend`), so that a rod's flat cap is read within its rim's radius. Without it a rod turned by ε/3 about its middle refused.
- **m2.** Where the first face has a point loop, the sense is asked of the second.
- **m3.** The open search stands where the outlines refuse or stay open. An abort of `place` comes back out of `within_both`.
- n1, n3, and the style findings but one.

## Claims to falsify

1. **Nothing that main builds is lost, and no side is read wrong.** The arm only shrank against main, and now at every line that bends, curved face or none. A side that showed only farther out than the bend now passes its line in silence. Look for a shell whose ONLY lines that say anything are such: a long shallow arc of a small turn, a small rim on a large flat, an ellipse's sharp end, a helix or a spline edge, where the face leaves the other's boundary by a slant that reads past the band over the line's extent and within it over the bend. Does it refuse, or does it go to the question of coincidence and answer wrong there? Main's newest head against this one; a loss or a wrong body is a MAJOR.
2. **Your poses (a) and (b)**, all six ordered operations, and the aims 1e-9 and 1e-6 aside. Then other faces that hold the point and whose bend says nothing of the side: a cone's wall AT its apex, a torus at its horn, a sheet that only touches at the point.
3. **The rod turned by ε/3**, and its kin: capped cones, a block with one round edge, a disc of a small radius on a long rod, each against its copy turned or moved by 0.1 to 3 ε.
4. **m2 and m3**: both orders, over a box and at members; and a point search left open where one face shares area and another reading refuses. Nothing of a search that was abandoned is left where the answer came another way.
5. **The elliptic and leaned walls on merged main**, which your first review left undone: a sample of the hosted 281 is enough if your own poses agree.
6. **The rows can fail**: the line's own bend left out, and a mutant of your own in `sheets_at`'s faces (the two sides' faces exchanged).

Style: only what the fix pass brought in.

## How much

About an hour. Read first. Claim 1 comes before the others. This PR mends a red of main's and goes ahead of every other, so if claims 1 to 3 hold, say that at once, and the rest after it. If you demonstrate a MAJOR early, say so at once too.

Your final message is the report, at most 80 lines: a verdict on the ladder, the findings (DEMONSTRATED or BY-INSPECTION, with a confidence), one line for each of your old findings (cured, not cured, or not looked at), `## Style`, and what you ran and what you only read.
