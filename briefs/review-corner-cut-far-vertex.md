# Review: vacuous runs a touching edge on past a convex corner (PR 8554, P0)

PR: https://github.com/evgunter/cad/pull/8554, branch `embedchart/corner-cut-far-vertex`. Freeze on the head you start at and say which.
Discipline: `briefs/review-common.md` on `embedchart/briefs` binds.
Row: `work/embedchart/a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents.md`. Brief the lane had: `briefs/fix-corner-cut-far-vertex.md`.

## The lane's trace, and the claims to test

1. **Cause.** Past the cut, the cell's side is touched by the ruling B1–N1. That ruling's v range ends 4.9e-15 short of the rectangle's top (two enclosures of B1), more than few_ulps(2). So `vacuous` reads the side as uncovered and the cell is Local at every depth. Verify on the body: the revolved notch, now ported as a row.
2. **Fix.** `vacuous` runs the touching edge on past a convex corner, to the partner line's far bound, reusing `sides_are_the_faces`' run_on/convex reading.
   - Is this sound? What certifies that the face is absent beyond the corner, and that the run-on stretch covers exactly the uncovered gap?
   - Does it rest on any vertex concession (the two enclosures of B1 being one point)? If so, is that concession the same one `sides_are_the_faces` already makes, and is it documented?
   - Does any gap remain that no tolerance bounds?
3. **The surviving mutants**, which the lane argues are equivalent: dropping `convex`, and running past the partner's bound. The lane says `inside=false` excludes a reflex partner.
   - Test this with a constructed reflex case if you can.
   - If a mutant is not equivalent, give a row that kills it.
4. **"The cut is fine."** `cut_at`/`corner_cut` are unchanged and the cut's gain (60 E + 2 budget) is identical. The two census bodies already read Embedded on main, probably since PR 8424 (not bisected). Spot-check one.
5. **The body row's pinned refusals** at ε<1e-6 are claimed to be not the cut's: turned P×T Budget Depth, and mirrored S×P Budget Pairs. Confirm they are unchanged with a midpoint cut, and check the new P1 row filed on EMBED's slate.
6. **Collateral.** Does running on past a convex corner change any verdict elsewhere? Use the tour walk, the census door and the slow-set rows that read `vacuous`, as far as feasible. Report any Embedded→Refused, or any Refused→Embedded that lacks an argument.

`clearance.rs` is EMBEDWALK's. If the PR touches it, check that the change is logged in `work/embedwalk/log.md`.

Do not merge. Push probes to `embedchart/corner-cut-far-vertex-review-<A|B>`. Report via send_message to "@parent" with a verdict and findings by severity.
