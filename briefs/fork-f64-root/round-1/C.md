## For Ev

**Recommendation (likely).** At `f64` a searched crossing should state as its root's place only an interval that actually holds the model's root. Readers and the storing door already decide "for every candidate in it, or refuse", so they stay as PR 9147 builds them. The f64 bracket the PR states holds the root only where the crossing is well-conditioned, and ratified text already gives the test for that: a crossing's sine is a pose, decided at the run's rounding reach. Where the crossing passes that test, the PR's bracket stands. Where it does not, I recommend proving the bracket's two ends at `Interval` and storing the root with that wider bracket as its reach, rather than refusing. This is one rule for every crossing that places a root, searched or closed-form. It is the root step ONEROUND is building for conics (PR 9001), with one change for both: the shallow arm stores the root with its proved enclosure instead of refusing.

**Terms.**
- **ε, K:** within ε is "the same"; beyond Kε is "apart" (K = 10). One *band* = ε.
- **u:** f64 rounding, 1.1e-16.
- **Model's root:** where the crossing really is, computed exactly from the stored f64 numbers.
- **Bracket:** two parameters the search showed lie on opposite sides of the surface. The root is stored inside it.
- **Reach:** the bracket's length along the edge. Readers allow for it.
- **Lever L/s:** s is the crossing's sine. L is the size of the numbers the surface's distance is computed from: how far the points stand from where the surface is stated, plus its radii. At f64 that distance rounds by about u·L, so the sign change that places the root moves about u·L/s along the edge.
- **Rounding reach R = (K−1)ε/(16u):** ratified in "Float rounding". It is the longest lever whose rounding still fits between ε and Kε: about 5 km at ε 1e-12 and 5000 km at the default 1e-9.

**Premise check.**
1. **The PR uses half of `[simple.conditioned]`.** The clause says to pose a computation well-conditioned where its result is decided, *then* treat f64 values as real numbers. In your words on PR 6329: "try to make our operations nicely conditioned and then treat things like real numbers".
   - A shallow root's place is not well-conditioned.
   - For this case "Float rounding" already says: "Where what is decided is singular at that pose and no re-posing removes it …, the pose's band also reaches as far as the quotient's lever passes the run's rounding reach." It was written in PR 6964 for the least turn, and you approved it there.
   - A crossing's place is singular as s → 0, and no f64 re-posing removes u·L/s. So the f64 bracket is the real-number reading only on the pose's definite side. (sure for the text; likely for applying it here)
   - The P3 row's proposed wording ("at f64 the enclosure is the real-number reading's") would write the defect into DL5.2.
2. **The two reviews do not conflict.** Their figures fall on the two sides of that one test (L taken as the carrier's size; likely):

| run ε | case | lever / R | miss (bands) |
|---|---|---|---|
| 1e-12 | 1 km cylinder, s 1e-3 | 200 | 55.9 |
| 1e-12 | 1 km cylinder, s 1e-2 / torus 100, s 1e-3 | 20 | 5.1 / 5.2 |
| 1e-9 | 1 km sphere, s 1e-3 | 0.2 | 0.10 |
| 1e-9 | 1 km, s 1e-4 / 1e-5 | 2 / 20 | 0.73 / 5.4 |

   The miss is about 0.3 × (lever / R) bands throughout. The review that bounded it at 0.06 band sampled only the definite side.
3. **It is a known P0 class, and a regression against main.**
   - The same defect was the circle × torus P0 (PR 4357): roots 185 escalations off at ε 1e-12.
   - Main's composite was sound here. Its lever reach (zero over the sine, 1000 bands) covered the 16-band miss.
   - Under the PR, a trim edge within ε of the stored point reads `OnEdge` while the model's crossing stands 56ε along. (likely: shown by the distance and the reader's rule; no body built)
4. **The class.**
   - The spline-face door already proves its box at `Interval` at every scalar, so its reach is honest at f64.
   - The conic doors guard with a rounding charge, which ONEROUND is replacing with this pose.
   - The ring composite and the line × spline-chart door have no guard.
   - Closed forms read their root as exact at f64 with no reach. Already filed: a ray's root against a trim edge (INSIDE), and a circle × circle crossing (ONEROUND's PR 9005).

