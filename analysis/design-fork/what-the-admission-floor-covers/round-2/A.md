## For Ev

**Recommendation.**
- **The floor.** Restate it as 32 unit roundoffs of the box's diagonal. That is 32·u·D ≈ 1.2e-11 m, with D = 2√3 km ≈ 3,464 m. The least admitted ε at K = 10 rises from 2.0e-13 m to 1.37e-12 m.
- **What the 32 counts.** It is not a count of operations. It is the length the run promises a well-posed reading's f64 value stays within, measured in unit roundoffs of the diagonal (u = 2⁻⁵³). Below, "posed" means a reading of the form defined in the first proposed sentence.
- **How a reading shows it is inside the promise.** By its form, plus a test. The test evaluates the same formula in interval arithmetic on inputs a diagonal apart and checks that the f64 value is within the floor of both ends of the enclosure.
- **Lengths past the run's reach.** Where the session box is already checked against a piece, also check every length its carrier stores against the rounding reach. Refuse past it unless the surface is held about a point of the piece it serves.
- **Every decision reads bare**: no charge, no branch, no second arithmetic. A site keeps main's charge until this lands.

Confidence: likely on the whole; sure that the length must be the diagonal.

Terms:
- **Headroom** (K−1)·ε is the zone between "same point" (within ε) and "definitely apart" (beyond Kε). A run is admitted only where the headroom is at least the floor.
- **Rounding reach** is headroom ÷ (32·u): the longest length whose rounding still fits.
- **Interval arithmetic** carries a guaranteed enclosure of the exact value; the kernel's `Interval` scalar.

**What changed since the first round, and why.**
1. **16 to 32.** I had sized 16 against hand counts of about 14 roundings at the diagonal. That argument does not survive measurement. I enclosed the sphere-torus gap reading on 300 opposite-corner poses:
 - With exact directed rounding, the f64 value can be up to 9.5·u·D off.
 - With the kernel's own `Interval` style (round to nearest, then one step outward), the bound is 16.6·u·D. That instrument is what a test in the tree would use, and it already passes 16.
 - Two review samples land near 16 as well: 5.9 ulp of R, i.e. 11.8·u·R, for a pole against a sphere arc's circle.

 A promise with no room is how the wrong answer was found, and lengths under 1e-12 m have no use. I would still not pick 23 just to keep a test at exactly ε = 1e-12. That test row should run at the least admitted ε instead; had it done so, today's wrong answer would have shown.
2. **The test.** An enclosure of the very formula the site runs beats my "hand count plus a sampled exact oracle". My own 40,000 samples peaked at 0.76 floors, while the reviewer's pose reached 1.3. Sampling finds typical errors, not the worst one.
3. **Where the reach is checked.** At the session-box doors, not at each constructor. Those doors already exist so that nothing is decided on a piece before the run has said it can decide there. A carrier can be built and never decided on; a section built mid-operation reaches the same doors.
4. **Main's charge.** I accept the correction: 16·u·size is about 3.5 floors at the diagonal, not 1.7. Main is not short at the sites checked.

**Premise and ratified text (sure).**
- The floor as written, "16 unit roundoffs of the box's edge (1 km)", covers about 4.6 roundings at the distance two in-box points can stand apart.
- The plainest reading, the distance between two points less a radius, already uses most of that.
- The constant is agent text. You approved it in passing ("i don't remember what the floor is", PR 6380). Your own words, "nicely conditioned, then treat values as reals", stand unchanged.
- The sentence "a run is admitted exactly where R is at least the box" came from an earlier fork and was never put to you; it becomes "the diagonal".

**The sentences for `crates/geom-core/README.md`, "Float rounding"** (they replace the admission bullet and add one bullet):

