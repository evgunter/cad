# Review: PR 11325, a torus that a groove only touches is claimed once

Tier: **single, full**. The change loosens a refusal that stands between a
body and a wrong volume, so it is not one to believe by reading.

- PR 11325, branch
  `scalar/a-torus-face-whose-loop-passes-a-wrap-edge-twice-has-a-cover`,
  frozen head `b50336c16f3`, merge base with main `6761066bee0`.
- Row:
  `work/scalar/main-red-the-torus-less-a-full-turns-keel-is-refused-by-the-cover-census.md`
  (on the PR's branch).
- Code: `told` and `torus_region_cover` in
  `crates/geom-brep/src/props/quad/rotational/torus_cover.rs`. Read
  `mean_width_side`, who calls `torus_region_cover`, and what each caller does
  with `Once`, with a count over one, and with `Unresolved`.
- Before you read the code, read the row
  `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`. The
  reading that this PR loosens is a mean width.

## What it does

The torus faces of a region claim areas. Where their rim leads off to other
surfaces, the count asked which side of that rim the region lies on, by the
remainder of the summed area over whole tori, as a mean width over the rim's
length. A remainder of zero was undecided, and now says that the region is the
whole torus, so that the sum is the count. One in band stays undecided.

## Claims to falsify

1. **No body that main refuses for this and that is wrong now passes tier 3.**
   This is the one that matters. Build turned bodies (`SenseBit` of one face,
   of some, of all) of every shape below, and compare the verdicts of head and
   merge base case by case. A turned body that passes is reported at once, by
   message, before the rest.
2. **A zero remainder means that nothing lies between the rim's sides.** I
   doubt it. The width is `2·A/P` over the *whole* rim, so a real opening with
   a small area beside a long touching rim reads zero: with 30 m of rim and
   ε 1e-9, a hole of 1.5e-8 m², which is 70 µm in radius. Build it: the keeled
   donut with a small rod through its tube, over a sweep of radii that goes
   from in band to zero, with the keel at a tube angle that leaves two faces
   and at one that leaves three. Right and turned. What does the count say, is
   the answer right, and if two turned faces read `Once`, does another check
   still refuse them there? Then the same with an *overlap* of that size.
3. **Two faces that close the torus across such a rim, turned, are refused by
   check 6 through the seam that each loop runs, always.** The PR shows a keel
   and a coin. Look for a pair whose loops do not run a seam or a wrap edge:
   three or four faces of which an even number are turned, faces cut by a
   touching ring *and* a touching coin, a face that is a disc on the torus
   beside its complement. The sum passes any set of claims that comes to one
   torus.
4. **A face too thin to have a side leaves the count undecided**
   (`claims.iter().all(Option::is_some)`). Give it a case where the thin face
   is what the turned ones overlap on.
5. **`Sign::Zero` for one FACE's own area** (a face whose claim is a whole
   torus, or nothing) falls to `None`, as before. Is that so for every path?
6. **A sphere's region never reaches this**, since its poles say each side
   (the PR ran three latitudes and added no row). Is there a sphere region that
   asks its rim? If so, does it have the same fault, or the same opening?
7. **Nothing sound that main accepts is refused now**, and no count moves:
   `a_torus_is_claimed_once`, `a_closed_rider_lying_in_a_face` and the donut
   rows of `sweep`, slow ones as well, on both trees.
8. **The rows can go red.** Mutants: Zero undecided again; Zero as `Some`
   negative; Zero as `Some` positive; the `all(is_some)` guard dropped;
   `count >= 1.0` dropped; in band read as zero.
9. The unit row `a_thin_gap_is_undecided` had its sliver widened from 5 ε to
   60 ε. Was the old sliver in band or not, and does the row still hold what
   its name says?

Run at the default ε, 1e-6 and 1.37e-12 (nothing under it is admitted), through
nextest, and say at which head each run was. Print what each side answered:
two silences are not an agreement.
