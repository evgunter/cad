## For Ev

**Decision (likely).** Every loop that the spacing of floats can stop stops on its own progress, and its refusal stands on the arm the band gives the value it stopped at. "Float rounding" (`crates/geom-core/README.md`) gains two sentences, with the arm clause and no cause clause. The march's change lands together with the re-posing of its door. That order follows from your PR 8299 answer, so you are only asked to confirm it.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m.
- *The floor*: the least ε a run is admitted at, 2e-13 m at K = 10.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided. A refusal's *arm* is which of these its value fell in.
- *March*: the untrusted `f64` tracer of an intersection curve.
- Newton *settles* each state onto both surfaces.
- A state's *residual* is how far off it remains.
- A state is *kept* when the march goes on from it.
- *Certificate*: the `Interval` proof that runs after the march.
- *Limb 1* projects sample points onto a face (the *foot*).
- *Limb 2* halves spans until its bound clears the band.
- *Stall*: two rounds in a row that do not improve.
- *Re-posing*: reading a piece about a point of its own, by exact subtraction, instead of in far world coordinates.

**The state.**
1. **March settle.**
 - Newton keeps its lowest-residual state and stops at 1% of ε, on a stall, or at its cap of 8.
 - The state is kept when its residual is within ε.
 - Deleted: the predicted noise counts (2 or 8 spacings), `SSI_SETTLE_MAX`, the refusal before marching, `SettlingUnresolvable`, and the `DOMAIN_SCALE` and `PARTNER_SCALE` endings that only it reads.
2. **March refusal.**
 - A state not kept refuses with its residual on the band's arm: undecided up to K·ε, sign-certain past it.
 - Callers such as the slab bisection read only a sign-certain miss as "outside".
3. **Limb 2** stops on the stall and work stops it already has, and its story names which one fired.
 - Deleted: the "rounding" width, its 16× stop, the 16× and 64× story factors, and "split the edge into shorter edges". Splitting does not help: the far half of a 12 km edge keeps the whole edge's bound.
4. **The foot and curve projectors** stop on their own progress. Today they accept only within an absolute 1e-13 m, which is less than one spacing past 512 m.
5. **The certificate's refinement loop and its one-arc tube ladder** stop on the stall rule. Today they run to their caps, 8–10 s on far rows.
6. **The sentences:**
 > "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, on the arm the band gives what it stopped at. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

**Why the arm clause and not a cause clause.**
- **The arm clause binds something nothing ratified binds.** DESIGN `[verdicts]` says K's headroom absorbs `f64` rounding, but it governs verdict predicates, and a loop's refusal is not one.
- Example: today `StepRefinementFailed` stands on the sign-certain arm by a comment's fiat ("settling a coordinate scale cannot resolve refuses first"). Past a build it ends "kernel or file defect", which is false of a state that rounding stalled.
- The clause puts that refusal on the band. `[tolerance.recourse]` then gives its words: one story per decision, and loosening ε only as a last resort that says the refusal may be a kernel bug.
- **A cause clause forbids nothing that is not already forbidden.**
- Today's false stories, "split the edge" and "move nearer the origin", were each chosen by comparing a fitted factor or count against a width. That is estimating float rounding, which `[simple.conditioned]` forbids ("nothing charges, pads or estimates float rounding").
- An exact spacing comparison is already allowed by the second sentence.
- Any other cause falls under `[tolerance.recourse]`.

**The question underneath needs no new ruling.** A body inside the box that refuses at an admitted ε only because of where it sits is the kernel's to fix, not the user's to move.
- `[simple.conditioned]`, which you merged in PR 6329, says "a formula or stored form that loses digits is re-posed or re-minted". You kept that principle on PR 8299.
- Measured: read in world coordinates at 300–900 m, the worst state stalls at 0.5–4.4 floors. Read about a point of the piece, it stalls under 0.003 floors, and every subtraction was exact.
- What the kernel does not promise is that an admitted run certifies everywhere in the box. Admission promises safe verdicts, and I would not add more.

**The order, which your PR 8299 answer already decides.** Your answer there was that a charge which exists because a formula is ill-conditioned goes with that formula's re-posing.
- The march's noise counts exist only because its residual is read in world coordinates, so they leave in one unit with the re-posing of that door: the march's residual, the certificate's readings at that door, and the write-back to world coordinates.
- Landed that way, no in-box row trades today's instant refusal for an 8–10 s undecided one. Landing the stop first would cost seven rows at ε under about 4·10⁻¹³ m that today refuse instantly; four of them would take 8–10 s.
- Items 3, 4 and 5 refuse nothing that certifies today, and can land at once.

**Confidence.**
- The state: likely.
- The arm clause binding new ground: sure, on the text.
- The cause clause being redundant: likely.
- The order: likely.
- The re-posing outcome: likely. It is measured on the settle only; the certificate side is not built.

## For the orchestrator

**What moved.**
- **I withdraw my round-6 argument that `[verdicts]` already binds the arm.** On main, that text speaks to verdict predicates and formulas amplified by a vanishing quantity, not to a stopped loop's refusal. The `StepRefinementFailed` comment shows the arm is set by fiat today.
- **The other report's three-way argument against a cause clause holds** when checked on main:
- `[simple.conditioned]` has "nothing charges, pads or estimates float rounding";
- the second sentence covers exact comparisons;
- `[tolerance.recourse]` (i) and "The recourse follows from the decision and its verdict" bind the words.
- "Split the edge" did read an enclosure width, through factors, so the factor is what is forbidden, and it already is.
- **So the sentence keeps the arm clause alone.**
- **Scale is left out of Ev's text.** The other report measured partners of radius 100 to 1000 m with the piece at the origin stalling at 0.09–0.62 floors: under ε, so nothing refuses and nothing is owed. The re-minting argument for large partners is unmeasured and has no cost to cure.
- **The order: the other report's live choice is settled by the PR 8299 principle as the brief quotes it.** It must be the whole door's re-posing, including the certificate's readings, or the rows where the certificate refuses slowly (300 m at the floor; 520–900 m at 4e-13) remain.
- **The spacing at the state** stays out of the payload, per `[tolerance.recourse]`: it determines no recourse.

**Figures I rely on and did not check:**
- the re-posed stall under 0.003 floors, and the exact subtractions (`11fcb8a706`);
- the scale stalls;
- the placement table (`4e91ffa08a`);
- the "split the edge" measurements.

None are mine. I read only `docs/DESIGN.md` on `origin/main` this round.
