## For Ev

**We now agree on the final state; only one detail of a test's wording still differs.** Both designers recommend the following.

- **The floor is two readings' worth of rounding at the box's diagonal.** That is 2 × 16 unit roundoffs of the diagonal, 1.23e-11 m. The least admitted tolerance at K = 10 rises from 2.0e-13 m to 1.37e-12 m. Confidence: likely.
- **Why two:** a stored number was itself computed by a chain of operations, and a decision reads it by another. That is why the floor holds two chains and not one, rather than one chain plus spare room.
- **Every decision reads plain f64:** no rounding allowance, no branch, no second arithmetic.
- **A surface that stores a length past the run's reach** is refused where the session box is asked. The other way out is to store it about a point of the piece it serves.
- **Main's rounding allowance stays at each site until this lands.**

**Terms.**
- **u** is the unit roundoff, 2⁻⁵³: the relative error of one f64 operation.
- **Diagonal** D = 2√3 km ≈ 3,464 m: the farthest apart two points of the session box can be (every coordinate within ±1 km).
- **Headroom** (K−1)ε is the zone between "the same" (within ε) and "apart" (beyond Kε). A run is admitted only where the headroom is at least the floor.
- **Chain**: the operations from stored numbers to one result.
- A **reading** is the chain a decision evaluates.
- A **mint** is the chain that computed a stored number.
- **Count**: a chain's rounding to first order. Each operation rounds by at most u of its own result, and the count adds these up as they reach the answer.
- **Rounding reach**: the longest length at which two chains' rounding still fits the headroom.

**Why two chains (likely).** "Treat values as real numbers", in your words, means that what is equal in real numbers is never decided unequal. Between such an equality and its reading stand two chains: the mint and the read, or one quantity read in two frames.

Example at a one-chain floor, least ε 6.8e-13 m:
- a point the kernel placed on a circle across the box can be stored up to 9ε off it;
- it can then be read up to 9ε further;
- that is 18ε, past "apart" at 10ε, so the kernel calls its own construction off its curve.

With two chains in the headroom, the worst case is "same" or "refused", never "apart". Two siblings minted from one parent are three chains apart; the existing discipline already applies there (mint one from the other).

**What the rule promises.** No reading is decided on the wrong side of the band. It does not promise that a true coincidence is decided. Near the least ε, a coincidence the kernel built can fall in the band and be refused as the kernel's limit. Reviewers measured one such case, though a different one: a stored fillet end at r = 1 km standing 2.2ε off its own circle at ε = 1e-12. That ε is now below the least, but it shows the kind of case. **For you to see:** the honest promise is "never wrong, sometimes refused at the tightest tolerances". It is not "always decided".

**Premise (sure).**
- Today's floor is 16·u times the box's half-width (1 km). That covers about 4.6 roundings at the distance two in-box points can stand apart.
- The demonstrated wrong answer came from a sphere–torus gap. That reading is well conditioned and takes about 12 roundings at that distance.
- The constant is agent text that you approved in passing. Your principle stands unchanged.

**The sentences for `crates/geom-core/README.md`, "Float rounding".** Both of us would sign these, except clause (b), where our wordings differ (see after the sentences). They replace the admission bullet's first sentences:

> A reading is *posed* where every length in it (a difference of two points, a stored radius or distance, a lever) is at most the run's rounding reach; where nothing in it divides by, or cancels into, a quantity that can vanish; and where to first order it rounds by at most `CHAIN_ROUNDINGS` (16) unit roundoffs of its longest length, each operation rounding by at most one unit roundoff of its own result. A stored datum is minted by one posed chain and read by another, and one quantity may be read in two frames, so what is equal in real numbers is read within two chains' rounding. The *admission floor* is that rounding at the session box's diagonal, the farthest two in-box points stand apart: `2 · CHAIN_ROUNDINGS · u · 2√3 · box`.

After the ε_min sentence:

> The rule promises that no posed reading is decided on the wrong side of the band. It does not promise that a coincidence is decided: where ε is under one chain's rounding at the geometry's own size, a coincidence can read in the band, and is refused as the kernel's limit.

