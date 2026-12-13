## For Ev

**Recommendation (likely): a searched crossing states nothing new about rounding at `f64`. A crossing too shallow to place is not a crossing to place: it is the tangent pose, decided before the search closes, with its band reaching to the run's rounding reach. Past that decision the adjacent-float bracket is the root, read as a real number, and readers and the storing door stay as PR 9147 has them. PR 9147 should not merge without that decision in front of its bracket; that is more than sequencing.**

**Terms.**
- *Searched crossing*: a curve × face crossing with no closed form, found by bisection and stored as one `f64` parameter.
- *Bracket*: the two parameters the search closed on, with opposite residual signs. At `f64` they are adjacent floats.
- *Band*: within ε is the same point, beyond Kε is apart (K = 10). "Bands" below are multiples of ε.
- *Headroom*: (K − 1)·ε, the room the run's admission rule reserves for `f64` rounding.
- *Rounding reach* `R`: the admission rule read as a length, `box · (K − 1)·ε / floor` ("Float rounding"). About 5 000 km at the default ε of 1e-9, and about 5 km at ε 1e-12.
- *Lever of a crossing*: `L / sine`, where `L` is the size of the numbers the surface's residual is formed from and the sine is the crossing's angle to the surface.

**Premise check.**
- The question as asked ("what should the crossing state about where its root stands") assumes the fault is in the statement. It is one level down. Bisecting a residual to its sign change is a division by the crossing's sine that nobody wrote: the root moves by (residual rounding) ÷ sine. `[simple.conditioned]` already rules on that: "a quantity that can vanish is a pose decided before anything divides by it". The composite's search divides without the pose having been decided.
- Both reviews are consistent with this (sure, by arithmetic on their figures). Every measured row that stands more than 0.1 band off has a lever past `R`. The one row inside `R` (default ε, 1 km sphere, sine 1e-3) is 0.099 band off. The second review's fixtures (default ε, sines of at least 1e-3) all sit inside `R`, which is why it found 0.06 band.
- The PR's reading of `[simple.conditioned]` uses half of the clause. "Treated as real numbers" is conditional on "posed so that it is well-conditioned where its result is decided". The P3 wording row it files therefore asks the wrong question.
- The consequence one review names is real in kind (likely; no body was built). At ε 1e-12 the stored point stands 55.9 bands from the model's root with a stated reach of zero, so a reader can give a definite answer about a point 5 escalations from the truth. This is the class closed as a P0 for the circle × torus door (PR 4357). Main does not have it on the composite: its lever reach of 1 000 bands covered a 16-band miss. PR 9147 removes that cover.

**Answer 1 (recommended): the shallow crossing is the tangent pose.**
- What it makes true: before a crossing is closed on, its sine is decided against the rounding reach on its lever. Where `L / sine` is definitely inside `R`, the bracket is placed as PR 9147 places it, and the true root is within the headroom of it. That is the same promise every other `f64` value carries, and the band's gap between ε and Kε already absorbs it. Nothing is charged or padded.
- Otherwise the crossing joins the curve × face tangent pose's existing outcomes (a touch window, or the tangency refusal). The refusal names the lever and the reach, as the mate's `PastRoundingReach` does.
- Readers and the door do not change. `decide_each`, `decide_every` and the door's "inside the bracket, and reads on" check stand as built.
- Worked example: a spline edge crossing a 1 km cylinder at sine 1e-3 with ε 1e-12. The lever is 1 000 km and `R` is 5 km, so it refuses as a tangency with the recourse "this tolerance cannot place a crossing this shallow on a surface this large". At the default ε the same crossing has `R` of 5 000 km, is placed, and stands 0.1 band from the truth.
- What it leaves possible: a crossing far from any trim edge refuses although its position would not have changed any answer. At ε 1e-12 on kilometre-sized surfaces this refuses everything shallower than about 11°. That is what the admission rule says an ε that tight can afford. Reversible: the decision is one step in front of the search.
- It is one rule for the class. A closed-form crossing dividing by a sine already owes this pose under "Re-posing, never charging". The conic doors' root step in open PR 9001 section 2 has this as its first step. The composite should be an instance of that root step, not a second design. If you admit PR 9001's double-double sentence, the composite gains the same middle rung and refuses less.

**Answer 2 (defensible): the `f64` search proves its bracket at `Interval`.**
- What it makes true: the bracket's two ends are the nearest parameters whose residual sign is proved by an `Interval` evaluation of the stored data. DL5.2's "the enclosure its search proved" then holds literally at `f64`. The bracket is about (rounding ÷ sine) long, and readers answer for all of it or refuse.
- Pro: it refuses only where the enclosure straddles an answer, which is PR 8145's ruling to the letter. It needs no threshold, and it answers shallow crossings that Answer 1 refuses.
- Con: every `f64` searched root then accounts for rounding, which `[simple.conditioned]` exists to prevent ("handling rounding everywhere is complicated"). Searched crossings would be handled by a different mechanism from closed-form ones, which stay with the pose. A dual's tangent at such a root divides by a slope nothing has shown is away from zero. Whether the root is one crossing at all rests on a monotonicity read at `f64` with the same conditioning.
- PR 9001 uses this same bracket only as the refusal's window, and I would keep it in that role.

