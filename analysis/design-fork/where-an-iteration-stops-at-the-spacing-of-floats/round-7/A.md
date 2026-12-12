## For Ev

**Decision (likely).** Some loops cannot improve past the spacing of adjacent floats. Each stops on its own progress, holds no number that stands for rounding, and its refusal names the stop that ended it. The rule goes into "Float rounding" as one sentence pair with no further clause: the rest is already bound by ratified text. The march's change lands together with the re-posing of its door, and the other loops land at once.

**Terms.**
- *Spacing*: the gap between adjacent floats at a coordinate, 1.1e-13 m between 512 and 1024 m.
- *Box*: the session box, coordinates within 1000 m.
- *Floor*: the least admitted ε, 2e-13 m at K = 10.
- *Band*: within ε is the same point, past K·ε is definitely apart, and between is undecided. A refusal's *arm* is which of these its reading fell in.
- *March*: the untrusted `f64` intersection tracer. Newton *settles* each *state*, and the *residual* is how far off the state stays.
- *Limb 1 / limb 2*: the certificate's foot projection, and its hull bound.
- *Stall*: two rounds in a row that do not improve, the crate's `descent` rule.
- *Re-posing*: reading a piece about a point of its own, by exact subtraction.

**The loops.**
- **March.** Newton keeps its best state and stops at 1% of ε, on a stall, or at its cap. A state is *kept* (the march goes on from it) when its residual is within ε.
- A state not kept refuses with its residual, on its band arm: undecided up to K·ε, sign-certain past it.
- A caller that reads a failed settle as "outside" or "no curve here" reads only a sign-certain miss that way.
- Deleted: the predicted noise (`SSI_*_NOISE_ULPS`), `SSI_SETTLE_MAX`, `SettlingUnresolvable` and its scale endings.
- **Limb 2** stops on its existing stall and work stops, and its story names which one fired. Deleted: `round_floored`, the factors 16, 16 and 64, and "split the edge into shorter edges". That advice is measured false: the far half of an edge keeps the whole edge's bound.
- **Limb 1's foot and the curve projector** stop on their own progress instead of an absolute 1e-13 m, which is under one spacing past 512 m.
- **The certificate's refinement loop and its one-arc tube** stop on the stall rule. Today they run to their caps, 8 to 10 s, while reporting "Stalled".

**The sentence for "Float rounding"** (binding text, your call):
> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

Two clauses were proposed after "names the stop", and ratified text already binds each:
- **An arm clause** ("stands on the arm the band gives what it stopped at").
- DESIGN says "K's headroom absorbs f64 rounding by the run's admission rule", so a stall caused by rounding lies in the band.
- `[tolerance.recourse]` (iv) defines "definite" as "the reading certainly lies on a refused side".
- Together these already make today's sign-certain `StepRefinementFailed` on such a stall a mislabel.
- **A cause clause** ("claims a cause only where an enclosure or an exact comparison shows one").
- `[simple.conditioned]` ("nothing … estimates float rounding") forbids limb 2's story, which is chosen by comparing a width against 64·extent·2⁻⁵².
- `[tolerance.recourse]` ("No refusal names a lever the decision does not") forbids its "split the edge".
- The second sentence above already admits the one exact comparison, `SweepFloor`.
- I found no refusal in today's tree that either clause forbids and existing text allows. A clause would be a second statement of the same rule.

**The question beneath.** A body in the box at an admitted ε may refuse only because of where it sits. Is that the kernel's to fix or the user's to move? The answer is already ratified: the kernel's.
- `[simple.conditioned]`, your PR 6329: "a formula or stored form that loses digits is re-posed or re-minted".
- Your answer on PR 8299: "with re-posing is good".
- Measured: a far piece read in world coordinates stalls at 0.5 to 4.4 floors, and read about its own point at under 0.003.
- Size is not a cause: a 100 to 1000 m partner with the piece at the origin stays under ε.

**The order, which your PR 8299 answer likely decides.** That answer pairs a rounding figure with its site's re-posing. So the march's stop lands with its door's re-posing, as one unit. Without that, this ships meanwhile (a 1 m spline wall against a plane, release build):
- **Gains:**
- certifies at every placement at 6e-13 and above, where today it refuses from 300 or 520 m;
- certifies to 300 m at 4e-13, and to 100 m at the floor.
- **Losses:**
- seven rows near the floor lose today's instant "move the geometry nearer the origin";
- four of those now refuse undecided after 8 to 10 s.

Limb 2, the projectors, the refinement loop and the tube ladder refuse nothing that certifies today, so they land now.

**Confidence.**
- The loops: likely.
- That ratified text binds both clauses: likely.
- The order following from PR 8299: likely; yours to confirm.

## For the orchestrator

**What moved.**
- **The clause.** Checked on `origin/main`: DESIGN's "K's headroom absorbs f64 rounding by the run's admission rule", `[tolerance.recourse]` (iv)'s definition of "definite" and its lever sentence, and `[simple.conditioned]`'s "nothing charges, pads or estimates". Both arguments hold.
- The arm is bound more firmly by (iv)'s definition than by `[verdicts]` alone.
- The cause clause would have caught limb 2's story, contrary to one report. Its 64·extent·2⁻⁵² comparison is an estimate, not an enclosure. But `[simple.conditioned]` already forbids that story, so the clause is still redundant.
- Hence no clause.
- **Scale.** My round-6 "re-minting owed for the 400 m partner" misread a 0.36-floor stall as a refusal. It is under ε and is kept. Dropped.
- **Order.** Moved to "one unit" on PR 8299's pairing.

**Relied on, not checked by me.**
- The placement table, the share A/B and the enclosure widths: another report's runs at `4e91ffa08a`.
- The re-posing stall under 0.003 floors and the partner radii: `11fcb8a706`.
- Ev's PR 6329 and 8299 comments: the other report read them; I have the brief's quotations and the `[ev]` commit `31576a6c6e`.

**Ran nothing this round.** No worktree, nothing running.