> - **The run's admission rule** (`Tolerance`). A *posed reading* is a straight run of sums, differences, products and square roots of lengths no longer than the session box's diagonal `D` (`2√3` times the box) and of pure numbers no larger than one, dividing by nothing that can vanish. The *admission floor* (`ADMISSION_FLOOR`, `32 · u · D`) is the farthest a posed reading's `f64` value is held to stand from its exact value. The *headroom* is `(K − 1)·ε`, the room between "the same point" (within ε) and "definitely apart" (beyond Kε). A run is admitted only where ε is at least ε_min(K), the larger of the admission floor over K's headroom and a coordinate's spacing at the box edge, `u · box`. A reading is inside the rule by its form; its family's test reads the same generic formula at `Interval` on inputs a diagonal apart and holds the `f64` value within the floor of both ends of the enclosure. A reading outside it is re-posed. This is the one statement about rounding, and no site charges it.
> - **Stored lengths.** The *rounding reach* `(K − 1)·ε / (32 · u)` is the longest length a posed reading carries within the headroom; a run is admitted exactly where it is at least `D`. Where the session box is asked of a piece, every length its carrier stores (a radius; a stored centre's or apex's distance from the box's centre) is asked against the reach. A carrier storing a longer one is refused typed as past the run's reach, unless it is held about a point of the piece it serves.

The "Re-posing" bullet's formula for the reach then reads this one, and the old formula, which gives "box" at the least ε, goes.

**What the reach check newly refuses.** At K = 10:
- the reach is about 2,500 km at ε = 1e-9, 2.5e6 km at 1e-6, and exactly D at the least ε;
- refused, for example: at 1 nm, a cone of 1 m radius with half-angle under about 4e-7 rad (its apex lies past the reach), or a sphere of radius above 2,500 km;
- refused at ε below about 4e-9: the known test body whose apex stands about 1e7 m away.

Main builds some of these today. They become a class of valid bodies newly refused, so they come to you counted before the check lands. Holding a surface about a point of its piece (a sphere as a point, a normal and a curvature) removes the refusal for the surfaces that get it. It can be added later without undoing anything. Confidence: likely.

**What follows.**
- **Main's ten charged sites:** no re-posing needed. Each charge goes once the floor and the reach check land, each with its interval test row. Sites that read a radius wait for the reach check.
- **The census's later units:** a deletion argues the formula's form and adds the test row; no hand count.
- **PRs 9005, 9006, 9008, 9015 and 9016:** nothing to redo. Their bare readings get test rows when the floor lands.
- 9006 works relative to unit vectors and 9016 is interval-certified, so neither is touched.

**A gap the new figures show, not decided here (unsure).** One review found a stored fillet end at r = 1,000 m standing 2.2ε off its own circle at ε = 1e-12, about 5.7·u·D. That is checked against ε, not against the headroom, and the rule says nothing there.
- At K = 10 the new least ε (3.6·u·D) would still leave that end 1.6ε off its circle.
- At large K, ε_min drops to one coordinate spacing.

So either that construction is badly posed (a point on a circle about an in-box centre should round by about 2·u·D), or the K-independent term of ε_min should be restated as a stored point's rounding at the diagonal. I lean to the first. It wants its own row.

## For the orchestrator

- **Where the other designer and I now stand, as far as I can tell.** Agreed:
- the diagonal as the length;
- 32 as the count, which I now take; they were unsure between 32 and 16;
- the interval test as what shows a site is inside;
- the reach check at the box doors, which I now take;
- every site bare; main's charge stays until this lands.

I add three things:
- (a) The test should hold the **f64 value against both ends of the enclosure**, not compare the half-width with the floor. The crate's padded `Interval` has a sphere-torus gap of about 14·u·D half-width and 28·u·D width; the f64-to-end distance is 16.6·u·D. Half-width comparison is not rigorous for the f64 value; full width would fail at 32.
- (b) Their "rigorous 18.9·u·D" is very likely padding: each step of the kernel's style rounds to nearest and then steps outward. True directed rounding gives a half-width of 7.1 and an f64 bound of 9.5 on my poses. The argument for 32 is then the instrument plus room, not "19 > 16".
- (c) The fillet gap above.
- **What I ran**, all in `/root/.local/share/cad-work/designer-floor-365001f8A/scratch/`:
- `ival.py`: interval evaluation in two rounding styles, exact directed and the crate's.
- `ival2.py`: the f64 value against the enclosure, 300 poses each. Sphere-torus: half-width 7.1 directed, 14.2 crate style. Bare distance: 2.4 directed, 4.1 crate style. f64 error bound: 9.5 directed, 16.6 crate style.
- These are my transcription of main's chain, not the crate. The crate's padding rule ("≤ 1 ulp per arithmetic op", outward from nearest) I read in `crates/geom-core/src/interval.rs`.
- Nothing is running; no worktree; no cargo.
- **The three new figures** are reviewers' figures and unchecked. The cone sine's lever past the box is out-of-box geometry, which the box already refuses, so it is consistent with the rule.
- **Owed before the reach check lands:**
- a count of the bodies it newly refuses, for Ev;
- which box doors hold a `Tol` (the other designer did not check either);
- a guard for `SHORT_CHAIN_ULPS` / the new constant (none exists today; the other designer's finding).
- **CI:** the 1e-12 row becomes inadmissible and should run at `EPS_MIN`. About 30 test files read `EPS_MIN` and some will move. PR 9001's proposed double-double floor "16·u²·box" should follow the diagonal too.
- **Files to keep:** the scripts above are the only ones I made; nothing went to a shared scratchpad.