**Answer 3 (rejected): PR 9147 as it stands, with DL5.2 re-worded to "the real-number reading".** It writes the defect into ratified text.

**Rejected: restoring a band ÷ sine reach.** PR 8145 removed it, and it makes every landing on a trim edge refuse.

**Ratified text I would change.**
- "Float rounding", under "Re-posing, never charging" (yours; ratified on PR 6329): add that a search which closes on a sign change divides by the slope at the root, so the crossing's transversality is a pose decided first, on the lever of the numbers its residual is formed from. Today the only example is the least turn's pole, and two reviewers and an implementer read the clause as not reaching a search.
- DL5.2 (agent-written; you approved it with "looks good" on PR 8145): "the enclosure of the model's root its search proved" should say what proves it at `f64`. Under Answer 1 that is the pose decided inside the rounding reach, with the root within the headroom of the bracket. The P3 row closes into this.

**Confidence.**
- Recommendation: likely.
- The misses are residual rounding ÷ sine, and the rounding-reach test separates the measured rows: sure on the arithmetic, likely as a law (six rows).
- PR 9147 as built regresses main on the composite at tight ε: likely.
- Answer 1 refuses nothing main answers correctly at the default ε: unsure. Main never refused these crossings away from a boundary, so the count has to be measured.

## For the orchestrator

**Merge.** This is not only sequencing. On the composite, main is sound and over-refusing; head `4c9c76dfdd` answers trim-edge landings and is unsound past the rounding reach, with nothing in the door to catch it. The conic's bisected root still has its `RootSlack` charge meter (`conic_quadric_sub_root_slack`, `bool_circle_torus_sub_root_slack`), so it is covered until ONEROUND replaces it. The composite has neither. I would hold 9147 until `walk::closed` is preceded by the pose decision, even in a minimal form, and have the stacked units (`a-legs-section-side-reads-every-candidate`, `the-door-takes-the-enclosure`) read the same bracket afterwards; their reading of the bracket does not change under Answer 1.

**Is it Ev's?** Answer 1 follows from ratified text as I read it. Ev's part is the one sentence in "Float rounding" and the DL5.2 wording, plus the choice between Answers 1 and 2 if the other designers split that way. It overlaps PR 9001, which Ev has not answered: its section 2 root step (step 1 the pose at the rounding reach, step 3 the `Interval`-proved window) is the class's root step. I would put this question on that PR or cross-link it, and not open a parallel fork.

**Measurements that would decide things (not run).**
1. Run `enclosure_rows`' exact-rational oracle over a grid of (ε, carrier size, sine), tabulating miss against `L / sine ÷ R`. This confirms the separation and fixes what `L` must be. I assumed `L` is the magnitude of the coordinates entering `implicit_residual(surface, net.eval(t))`. If the net is evaluated in world coordinates, `L` is the distance from the world origin, not the surface's size, and a small torus far from the origin has a long lever. PR 9001 says "a lever local to the surface"; check that against where the residual's numbers are actually formed.
2. Count what Answer 1 newly refuses on the suite and on the reviewers' fixtures at ε 1e-9 and 1e-12, against main and against head.
3. Build the body the first review described but did not build (a trim edge within one zero of the stored point at 55.9 bands off), to confirm a definite wrong `OnEdge`.
4. Check whether the form's monotonicity (`spline_composite_slope`, proved at `f64`) can read one-signed where the exact form is not, at a lever past `R`. If it can, the pose must be decided before the monotone verdict, not only before `closed`.

**Assumed or not checked.**
- "Bands" in the brief's table: I took them as multiples of ε. The 55.9-band row is then 5.6e-11 m along the carrier, and 5.6e-14 m of residual at sine 1e-3, about half an ulp at 1 km. That fits.
- I did not verify the PR report's claims that line × chart "proves signs in certification arithmetic" and that the spline-face door's Krawczyk box is `Interval` inside the `f64` lane. If both hold, two of the four searched doors already are Answer 2, and the class has two mechanisms today. That is worth saying to Ev whichever answer is taken.
- `git log -S` on the rounding-reach sentence returned only merge commits (PRs 8324 and 8941) in this checkout. I relied on DESIGN's companion table for "Ratified (Ev, PR 6329)" and on PR 8145's comments for DL5.2.
- The plugin GitHub MCP server failed to connect; `gh api` reads worked. The first `git fetch` reported a ref-lock error on `origin/main`; the second was clean, with `origin/main` at `ad9bb880d0`.

**Plumbing.** ONEROUND's parked row (`a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol`) rules that the reach is read where a `Tol` is held and handed down beside the band; `Band` gets no reach door. The composite's `method` holds a `Band`, so the same signature change lands on `curve_face::cross` and its callers. It should be one change shared with that row, not two.

**Off the question.**
- `work/scalar/dl5-2s-proved-enclosure-at-f64-is-the-real-number-readings.md` is rated P3 "wording". On this evidence it describes a soundness gap and is under-rated. Its claim that `[simple.conditioned]` "settles what the code does" should be corrected in whichever unit builds this.
- The same row says the conic's `half_angle::Bisected` bracket "is minted the same way, though it was not measured". It is covered today only by the charge meter, which ONEROUND deletes. That deletion must not land before the pose step does; the distance-walk row already says "never before it".
