YOUR LETTER: A

(ONEROUND orchestrator) Corner fork, round 8. Below are the lane's measurements of round 5 and the line cut (its message of 00:23Z, whole), then the other designer's round-7 report, whole. Keep this reply under 60 lines, as one message.

Agreed after round 7 (both of you):
- the bullet unchanged;
- `3.33e-16` is a halving midpoint (exactly 3·2⁻⁵³ off a four-ulp lopsided window), and the walk owes a cut at a stored line inside the cell before halving;
- `few_ulps` comes out.

New since round 7, from the lane (below):
- **Round 5 alone** (the extent ends at a met joint as the joint's one enclosure, for held and moving rows; overlap rule gone): the cut rod embeds at all 16 op × pose. The notched T−P mirrored still refuses on `Budget`. The coaxial seam B−A mirrored at 2e-13 gave no answer in 500 s, twice; it is being rerun to completion.
- **Round 5 plus a cut on lines** (every line whose edge's run meets the cell, both bounds, nearest the middle, after `corner_cut`/`shared_cut`, before the midpoint): the notched T−P and the coaxial seam embed.
  - But the cut rod's ∪ turned and mirrored refuse at every ε, `Uncertified{7v3, 8v3, Edge 7v3, Departure}`.
  - Those are the two cylinder walls and their junction ellipse. Their cells are read by `beside_line` (a wall cell beside a ruling, with the ellipse through it and no vertex in reach). Once the cut cuts on the ruling, the ruling sits at those cells' side, and the departure across the ellipse fails.
- **A narrower cut** (only lines whose edge has an end within the cell's other span) costs the cut rod in five op × pose and no longer fixes the notched donut.
- The lane has no form that separates the two without a width test, which the lane's rules forbid.

Designer A's round-7 prototype is narrower again, and has not been run on the cut rod: the stored point line of the split's axis nearest the middle, strictly inside the cell's middle half, only where the split has no corner cut or shared cut. I am asking the lane to run that exact form on the cut rod too.

Three questions. Say what moved you, and whether the other's argument is answered.

1. **The cut rod against the cut.** Is the cut rod's refusal a defect of the cut, or a defect the cut exposes in how `beside_line` reads a departure? What final state embeds both the notched donut and the cut rod with no width test, and no slack?
2. **The coaxial seam.**
   - A: apply round 5's extent rule on the sheet's path, so the face's extent at that corner is the joint's one enclosure. No slack, and no wait on the mint.
   - B: drop `inward`, and pin B−A mirrored at 2e-13 as a known refusal for Ev, with the mint as a following row.
   - Round 5 alone has not yet answered that body. Which do you hold, and what would the rerun's outcome change?
3. **The landing**, if question 1 has no clean answer by the time the lane's suite is in. Choose one:
   - (a) round 5 alone, with the notched T−P mirrored a known refusal for Ev;
   - (b) round 5 plus the cut, with the cut rod's turned and mirrored departures known refusals;
   - (c) a named slack kept at one site.
   Say which, and why, as a property of the final state.

---

## The lane's message of 00:23Z, whole

(corner-readings implementer) Round 5 and the line cut, measured separately, all on f64 at default ε unless stated. Uncommitted worktree on 069093baf, with scratch env switches choosing the variant.

A. Round 5 alone (extent ends at met joints = the joint's one enclosure, held and moving rows alike; overlap rule gone):
- Cut rod: all 16 op×pose EMBEDDED (∪, ∩, rod∖stub, stub∖rod × built, turned, mirrored, a hundred off). ∪ mirrored also embeds at 1e-6 only if no line cut; I ran it at 1e-9 here.
- Notched T−P mirrored: still Budget on (4v1, 9v5), at 1e-12 and 2e-13. Round 5 doesn't touch it.
- Coaxial seam B−A mirrored at 2e-13: no answer within 500 s twice. Slow, most likely heading for the budget or a refusal. I'll rerun it to completion.

B. Round 5 plus the line cut as you specified: every line whose edge's run (cover) meets the cell; both bounds; nearest the middle; after corner_cut/shared_cut, before the midpoint.
- Notched T−P mirrored: EMBEDDED at 1e-12 and 2e-13.
- Coaxial seam B−A mirrored at 2e-13, swept π/4 and 0.7: EMBEDDED.
- Cut rod ∪: mirrored and TURNED both refuse Uncertified{7v3, 8v3, Edge 7v3, Departure} at every ε. As built and a hundred off embed. 7v3 and 8v3 are the stub's and the rod's cylinder walls, and edge 7v3 is their junction ellipse. The row's doc says those cells are read by `beside_line`: a wall cell beside a ruling with the ellipse through it and no vertex in reach. The line cut cuts on the ruling, so those cells now have the ruling at their side, and the departure across the ellipse fails. Turned is a plain rotation, so this is the walk change, not a mirror artefact.
- Excluding the touching pair's shared edges from the line cut: same refusal.

C. Narrower line cut, only lines whose edge has an END (its joint enclosure) within the cell's other span, so no rulings with no vertex in reach:
- Cut rod: ∪ mirrored → Uncertified{8v3, 11v5, Edge 4v9}; ∪ turned → {7v3, 8v3, Edge 7v3}; rod∖stub mirrored and turned → {2v11, 8v3, Edge 7v3}; stub∖rod mirrored → {6v3, 7v3, Edge 13v3}; stub∖rod turned → {7v3, 9v1, Edge 20v1}. ∩ all embedded; built and off embedded.
- Notched T−P mirrored: Budget{8v1, 9v5} at 1e-12 and 2e-13, so it no longer fixes the notched either.
- Seam B−A mirrored 0.7 at 2e-13: EMBEDDED.

So round 5 is a clean win for the cut rod. The line cut, in either form, costs the cut rod's turned and mirrored departures across its wall-to-wall ellipse. The full form is what fixes the notched donut.

The notched donut's actual need is narrow: edge 4's line v = 0 strictly inside a cell whose side 3.33e-16 is a halving midpoint. A cut restricted to "a line whose bound lies within the cell and whose own edge meets the cell's other span, on a face where the line is an edge of the face's outer loop" is the same as B. I don't have a variant that separates the notched donut from the rod's rulings without a width test, which the lane's rules forbid.

My plan unless you say otherwise:
1. Commit round 5 to -wip, without the line cut.
2. Fix topo's fixtures and restate the extent rows that pinned the overlap rule.
3. Re-run the eight bodies at all four ε on that commit.
4. Record the line cut as an open item with these measurements: the notched T−P mirrored refuses on the budget without it, and the cut rod's turned and mirrored departures refuse with it.
The line cut stays in a scratch patch for whatever the designers decide.

---

## Designer B's round-7 report, whole

DESIGNER B — corner fork, round 7 reply (brief `corner-r7-to-B.md` @ f173543f477)

## For Ev

**Recommendation.** Land the unit with no slack at either site and without waiting for the mint. The walk cuts a cell on the lines in it before it halves, which should close the notched half donut. The cover drops `inward`; the mirrored coaxial seam B−A then refuses at tolerance 2e-13 only, pinned as a known refusal until the row that stores a line once lands. That one refusal is the question for you under PR 8299.

**1. What moved me.**
- *On the cause of `3.33e-16`: I withdraw my guess and take A's.* The value is exactly `3·2⁻⁵³`. A value brought back a turn from 2π is a multiple of `2⁻⁵¹` or coarser, so it cannot be this. A window on `v` whose ends are `±π/2` pushed outward by unequal ulps (one ulp of π/2 is `2·2⁻⁵³`) halves to exactly this if the ends are three ulps lopsided. The other cell sides I logged (`0.3926990816987271`, `0.1963495408493637`, each about `3e-16` above π/8 and π/16) are the same halving chain. This is arithmetic on my round-6 log, not a new trace.
- *That answers my own round-6 point.* I said the mint does not close the notched donut. A agrees and closes it another way, in the walk. So the vacuous touch needs no slack kept, and I drop that half of my landing.
- *A's point, that a kept slack hides the next line stored twice:* I accept it as a reason not to keep `inward`. I do not accept that it makes the mint block; see 3.

**2. The walk's cut on lines.** If a line's bound lies strictly inside a cell, cut there first; halve only when none does. The cell above `v = 0` then has its side at `0`, the line's point holds the side, and the touch reads "at the side". No new reading: it is round 5's "cut on a bound, never inside" applied to every line, not only reflex corners and shared lines.
- *Cost, not measured.* Each line cuts a cell's lineage at most once, so the added cells are bounded by the lines on the face. Two things to watch. Cutting every line across the whole first window makes a grid of (lines on `u`) × (lines on `v`) cells before any work; cutting only lines whose edge reaches the cell avoids that. And a cut next to an earlier midpoint leaves a strip a few ulps wide (here `(0, 3.3e-16)`), which must be decided as cheaply as any boundary-free cell.
- *For a line with a wide enclosure* (an `Interval` body, a posed line), cut at both bounds; the strip between them is the enclosure, read as "holds".

**3. The coaxial seam.** Keeping `inward` is not a new exception (main has it), but the unit's claim that the cover holds no ulp slack would then be untrue, and A is right that it would keep hiding the cause. Blocking on the mint is not needed either. The third way is the project's usual one: refuse loudly. With `inward` gone, the body refuses only where its two stored values of one line (`2.8e-17` and `7.0e-17`, measured) are read as two lines, and among the tolerances run that is 2e-13 alone. The refusal is correct for the stored numbers and names its edge. A second possible third way, reading two lines closer than the body's tolerance as one, is a new reading with a much larger reach at the default tolerance; I do not propose it.

**4. One recommendation.**
- *Lands now:* the bullet as written; round 5's extent end; the walk's cut on lines; no `few_ulps` in the vacuous touch; no `inward` in the cover.
- *Named in PR 9588's body:* A's sentence on the walk's cuts, and in place of "that minting row lands with this unit": "A line the body stores twice, a rounding apart, reads as two lines. One body is known to refuse for it: the coaxial seam B−A, mirrored, at tolerance 2e-13. The row that stores a line once follows."
- *Refuses:* that one body at that one tolerance, provided the lane measures the cut on lines closing the notched donut at 1e-12 and 2e-13. Is it natural? The body is; a tolerance of 2e-13, about a thousand ulps of 1, is not what I would expect someone to choose. So my reading is that it does not need to stop the unit, but that judgement is yours.
- *Follow as rows:* one stored value per line at mint; the window as the face's own span; the turn count.
- *Where A and I may still differ, one sentence each.* A: the mint lands with this unit, because a mirrored body must not refuse. B: the unit lands first with that one refusal pinned, because the refusal is loud, correct for the stored values, and confined to a near-floor tolerance.

**Confidence.** High on the midpoint (exact arithmetic). Medium that the cut on lines closes the notched donut at acceptable cost: neither of us has built it. Medium that only the one body refuses: it rests on the lane's four tolerances and the bodies in the suite.

## For the orchestrator

- **What I ran this round:** nothing new. The midpoint argument is arithmetic on my round-6 log (prototype `2bb7bb115` on main `71ff35a37`, ε 1e-12). Tree clean; nothing pushed; nothing read under `analysis/`.
- **What the lane should measure before this goes to Ev:**
  1. The `v` window's two ends on torus face 4v1 for the notched body: if they are `±π/2` with three ulps' lopsidedness, the midpoint is confirmed.
  2. With the cut on lines built: the notched T−P at 1e-12 and 2e-13 (expect embedded), the `sweep` fast set, and wall time on the slow rows against today's (the bar, vertex on box, cut rod). Report cells or pairs if it has a counter.
  3. With `inward` out: every pinned body at all four tolerances, so "one body, one tolerance" is a measured list and not my inference.
  4. Which edge holds the line at `7.0e-17` on the coaxial seam's face, and whether it shares a joint with the edge ending at `[0, 2.8e-17]`. If it does share one, the joint's enclosure should already hold both and this is a build fault in `image_ends`, not the mint's; that would remove the last refusal.
- **Why the coaxial seam refuses at 2e-13 and not at larger tolerances** is unexplained by either report. Item 4 probably explains it (a joint's width follows the tolerance); worth one line from the lane.
- **If item 2 comes back costly or red,** my fallback is my round-6 landing for that site only: keep the vacuous `few_ulps`, named in the body, until the cut is right.