For the reach, replacing "a run is admitted exactly where `R` is at least the box":

> `R = (K − 1)·ε / (2 · CHAIN_ROUNDINGS · u)`, the longest length at which two posed chains' rounding fits the headroom; a run is admitted exactly where `R` is at least the box's diagonal.

Added to the session-box bullet (my wording; it names what is stored rather than "an axis stands from the box", which no stored number is):

> The same doors ask the reach of the region's carrier: one that stores a radius, or a point (a centre, an apex, a point of its axis) standing from the box, farther than the run's rounding reach is refused as a limit, unless its stored form holds it about a point of the piece it serves.

Added to the backstop (clause (b), the only wording in dispute):

> A posed reading states its count where it is written, and its guard reads the same generic formula at `Interval` on inputs a diagonal apart and holds (b) within the floor.

- **The other designer's (b):** "the enclosure's half-width".
- **My (b):** "the `f64` value's distance to the farther end of the enclosure".

Why I prefer mine:
- Both the exact value and the f64 value lie inside the enclosure.
- So the distance from the f64 value to its farther end bounds the f64 error at that pose. The half-width does not: the f64 value can sit near one end.
- Measured on the sphere–torus gap in the kernel's interval style: 16.6 units against a half-width of 14.2, against a floor of 32. Either passes; mine says what it means.
- This is test code, and I would sign the other's if Ev prefers it. It needs no ruling.

**What the reach check newly refuses (for your ruling, with a count still owed).** A face whose surface stores a radius, or a point, farther than the reach:
- about 2,500 km at ε = 1 nm;
- about 2.5 km at 1e-12;
- the diagonal at the least ε.

Example: at 1 nm, a cone of 1 m radius with a half-angle under 4e-7 rad. Main builds such bodies today where margins are clear; one test body (a cone wedge with its apex about 10,000 km away) is known. A reviewer also reports a cone's section giving wrong decided answers with levers past the box, on main and head alike; this check closes that if the lever is the slant to a far apex. Storing the surface about a point of its piece can lift the refusal later without undoing anything.

**What follows.**
- **Main's ten sites:** their allowances go once the floor and the reach check land. Sites whose count carries a radius go after the reach check.
- **Later re-posing units:** each argues its reading's form and count, and adds the guard row.
- **PRs 9005, 9006, 9008, 9015, 9016:** nothing to redo; their plain readings take guard rows.
- **The tightest test row** (1e-12) runs at the least admitted ε instead.

**Ev to rule on:**
1. The promise "never decided wrong, possibly refused at the tightest tolerances", together with the two-chain floor and its least ε of 1.37e-12 m.
2. The class the reach check newly refuses, once counted.

Confidence:
- the diagonal: sure;
- 16 per chain: likely (four readings recounted by the other designer, at most 12.2);
- two chains: likely;
- the refusal at the box doors: likely.

## For the orchestrator

**What moved me.** The two-chain argument replaces my "32 for the instrument plus room". It gives the same number for a stated reason, so the sentence defines the floor instead of fitting it. My argument is answered and I withdraw it. Its consequence that a coincidence may be refused near the least ε is honest, and it answers the fillet-end gap I raised in round 2 better than my lean (re-posing the mint): that mint may still be worth a look, but nothing in the rule waits on it.

**The refusal's home.** In round 1 I meant the carrier's constructor. In round 2 I moved to the doors where its region comes to exist (the session-box doors). The two of us agree on the box doors now.

**Remaining differences:**
- the guard's comparison, clause (b): wording, test-level, not for Ev;
- my rewording of "axis stands from the box" to "a point of its axis". The other may sign it; I have not asked.

**Owed, as both of us say:**
- a count of the bodies the reach check refuses;
- whether the box doors hold a `Tol`;
- whether any reader decides on a surface minted mid-operation before a box door, in which case that door asks too;
- the pole lane's first-order count (its 5.9-ulp figure is a sample);
- what the cone-section reviewer's "lever past the box" was.

**What I ran and read.** Nothing new this round; my round-2 scripts stand in `/root/.local/share/cad-work/designer-floor-365001f8A/scratch/`. I read the other designer's round-2 report whole. Nothing is running.
