## For Ev

**Decision (likely).** Ratify the two "Float rounding" sentences with no clause after "names the stop that ended it". Write the rule about a stopped loop's arm once, as one added sentence in DESIGN `[tolerance.recourse]` (iv), which is where refusals' arms are defined. That added sentence changes ratified text, so it is your call.

**"Float rounding"** (`crates/geom-core/README.md`):
> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

**DESIGN `[tolerance.recourse]` (iv)**, added after "…whether the band, a number or a proof decided it, so a proved zero tells the story of its exact and in-band siblings.":
> "An approximation that stops short of its target is read at the value it stopped at, so its miss is definite only where that value lies on the refused side of the band."

**Terms.**
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided.
- *Arm*: which of those a refusal's reading fell in. *Definite* (sign-certain) means certainly on the refused side.
- *Spacing*: the gap between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m.
- *March*: the untrusted `f64` tracer of an intersection curve. Newton *settles* each state, and the *residual* is how far off a state stays.
- *Past a build*: a door that reads a finished or imported body. There, a definite miss ends "kernel or file defect".

**Why the rule goes in (iv), not in "Float rounding".**
- **Today's tree takes the same event three ways.** In `crates/geom-brep/src/ssi.rs`, `SsiError::end`:
- Five endings label an approximation that stopped short as definite with no margin: a step that will not settle, an end root that will not settle, a lost crossing, a march short of its fit, and fits that failed. They are `End::Unsized(Unsized::Fit, RefusedArm::SignCertain(None))`.
- The foot's ending says the opposite, "limb 1 was never decided, so no door may read it as a definite miss".
- Stalled refinement takes no arm at all.
- **The event is wider than float spacing.** Only two of those five endings are settles. A clause in "Float rounding" would fix two and leave three.
- **One place.** DESIGN's one-place table gives "a refusal's recourse" to `[tolerance.recourse]`, and (iv) is where "definite" is defined. An arm rule in "Float rounding" would be a second place.
- **Ratified text does not already say it** (likely). (iv) is headed "The rule binds a predicate's DEFINITE arms too", and its "a number decided it" lets an author call "it missed its own target" definite, as five endings do. The added sentence says what an approximation's reading is.
- **Why the band arm is the right one for a stall caused by rounding:** DESIGN `[verdicts]` says "K's headroom absorbs f64 rounding by the run's admission rule", so such a stall never reads past K·ε.
- **What changes in the code** (the same under every option): those five endings carry the value they stopped at and stand on its band arm. The slab bisection reads only a definite miss as "outside". Past a build, a stall no longer ends "kernel or file defect".

**The rest is agreed by all three reports and goes in with the code:**
- **March.** Newton keeps its best state and stops at 1% of ε, on a stall, or at its cap. A state is kept within ε. Deleted: the predicted rounding counts (2 or 8 spacings), `SSI_SETTLE_MAX`, the refusal before marching and its endings.
- **Limb 2** stops on its existing stall and work stops and says which fired. Its 16× floor, its 16× and 64× story factors and "split the edge into shorter edges" go.
- **The foot and curve projectors** stop on their own progress, not at an absolute 1e-13 m.
- **The certificate's refinement loop and its tube ladder** stop on the stall rule.
- **No cause clause.** `[simple.conditioned]` and `[tolerance.recourse]` already forbid every false story in the tree.
- **Order.** The march's stop lands with its door's re-posing, per your PR 8299 answer. The other loops land at once.

**The one line to rule on:**

*Is the arm of a loop that stopped short written once in `[tolerance.recourse]` (iv), for every approximation, or in "Float rounding", for loops that float spacing stops?*

- **(iv), recommended.** It covers all five endings and keeps one place.
- **"Float rounding".** It needs no change to ratified DESIGN text, but it covers only the two settles.
- Either way the code is the same for the march, and the "Float rounding" sentence above can be ratified without waiting.

**Confidence.**
- The facts about the endings: sure; checked on `origin/main`.
- That (iv) does not already bind it: likely.
- The added sentence's wording: your call.
- Applying it to the three endings that are not settles (fits, crossings, the march short of its fit): likely. Each needs its own value to read, which is implementation, not design.

## For the orchestrator

**Moved, partly; my round-8 argument is answered in its conclusion.**
- In round 8 I held the arm clause in "Float rounding", on the ground that nothing ratified binds a stopped loop's arm. That ground stands. I still read (iv) narrowly, from its heading.
- **What moved me:** the other report's survey, which I checked on `origin/main`:
- `ssi.rs` 1632, 1645, 1649, 1663 and 1685 are `Unsized::Fit` with `SignCertain(None)`;
- the foot's comment at 1711;
- `Stalled` goes to the last resort at 1589;
- DESIGN's one-place row for "A refusal's recourse" at `[tolerance.recourse]`.
- **Why that moves the location:** the event is "an approximation stopped short", wider than float spacing, and its home is (iv). So the general form goes there, and the "Float rounding" sentence carries no clause.

**Where I stand against the other two reports.**
- **Against the report keeping the clause in "Float rounding":** same reading of (iv), different home. The line above is the ruling.
- **Against the report holding no clause:** same sentence. It offers (iv) as a fallback for Ev to choose. I recommend writing it, since we both read (iv) as not binding today.

**Not checked:**
- whether any door past a build runs a march;
- whether stalled refinement's argued cause (`STEP_BUDGET_FLOOR_RECOURSE`, which says the stall is "the arithmetic's floor, not the geometry's size") is ever false. It is a story that claims a cause; I would drop the inference, per the other report. It belongs on the filing list.

**Ran nothing.** I read `ssi.rs` and `DESIGN.md` on `origin/main`. There is no worktree and nothing is running.