**A (recommended): decide the pose; past it, prove an enclosure at `Interval`.**
- Every crossing that places a root first decides at f64 whether its lever L/s is within R.
- **Within R:** the PR's state. The bracket is adjacent floats read as real numbers, and its miss fits the room between ε and Kε.
- **Past R:** the bracket's ends are read at `Interval`, widened outward from the f64 bracket until `Interval` proves opposite sides. The f64 candidate is stored inside, and the bracket's length is the reach. A closed form past R is evaluated at `Interval` for its enclosure and is carried like a searched root.
- **Readers: unchanged.** They decide every candidate over the reach, or refuse.
- **Storing door: unchanged.** It admits only inside the bracket. The bracket's type is minted only from the pose's definite side or from an `Interval` proof, so an unposed f64 bracket does not compile.
- **What it makes true:** at every scalar, the stated reach holds the model's root. f64 stays real numbers wherever the crossing is well-conditioned. Your PR 6329 words cover the rest: "if we actually want it accounted for then we can just use interval".
- **Worked example:** ε 1e-12, a 1 km cylinder, s 1e-3. The lever is 1000 km against R ≈ 5 km. The `Interval` bracket is about the rounding window, roughly 1e-9 m (estimated): near main's own reach at this ε, and hundreds of times tighter than main's at the default ε. A crossing in the face's interior builds, a trim edge inside the window refuses, and nothing reads wrong.
- **What it leaves:** `Interval` runs inside the f64 build at shallow crossings, as the spline-face door already does everywhere. Reversible.
- **What is yours:** one sentence in "Float rounding". Where a pose's band is reached and the result's readers carry a reach (a stored root), that side proves its enclosure at `Interval` instead of refusing.

**B (defensible): decide the pose; past it, refuse.**
- Same as A within R. Past R, the crossing refuses typed with a sized recourse. In the example: "a tolerance of at least 2e-10 m places it".
- No new text and no `Interval` in f64. It is the ratified clause alone.
- It refuses buildable bodies that main answers: every crossing with s < L/R. That is sines below 0.2 at ε 1e-12 on a 1 km part, and below 2e-4 at the default ε.
- The test is about 30× conservative, so most of what it refuses missed by under a band.
- Your least-turn ruling refused because nothing downstream could carry the error. A crossing's readers already carry a reach, so refusing here throws answers away.

**Rejected.**
- **C, the PR as it stands, plus the P3 wording:** wrong answers outside the band, a regression against main.
- **D, `Interval` for every searched crossing, no pose:** honest, but it does at f64, on well-conditioned crossings, the work `[simple.conditioned]` exists to avoid. It also departs from the conic root step and does not reach closed forms.

**PR 9001 (conics, open).** Its root step is this pose. Its decision 1 (a sign read in double-double) is another way to prove the shallow side. Its step 3 refuses where A would store with the `Interval` bracket. One answer should serve both. Under A, the 17 carriers it would refuse under its alternative are likely stored with a reach of a few ε instead (not measured). That lowers what decision 1 buys.

**Ratified text.**
- **"Float rounding", re-posing paragraph:** name a crossing's place beside the least turn (a clarification), and add A's sentence (yours).
- **DL5.2:** "the enclosure of the model's root its search proved" stays. One clause: at f64, a bracket read as real numbers is that enclosure only on the pose's definite side.
- **Provenance:** DL5.2 is agent text you approved in passing (PRs 7176, 7641, 8145, 9134). The rounding-reach sentence is PR 6964's, approved after your questions about the floor.

**Merging PR 9147.** It should not merge on its current f64 reading: that lands wrong answers outside the band, so this is not only sequencing. Deciding the pose is ratified and needs no question. With the pose added it may merge, and the shallow side can keep main's reach or refuse until A or B is built. That choice is sequencing.

**Confidence.**
- Recommendation: likely.
- The pose is owed: sure for the text; likely for its application here.
- The two reviews fit one law: likely.
- The PR's wrong answers past R: likely.
- The line × chart door has the same exposure: likely (read, not run).
- The spline-face door is honest at f64: likely.

