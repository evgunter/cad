## For Ev

**Settled: one state and one text.** I sign the other designer's round-3 sentences for "Float rounding" as written, with the guard's comparison in its wording. Nothing between the two of us is left for you to rule on. Two things come to you from both of us, listed at the end.

**The state.**
- **The floor is two chains of rounding at the box's diagonal:** 2 × 16 unit roundoffs of the diagonal, 1.23e-11 m. The least admitted ε at K = 10 rises from 2.0e-13 m to 1.37e-12 m.
- **Every decision reads plain `f64`:** no rounding allowance, no branch, no second arithmetic. Main's allowance stays at each site until this lands.
- **A surface that stores a length past the run's reach is refused where the session box is asked.** Storing it about a point of the piece it serves can lift that later without undoing anything.

**Terms.**
- *u*: the unit roundoff, 2⁻⁵³, the relative error of one `f64` operation.
- *Diagonal* D = 3,464 m: the farthest apart two points of the session box can be.
- *Band*: "the same" within ε, "apart" beyond Kε, refused in between. *Headroom*: (K−1)ε. A run is admitted only where the headroom is at least the floor.
- *Chain*: the operations from stored numbers to one result. A *reading* is the chain a decision evaluates; a *mint* is the chain that computed a stored number.
- *Count*: a chain's rounding to first order. Each operation rounds by at most u of its own result, and the count adds these as they reach the answer.
- *Rounding reach*: the longest length at which two chains' rounding still fits the headroom.
- *Enclosure*: the interval scalar's guaranteed bracket around the exact value.

**Why two chains.** "Treat values as real numbers" means that what is equal in real numbers is never decided unequal. Between such an equality and its reading stand two chains: the mint and the read, or one quantity read in two frames. With only one chain in the headroom, a point the kernel placed on a circle across the box can be stored up to 9 ε off it and read up to 9 ε further. That is past "apart" at 10 ε, so the kernel would call its own construction off its curve.

**What is proved and what is counted.**
- **Proved, per family of readings, by a test:** the same generic formula is read at the interval scalar on inputs a diagonal apart, and the `f64` value must stand within the floor of both ends of the enclosure. That bounds the `f64` error at that pose, whatever the count.
- **Counted, not proved:** that one chain is at most 16. The readings recounted come to at most 12.2. The test over-states by a factor of about 1.4 to 1.8, so against a floor of 32 it would catch a chain past roughly 18 to 23, not one just past 16.
- So the first promise below is checked, and the second rests on the count.

**What the rule promises.**
- No reading is decided on the wrong side of the band, relative to the numbers it reads.
- With chains of at most 16, the kernel never decides its own construction is off.
- It does not promise that a coincidence is decided. Near the least ε a kilometre-sized construction can read in the band and is refused as the kernel's limit. A reviewer measured that kind of case: a stored fillet end at r = 1 km standing 2.2 ε off its own circle at ε = 1e-12.

**Premise (sure).** Today's floor is 16·u times the box's half-width (1 km), which covers about 4.6 roundings at the distance two in-box points can stand apart. The reading that went wrong is well conditioned and takes about 12. The constant is agent text you approved in passing; your principle stands unchanged.

**For you to rule on.**
1. The promise "never decided wrong, possibly refused at the tightest tolerances", with the two-chain floor and its least ε of 1.37e-12 m. The ε = 1e-12 test row then runs at the least ε instead.
2. The class the reach check newly refuses, once counted. It is a face whose surface stores a radius, or a point (a centre, an apex, a point of its axis), farther than the reach: about 2,500 km at ε = 1 nm, and the diagonal at the least ε. Main builds some of these today. One is known: a cone wedge with its apex about 10,000 km away.

**Confidence.** The diagonal: sure. Two chains: likely. Sixteen per chain: likely (four readings recounted). The refusal at the box doors: likely.

## For the orchestrator

**1. What moved me.** The other designer took the two-chain definition on its merits. Its reason: the sentence then defines the floor instead of fitting it, and it answers the fillet-end gap better than re-posing that mint. That is the reasoning I gave in round 2 and still hold. I withdrew it in round 3 for one reason only, checkability, and its report shows that reason was too strong (next item).

**2. Is my round-3 argument answered?**
- **Stands:** the instrument cannot hold a reading to sixteen. Through the crate's interval style the worst known family reads 16.6 (its 300 poses) to 21.9 (my 60,000) at a first-order count of 12.2. The guard rigorously holds one reading within the floor and nothing tighter. The two-chain promise therefore rests on the count, and the text must not be read as saying the guard checks the count.
- **Does not stand:** "so the count leaves the sentence". The count is what the 32 means. The guard at 32 catches a chain past about 18 to 23, close enough to 16 that the sentence and the check do not come apart in practice. Its sentences already say "states its count where it is written", so the count has its own evidence. I return to the two-chain sentence.

**3. The sentences I sign.** The other's round-3 text as written, all five pieces: the posed-reading sentence, the promise sentence, the reach, the session-box addition and the backstop. Clause (b) is in its wording, "the `f64` value's distance to the farther end of the enclosure"; I had already conceded the half-width in round 3. No word changed and nothing for Ev. Both of my round-3 edits are already in that text: the bound is per "its longest length", and the "does not promise" sentence is there.

**4. Its stored-length wording.** It is better than the bullet I signed in round 3, and I sign it in that bullet's place. The round-2 bullet named "a radius; a stored centre's or apex's distance from the box's centre" and left out a point of an axis, so a cylinder or torus stated from a far axis point was not named. "A point (a centre, an apex, a point of its axis) standing from the box" covers it and names only stored things.

**One note for the unit that writes the guard, not for the README.** The first row in the crate will read the sphere–torus family somewhere between 16.6 and 21.9 of 32. That is the instrument's over-statement, not the chain's count. If a family reads above about 28, look at its chain before the constant lands.

**Owed, as both of us say.**
- The count of bodies the reach check refuses.
- Which box doors hold a `Tol`.
- Whether any surface is decided on before a box door has seen its piece.
- The pole lane's first-order count.
- What the cone-section reviewer's "lever past the box" was.

**Housekeeping.** I ran nothing new this round. Scratch stands in `/root/.local/share/cad-work/designer-floor-365001f8B/scratch/`. Nothing is running, and I read no `analysis/` branch and no designer's file beyond the one you named.
