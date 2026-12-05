## For Ev

**Recommendation (likely): the general issue is real but it covers only some of the listed cases, and its answer is in the value, not at the decision.** At the box scalar a value should carry, beside its range, how it depends on each parameter to first order: an affine form `v₀ + Σᵢ aᵢ·(pᵢ − cᵢ)` over the box's parameters plus a certified interval remainder. This is the "affine-form lane scalar" E12 rejected. That rejection argued only about identities, which the symbolic tier now proves. So the box scalar becomes `Sym<Affine>` in place of `Sym<Interval>`. On that basis:
- **PR 7835 (fixed place for the side reader's ray): do not build** (likely). It is a one-site workaround for this issue, as you suspected. One measurement (M-c below) confirms it or brings it back.
- **PR 7852 (read the margin's normal form too): yes** (likely), as the decision-side rule and not as the answer to the general issue: a decision reads the intersection of every certified enclosure of its margin that it holds. It stays useful afterwards, for exact non-linear cancellations a first-order form leaves at O(w²). Answer 2(a): it is needed under either mechanism.
- **The per-site re-spellings for occurrence count (PR 7724's second readings, the ~25 offsets row, the radius-gap spelling's cost at `Interval`): stop dispatching them.** Remove the second readings once the scalar lands and a differential shows no verdict turns. Keep `Real::meet_readings` and PR 7724's root clamp. The clamp makes roots bounded, which is a separate fix.
- Before any of it is built: one probe (below) that evaluates the existing expression graphs in affine arithmetic. It decides whether the new scalar pays for itself.

**Terms.** *Box*: the parameter values a leaf covers. *Member*: one point of it. *Enclosure*: an interval sure to contain the true value at every member. *Dependency loss*: interval arithmetic combines ranges, not functions, so `h − h` over `h ∈ [1, 1.1]` encloses `[−0.1, 0.1]`. *Node*: the expression graph `Sym` carries beside each value. *Normal form*: that expression as a polynomial with like terms cancelled. *Affine form / first-order model*: the value as a linear function of the parameters plus a small interval remainder. `h − h` is then exactly 0, and a non-linear expression is off by O(w²) in the box width w, not O(w). *Place*: a number the code chose to evaluate at, which is never a `T`.

### 1. Premise check: four different things, of which one is your general issue (likely)

**A. Dependency loss in a value that is an explicit function of the parameters.** This is your issue. Instances:
- PR 7852's margins (a tilted cap's height read through two vertices);
- PR 7724's `b` and `c` and the ~25 offsets read twice;
- the radius gap `‖w‖ − r` at `Interval`;
- the root whose subtrahend is 0 at every member and as wide as the box;
- the older class row `work/tier/real-margin-dependency-widening`: Newell normals, `dihedral_wedge`, `arc_diameter_clearance` reading `[−3e-4, 1.7e-3]` on a true 0.73 mm, and a derived placement that normalises a straddling sum into an invalid margin;
- the tour's margins measured in round 5 (definite at members, enclosure ~100× wider). Those are not cancellations; they are non-linear dependency.

**B. A free choice computed from moving values.** The side reader's ray rides the body it reads. I argue in §3 that this is A again.

**C. Implicit quantities**, found by iteration and opaque at `Sym`: a foot's parameter, polished roots, SSI points. No expression exists, so no reading of one can help. This is E12's named frontier (parameter-dependent existence certificates).

**D. Not over-wide support at all.** These are also on the list but need their own fixes:
- the zero-width escalations of the nominal-point row (a divisor whose enclosure holds 0 at a point; ties against a band of the smallest positive number; a `Zero` a gate refuses);
- the winding vector that is ~1e-12 long at every member (a degenerate pose, DESIGN `[simple.conditioned]`);
- the period tie carried as a hull of two branches (a decision carried as a value);
- the foot reader asking the tier before the clearance that answers (waste);
- the tour's 301 refused leaves (correct: `assert_bound` really crosses inside each).

So "the same parameter enters twice" covers A and, at one remove, B. It does not cover C or D.

### 2. Why A's answer belongs in the value and not at the decision (likely)

Every mechanism built or proposed so far reads at the decision: the identity tier, the point refuter (PR 7712), the form reading (PR 7852), the centred reading (M17). The evidence says the loss happens earlier, in values that constructions consume:
- PR 7724's roots are values, not margins. Its review found a held spelling 5.6× wider "which no reading at the decision would have caught".
- About 35,000 of the tour drive's undecided asks are invalid margins: an upstream divisor's enclosure reaches 0 although it is 1.9e-4 at every member. They never reach any decision-side reading.
- The derived placement's Newell sum is invalid before the tier is asked, and the tier proves that residual zero.

A value channel that carries first-order dependence removes all of these where they arise:
- `b ≡ 0` is exactly 0 to first order, so `√disc − b` stays away from 0 and the margin is valid.
- The cap height cancels exactly.
- `s/s` in the radius gap is 1 + O(ρ²), so the shipped spelling no longer costs `(1+ρ)/(1−ρ)` at the box scalar.

That is the sense of your "better way to do the information flow". Today the dependence survives only in the node, and only the identity test is entitled to read it.

**What E12's rejection missed** (sure on the text; likely on the substance). The rejected bullet argues an O(w²) ceiling ~√ε *for identities*. That is true, and the tier now proves identities. It then adds "plain intervals suffice for the real margins". That was measured false on 2026-09-04 (the row above), and PR 7852 already proposes striking it. That row also notes the √ε argument "does not obviously carry" to real margins, and no one has weighed it since. Provenance: agent-written in the E12 draft from your M10 exit conversation, and approved on #1712 with no comment of yours on it.

**Not DUAL-DESIGN DL1** (likely). An affine form is not a derivative. Each operation returns a rigorous enclosure, with coefficients rounded outward and the non-linear part bounded by the remainder (affine arithmetic; Taylor models of order 1). No mean-value theorem is used. So a straddling `select` or a kink just takes the hull of its arms and stays sound. Those were the two objections that sank the centred reading. "A Dual never certifies" is untouched.

**E12's division of labour, re-cut.** The tier proves identities. The first-order value channel encloses real margins. The normal form is a second enclosure where the value channel leaves no sign. Bisection by the driver handles what is left at O(w²). Each has one job.

### 3. The side reader under this answer (likely, pending M-c)

The ray's aim rides the body, so every reading subtracts two copies of one moving height. That is A. With first-order values those copies cancel, and the readings come out at the members' real spread. A riding ray even keeps its relation to the face, staying a step inside it at every member. A fixed ray varies genuinely against the moving body: a wall's ray 0.19 under an edge that moves 0.25 stops reading, correctly, and the riding ray need not stop there. The fixed ray is the better choice only under naive intervals.

Building the place door would also create a value-to-place projection, which you held back on PR 7155 ("no obvious way to convert to f64 and back in a way that's valid"), for a case the general answer reaches. The one open point is the winding: a sum of `atan2` terms each moving with p. Its total is constant, so first-order terms cancel in the sum, but the remainder is unmeasured.

### 4. What no recommended mechanism reaches (sure)

- Implicit quantities (C): the foot's gap is read at a fixed seed parameter. The frontier's interval Newton over the box would produce `t(p) ≈ t₀ + t′·(p − p₀) + remainder` with `t′ = −F_p/F_t`, which is an affine form. So the frontier is where the first-order channel would get its next values from.
- Hulls of branches, and frozen ring nodes.
- Real crossings: refuse or bisect, as E6 says.

### 5. The alternatives, as final states

- **(i) Recommended: `Sym<Affine>` box scalar + PR 7852's rule + no place door + no new re-spellings.**
  - One mechanism per job, no per-site discipline.
  - Cost: a new scalar implementing `Real`, with rigorous linearisation of every elementary function. Remainders are lumped per operation, so the dimension is fixed at the box's parameter count and D9 holds.
  - Plain `Interval` stays naive and is not the box lane.
  - Reversible: the scalar is one type argument at the driver.
- **(ii) Decision-side only: PR 7852 + PR 7835 + re-spellings as found** (today's course).
  - Every new body adds sites.
  - Invalid upstream values stay out of reach.
  - Twice-read values are a review burden forever (25 known, more unswept).
- **(iii) Nothing general; E12 stands.** The tour's first drive does not move under any reading (its limits are real geometry). But the corpus (190 leaves), the tilted cut and the side reader do move, and the 35,000 invalid asks are leaf time.

**Confidence.** The four-way premise: likely. Value-side over decision-side: likely. That (i) pays on documents: unsure until M-a/M-b. 7835 not built: likely, decided by M-c. 7852 yes with 2(a): likely.

### 6. The measurement that decides (a probe lane can run it, no new scalar needed)

Evaluate each decision's existing node in first-order affine arithmetic over the leaf's brackets. It is the sibling of `sym/point.rs`: parameters are affine symbols, clamps follow their recorded `select`, and opaque values and hulls are taken as their value-channel enclosures. Read it beside today's value and the form reading.
- **M-a**: PR 7852's populations (the tilted cut, the 312 corpus drives, the tour's four drives). Leaves and mass certified under (value ∩ form) against (value ∩ form ∩ affine), each new leaf rebuilt at `f64` at corners and interior points.
  - Affine adds little beyond the form: stop at PR 7852 and do not build the scalar.
  - Affine adds substantially: build it.
- **M-b**: the 35,000 invalid asks. How many have a valid affine reading of their divisor.
- **M-c**: the side reader's bodies (the slab, the tilted bricks, the tilted cut), with today's riding ray under the affine reading against PR 7848's fixed ray. Widths reached; wrong sides on 100 members.
  - The riding ray reaches the fixed ray's widths: close PR 7835.
  - It falls short only at the winding: that sum is the case left, and the place door comes back as a narrow choice.

## For the orchestrator

- **Not read:** the designers' rounds on `boxfinish/briefs` (`fork-definite-margin/`, `fork-side-reading/`), draft PR 7848, and the M-reports themselves. I used the log's adjudications of M14–M19. `the-census-between-carried-members-at-plain-interval-reads-undecided-for-copies-apart` is not on `origin/boxfinish/orchestrator`; my assumption is that it is A at plain `Interval`, which has no node, so it is reached only if plain `Interval` stays a certifying lane.
- **Assumed, not checked:**
  - that `Sym<T>` is generic enough to take an `Affine` value channel;
  - that the node records clamps as `select`, so an affine graph reading follows PR 7724's branches. PR 7724's table says the clamps are recorded.
  - M17's tightened centred reading (23,144 of 37,278 tour asks decided, none differing at members) is the best existing proxy for first-order yield at decisions. It says nothing about upstream invalid values; M-b does.
- **A brief correction:** the nominal-point escalation row and two of the "three values" are class D, not instances of the general issue. The foot row's unit (reorder) is waste, not dependency, and should go on regardless.
- **Noticed, unfiled:**
  - At `Interval`, `from_computed` is `from_f64`. A polished value used at a box scalar outside the admitting doors is therefore a point. The gate's owed-sites list covers it (`scripts/gates/from-computed-sites.sh`), but `on_carrier.rs:625` seeds the foot's gap at a fixed `mid_param`, which is why that gap reads `[0, 1e-2]` where members are ~0. That is C, not A.
- **Text to change if (i) is taken:** E12's affine bullet (rewritten: rejected for identities, adopted for real margins), E12's "everything else decides numerically" (PR 7852's sentence already), and DESIGN `[scalars]`' instantiation list. DL1 needs no change; say so to Ev explicitly. Never ratified by Ev in Ev's own words: the affine rejection (agent-written in `5b17b062e6`; no Ev comment on #1712 mentions it).