## For the orchestrator

**What I assumed.**
- L is the carrier's or surface's size: 1 km, and the torus's 100 m. The unit should read the exact lever: the span's cover's far distance from the surface's datum, plus the surface's radii, plus the point's distance from the world origin, since `closed` evaluates `net.eval` in world coordinates.
- R comes from `tolerance.rs`: box 1e3 m, floor 16u·box, K 10.
- The `Interval` width factor (about 10× u·L/s) is inferred from PR 9147's own "up to 1.2 bands" at the default ε. Not measured.

**Measurements that would decide things (not run).**
1. Lever/R for every fixture of both reviews, with the exact-rational oracle (`enclosure_rows`). Expect the miss under about 0.5 band on every fixture within R, and past it on the rest.
2. For A: the `Interval`-proved bracket's width, and whether it encloses the root, on the brief's six fixtures.
3. The line × spline-chart door: a shallow line against a patch 1 km out, at ε 1e-12. Expect a miss of about u·L/s with no guard, on main today.
4. Which suite rows and bodies fall past R at each ε of CI's matrix. That is what adding the pose to PR 9147 changes.
5. For PR 9001: whether its 17 carriers store under A with a reach of a few ε, against refusing.

**Errors in the PR or the brief.**
- PR 9147's sweep says line × chart proves signs "in certification arithmetic". `line_patch.rs`'s module docs say "reals at `f64` with no pad or charge", so it has the composite's exposure, unguarded on main.
- The PR body's argument excludes only charging. It never weighs the pose that "Float rounding" prescribes for an unremovable singular quotient.

**Merge path for PR 9147.**
- Add the pose in `walk.rs` before `closed`: decide `R·|F′|/|C′| − L`.
- The walk holds a `Band`, not a `Tol`. Take R through ONEROUND's ruled hand-down (`work/oneround/a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol.md`, parked) and share that plumbing.
- Interim for the shallow side, either:
  - main's reach (bracket arc + zero × lever). It is a pad, but it is sound on every measured case; nothing newly refuses against main, and nothing reads wrong.
  - refuse. Clean by the text, but it newly refuses a class against main, which Ev's PR 7140 condition says to report first.
- Lean: the first if measurement 4 shows many rows; else refuse.
- The stacked unit `scalar/the-door-takes-the-enclosure` (`Encloses`): the f64 `Bracket` mint should require the pose's witness, as U5's `ApartSine` does.

**Notes for whoever builds A.**
- Form the widened ends at `T` by constant multiples of the f64 bracket's width, so nothing re-enters from an f64 place and a dual still reads its base's bracket.
- Evaluate those ends at `Interval` through `Interval::from_certified`, as `spline_face.rs` lifts its data.
- Past R, an f64 bracket holds more than four scalars, so `decide_each` returns `Stretch` and `joined_on_face` refuses there. That is honest; reading it by its reach later is SPLICE's.

**Rows and filings.**
- File one SCALAR class row: "a crossing placed at f64 decides no transversality pose at the rounding reach". It covers the composite (on PR 9147) and line × chart (main).
- Its refs: ONEROUND's parked row, INSIDE's `a-rays-root-rounding-reaches-its-order-but-not-its-trim-test-or-the-blocking-arms`, and PR 9005's `torus_arms` circle × circle note (16–17.8 bands).
- Withdraw or re-scope `work/scalar/dl5-2s-proved-enclosure-at-f64-is-the-real-number-readings.md`. It is a defect, not wording.

**Off-question defect.** PR 9160 (CONIC, open) computes R as `Tolerance { eps: band.zero(), k: band.k() }.rounding_reach()`. ONEROUND's ruling in the parked row above forbids computing a reach off a band ("a second home for the run's tolerance"). One of the two has to give; it belongs to the CONIC and ONEROUND orchestrators.

**Not read, or not found.**
- I did not read the stacked `scalar/a-legs-section-side-reads-every-candidate` branch beyond its commit titles.
- PR 9160 credits Ev on PR 7258 with "refuses those poses typed and reads nothing wrong". I did not find that wording in PR 7258's comments, so I did not rely on it.
- Ev has not commented on PR 9001.

