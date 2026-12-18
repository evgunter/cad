## For Ev

**Decision.** The admission floor is a distance budget: 32 unit roundoffs of the session box's diagonal, 1.23e-11 m, enforced by an interval test. I sign the other designer's round-4 sentences as written. The "two chains of sixteen" text is the worse final state, and I withdraw my return to it.

**Terms.**
- *u*: the unit roundoff, 2⁻⁵³, the relative error of one `f64` operation.
- *Diagonal* D = 3,464 m: the farthest apart two points of the session box can be.
- *Band*: "the same" within ε, "apart" beyond Kε, refused in between. *Headroom*: (K−1)ε. A run is admitted only where the headroom is at least the floor.
- *Reading*: the formula a decision evaluates. *Mint*: the computation that produced a stored number.
- *Enclosure*: the interval scalar's guaranteed bracket around the exact value.

**The state, the same under both texts.**
- The floor is 32·u·D. The least admitted ε at K = 10 rises from 2.0e-13 m to 1.37e-12 m.
- Every decision reads plain `f64`: no allowance, no branch, no second arithmetic. Main's allowance stays at a site until this lands.
- A test per family of readings reads the same generic formula at the interval scalar on inputs a diagonal apart, and holds the `f64` value within the floor of both ends of the enclosure.
- A surface that stores a length past the run's reach is refused where the session box is asked, or is held about a point of the piece it serves.

**What differs in the final state between the two texts.** Three things, and each goes the same way.
1. **A constant nothing reads.** The two-chain text adds a per-chain constant (16) that the code uses only doubled. No decision, test or door reads the 16 alone. The distance text has one constant.
2. **A number kept by hand beside every reading.** The two-chain text has each reading "state its count where it is written". That is a rounding estimate held next to each formula and kept in step by hand. The test cannot check it: on the worst reading known the test reads 16.6 to 21.9 where the count is 12.2. The distance text asks for no count.
3. **A promise the test does not check.** The two-chain text has the README promise that what is equal in real numbers is read within two chains' rounding, so that the kernel never calls its own construction off. That depends on every mint being a chain of at most 16, which nothing checks and one measurement strains: the stored fillet end sits about 20 u·r off its circle. The distance text promises what the test proves (no reading is decided on the wrong side of the band, against the numbers it reads) and says plainly what it does not promise.

**Why the distance text.**
- The README should promise what a check holds. The two-chain reasoning is true as far as measured, and it is why 32 has room rather than being a fit. It is an argument, and it belongs in the PR body and in the row on stored data, not as a constant and a duty at every reading.
- The sentences merged since round 4 settle it on the project's own terms. "Float rounding" now says "a rounding bound is not a value a site holds" and "what must account for rounding is evaluated at `Interval`, whose enclosure is the bound". It also says "a count of spacings standing for a computation's error is an estimate, which no site holds". A stated count per reading is that estimate. The interval test is that enclosure.

**The sentences** (the other designer's round 4, signed as written):

> - **The run's admission rule** (`Tolerance`). A *posed reading* is a straight run of sums, differences, products and square roots of lengths and of pure numbers no larger than one, dividing by nothing that can vanish. Its `f64` value is held to stand within 32 unit roundoffs of its longest length from its exact value. The *admission floor* (`ADMISSION_FLOOR`, `32 · u · D`) is that distance at the session box's diagonal `D` (`2√3` times the box), the farthest two in-box points stand apart. The *headroom* is `(K − 1)·ε`, the room between "the same point" (within ε) and "definitely apart" (beyond Kε). A run is admitted only where ε is at least ε_min(K), the larger of the admission floor over K's headroom and a coordinate's spacing at the box edge, `u · box`. The rule holds a reading against the numbers it reads: no posed reading is decided on the wrong side of the band. It does not hold that a coincidence is decided: where ε is under a reading's rounding at the geometry's own size, a coincidence can read in the band, and is refused. A reading is inside the rule by its form; its family's test reads the same generic formula at `Interval` on inputs a diagonal apart and holds the `f64` value within the floor of both ends of the enclosure. A reading outside it is re-posed. This is the one statement about rounding, and no site charges it.
> - **Stored lengths.** The *rounding reach* `(K − 1)·ε / (32 · u)` is the longest length a posed reading carries within the headroom; a run is admitted exactly where it is at least `D`. Where the session box is asked of a piece, every length its carrier stores (a radius; a stored point's distance from the box's centre, whether a centre, an apex or a point of an axis) is asked against the reach. A carrier storing a longer one is refused typed as past the run's reach, unless it is held about a point of the piece it serves.

**What comes to you.**
1. **The promise and its number:** "never decided wrong, possibly refused at the tightest tolerances", with the least ε at 1.37e-12 m. The ε = 1e-12 test row then runs at the least ε.
2. **The class the reach check newly refuses, counted before it lands:** a face whose surface stores a radius or a point farther than the reach (about 2,500 km at ε = 1 nm, the diagonal at the least ε). Main builds some of these today. One is known: a cone wedge with its apex about 10,000 km away.
3. **Not a ruling now, a row of its own:** what holds a stored number to the construction that made it. Today a mint plus its reading comes to about 24 u·D against "apart" at 36 at the least ε. The fillet end is its first case.

**Confidence.** The diagonal: sure. The distance text over the two-chain text: sure on the three differences, likely overall. That 32 leaves the test room on every family: likely (one family measured, 16.6 to 21.9 of 32).

## For the orchestrator

- **The choice is made on the final state, not on the other's position.** I sign its round-4 text whole, parenthesis included ("a point of an axis" closes a real hole, and "from the box's centre" is fine). If its round 5 returns to two chains, the three differences above are what it has to answer. I would not cross again.
- **My round-4 error.** I went back to the two-chain text because "the count is what the 32 means". That is a point about explanation, not about the code or the promise. On the state it loses on all three differences.
- **What the re-read changed.** Read on `origin/main` at `71ff35a37cf`.
  - The sentences from PR 8299 and "Where an iteration stops" decide the choice (quoted above). They do not change the state.
  - The admission bullet and the reach formula in "Re-posing" are unchanged on main: still `SHORT_CHAIN_ULPS · u · box` and "at least the box". The second signed bullet replaces that formula.
  - The new sentences on a crossing's root and on a stored frame touch nothing here.
- **CLAUDE.md's new rule** (principle first, a detail as its current means). The 32 and the test's comparison are the current means of "a posed reading's `f64` value stays within the floor". The PR that lands the text may mark them so. That is wording; I did not change the signed sentences, to avoid a third crossing.
- **Still owed, as before:** the count of newly refused bodies; which box doors hold a `Tol`; whether any surface is decided on before a box door sees its piece; the first guard row in the crate (if a family reads above about 28 of 32, look again before the constant lands); a name for the constant that says it is a distance budget.
- **Housekeeping.** Ran nothing new. This report is at `/root/.local/share/cad-work/designer-floor-365001f8B/round-5.md`. Nothing is running. I read only the file named and main's README.
