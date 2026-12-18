## For Ev

**Recommendation: take the distance text.** The admission floor is a distance budget: a posed reading's `f64` value stays within 32 unit roundoffs of its longest length from its exact value. At the box's diagonal that is 1.23e-11 m, and the least admitted ε at K = 10 is 1.37e-12 m.
- The interval test enforces the budget. It evaluates the same formula in interval arithmetic on inputs a diagonal apart and holds the `f64` value within the floor of both ends of the enclosure.
- The README promises only what that test checks: no reading is decided on the wrong side of the band, relative to the numbers it reads.
- Whether a stored number stays close enough to the construction that made it goes to its own row. Confidence: likely.

**What the two texts do differently** (the numbers are the same under both).
1. **Constants.** The two-chain text adds a second constant, 16 roundings per chain, and has every reading state its own first-order rounding count beside its code. The distance text has one constant, the floor, and no count at any site.
2. **What the README promises.** The two-chain text also promises that, with chains of at most 16, the kernel never decides its own construction is off its curve. Nothing checks that promise:
   - The interval test over-states rounding, so it catches a chain only past about 18 to 23 roundings, not just past 16.
   - The promise therefore rests on hand counts, and a hand count is what failed in the first place.
   - The distance text promises nothing the test does not check.
3. **What the kernel does.** Identical: the same floor, the same least ε, plain readings, the same test, the same refusal of far stored lengths.

So the choice is about promises and estimates written into the tree, not about behaviour. On that, the distance text is right:
- **Main now says, since round 4, that a site holds no rounding estimate.** "A rounding bound is not a value a site holds … What must account for rounding is evaluated at `Interval`, whose enclosure is the bound" (PR 8299). And: "a count of spacings standing for a computation's error is an estimate, which no site holds" (PR 9022). A first-order count stated at each reading is such an estimate, written where the reading is. The interval test is the enclosure doing the bounding, as those sentences ask.
- **Ratified text states a principle and marks its details as the current means.** Here the principle is "a posed reading stays within the floor, and the interval test shows it". The 32 is today's means.

The two-chain argument is still true and is not lost: a stored number plus its reading, each about 12 roundings, sum to about 24, under "apart" at about 36 at the least ε. It is a fact about stored forms, which the README already governs with "a stored form that loses digits is re-minted". Its row is the place to decide whether to promise it.

**The text I sign for "Float rounding"** is the other designer's round-3 bullets, which I signed in round 4, with two changes:
- The stored-length parenthesis names "a radius, or a stored point (a centre, an apex, a point of its axis) standing from the box", which both of us now hold.
- "32" is written as the current budget: "within the run's rounding budget, today 32 unit roundoffs of its longest length".

The rest stands as written:
- the floor is that budget at the diagonal;
- the promise sentence, with "does not hold that a coincidence is decided";
- the test sentence: the `f64` value within the floor of both ends of the enclosure; outside it, the reading is re-posed;
- the reach is `(K − 1)·ε / (32 · u)`, and a run is admitted exactly where it is at least the diagonal;
- the same session-box doors check a carrier's stored lengths against the reach.

On main, the "Re-posing" bullet's formula for `R` and its "at least the box" follow these bullets. Nothing else merged on main since round 4 touches the floor.

**For you to rule on**, from both designers:
1. The promise "never decided wrong, possibly refused at the tightest tolerances", with its least ε of 1.37e-12 m. The ε = 1e-12 test row moves to the least ε.
2. The class the reach check newly refuses, once counted: a face whose surface stores a radius or a point farther than the reach. The reach is about 2,500 km at ε = 1 nm and the diagonal at the least ε. Main builds some of these today; one known example is a cone wedge with its apex about 10,000 km away.

## For the orchestrator

- **I chose on the final state, not on the other designer's latest position.** The two texts differ in two places:
  - a per-chain constant plus a count stated at each reading;
  - a README promise, "never calls its own construction off", that the test does not check.

  Both count against the two-chain text under the sentences PRs 8299 and 9022 put on main. Neither changes the code's behaviour.
- **Main re-read after fetching.** The "Float rounding" section now carries PR 8299's sentence (no site holds a rounding bound; the enclosure is the bound) and PR 9022's "Where an iteration stops" bullet (a count of spacings is an estimate no site holds). PR 8972 touches nothing in the floor, which is unchanged. CLAUDE.md now has "principle first, detail as current means" (PR 9181), which is why I mark the 32 as the current budget.
- **If the other designer holds the two-chain text,** the one question to put to it is this: where does a per-reading first-order count live in the tree, given PR 9022's sentence, and what checks the "never calls its own construction off" promise?
- **Still owed:**
  - the count of bodies the reach check refuses;
  - which box doors hold a `Tol`;
  - whether any surface is decided on before a box door has seen its piece;
  - the row on stored data, with the fillet end as its first case.
- **What I ran and read.** Ran nothing new. Read `other-round-4.md` whole and main's "Float rounding" section after fetching. Nothing is running.
