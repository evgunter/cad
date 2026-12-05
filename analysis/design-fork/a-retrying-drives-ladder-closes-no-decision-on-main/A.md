## For Ev

**Recommendation (likely).** Two changes, and nothing in the symbolic tier or in E12.

1. **Every construction that proves where its arc's ends are records the two radials it proved them by.** The fillet is the one verb that proves its ends and records none. A "proved" arc without radials stops being representable. (likely)
2. **The two red rows keep their property and change their fixture.** `retried > 0` there is a premise ("this document exercises a retry"), and on this document it should be false once (1) lands. What the tier proves on the bracket is pinned where it already is. (likely)

Not recommended: registering the rim again; teaching the tier decided signs; undoing the signed radius.

**Terms.** *Symbolic tier*: the algebra that proves a margin zero as an expression in the document's variables, at any box width (E12). *Plain form*: its polynomial normal form, roots held as unknown atoms. *Frozen*: a form past the size budget, held as an unknown; sound, and nothing cancels through it. *Registration* / *the door*: a constructor telling the tier two expressions are equal; an axiom nothing checks; the *door* is the last rung, which substitutes them. *Retry ladder*: a second attempt with one rule switched off; `retried` counts decisions only a second attempt proved. *Radial*: the unit direction centre → end vertex. *Rim*: the measured distance `‖a − c‖`. *Minted radial*: `(a − c)/‖a − c‖`, which validation computes for an arc that records none. *Proved / decided arc*: the profile's `Facts::Registered` (ends are theorems of the construction) / `Facts::Decided` (ends hold only to a tolerance decision).

**What the issue is evidence of.** A direction the construction knew exactly was thrown away and measured again through a root, and a registration existed to tell the tier that the measurement equals what was known.

- The bracket's one arc is a line×line fillet. The verb builds the centre as `t₂ + σ·r·n̂₂` (`fillet_arc_carrier`; `σ` the corner's decided turn as a literal ±1, `n̂₂` the leg's unit normal). So it holds both radials, `−σ·n̂₁` and `−σ·n̂₂`, with no root and no sign taken. It records neither (`fillet_arc` builds a `BuiltArc` with `radials: None`). (sure, read)
- Validation then mints `(t − c)/‖t − c‖` (`mint_radial`), and the sweep's carrier, the edge's description and the endpoint checks are all built on that. With the radius stored as `r` the rim is `√(r²·…)`, which the tier cannot fold to `r` without a sign. (sure for the code path; likely that it is what freezes)
- Before PR 7686 two things bridged it, both now gone:
  - `Arc2::carrier_end` was spelled through `/rim`, so the registered "carrier end = b" was the very node the reader built. PR 7686 respelled it `/radius`, correctly: through the rim it is true only where `r > 0`. The registered node is now one no reader builds for a fillet arc. I read this as the 19 per leaf that closed at the first attempt before. (likely; inferred from the code and the row's counts, not run)
  - The rim pair (`‖a − c‖ ≡ radius`), retired as "a theorem of the plain form". It was the 6 per leaf the retry closed. (measured by the lane)
- So "a fact the plain form cannot reach" is one cause seen twice, plus 6 per leaf not yet explained (4 `carrier_endpoint_end`, 2 `carrier_matches_mapped_source`). (unsure on the 6)
- The freeze on the coefficient bound is the symptom. The margin is a norm of a difference; where the difference is the zero form nothing is squared, and where it is not, a 264-term square is rightly given up on. No budget or rule should change for this. (likely)

**Premise corrections.**
- **PR 7686's design was sound and was built past its own condition.** One of its two designers retired the rim facts "for arcs that record their directions"; the build retired them for every arc. The measurement behind "with `r` stored, start, end and description certify with no registration" (also in PR 7003's body, which you approved) was the plate: a circle, which records its radials. No fillet was measured. (sure, read in the designers' closing reports)
- **The cost was accepted without its mechanism.** The review traced the bracket's loss to "the fillet storing its radius as written" and ruled it "a cost of the design's own spelling". That ruling is the orchestrator's on two reviewers' judgement, not yours. The mechanism says it is an omission in the fillet, not a price of the spelling. (sure on provenance)
- **The red rows are not a new finding.** PR 7686 knew the bracket retried nothing: it re-cut the fast pin (`sym11`: 1329 → 1310 proved, 53 → 374 frozen, naming `work/sym/the-bracket-proves-fewer-…`) and deleted the fast ladder row. The two slow rows carry the same premise and were not run. (sure)
- **The strict-registration sentence stands.** "Equal at every parameter value, not only where a decision came out as it did" is agent-written and approved by you on PR 7003 ("i think this is good"). The rim fact is exactly what it forbids, and this measurement is no argument against it: the fact was needed only because a sign-free thing was not recorded.

**The final states.**

**A. The construction records what it proved (recommended).**
- *Makes true:* a proved arc carries its radials in the same value as the proof (`Facts::Registered` holds them, or `BuiltArc` is two arms), so "proved, no radials" does not typecheck. For a line×line fillet they are `−σ·n̂₁`, `−σ·n̂₂`; for a fillet on a circular leg, `σ·τ·(c_f − c_leg)/ρ`, `ρ` the signed offset radius the verb already holds. Readers go through `centre + radius·radial`, the form PR 7686 chose, and the fillet's ends become identities the way the circle's are.
- *One spelling per arc:* the minted radial (with its root) remains only for decided arcs, where no identity is claimed and a numeric answer in band is the right answer. `register_endpoints`' carrier-end half, spelled `(a − c)/radius`, then has no reader and retires. (likely; a probe confirms)
- *What it needs from the fillet:* the start radial's fact, `c − σ·r·n̂₁ = t₁`, is the incoming tangency the fillet already registers. It is an identity at every value only if the setback is spelled `σ·r·tan(φ/2)`; today it is `r·|tan(φ/2)|` (`half_tan.abs()`). By hand: `n̂₂ − n̂₁ = tan(φ/2)·(u₁ + u₂)` with `tan` signed by the turn, so the two agree at every value exactly when the sign is the literal. That closes two open rows with it (the fillet's conditional registration; the fillet reading a sign off a number). (likely; hand algebra, not run)
- *Leaves possible:* a new verb that proves its ends but holds no closed-form radial. It must then take the decided arm, which is loud in reach (numeric, ε-scale boxes) and never wrong.
- *Expected on the bracket:* the 25 per leaf proved again on the first attempt, frozen forms back near or under 54, and `retried` still 0. Reversible: one field and the fillet's two call sites.

**B. Register the rim again** (the lane's second run: 20 of 25 back, the rows pass). It records `√(r²) ≡ r` as if it held at every value; the witness cannot tell; it is the fact both designers rejected and E12 now forbids; and it leaves 6 lost. Rejected.

**C. Let the tier read decided signs** (the DECIDE row). It would fold the root everywhere. Its own trigger is "a reader that holds nothing sign-free to read"; here the constructor holds one and drops it. Not triggered. Rejected for now.

**D. Change only the rows.** The rows half is right (below). As the whole answer it leaves the bracket's identities numeric, so they refuse at any box wider than the band, for a reason that is an omission. Rejected as the whole answer.

**The rows.** Their property is "a node's result is a function of its key, in a drive where a retry closed something". The guard keeps that from being vacuous; it says nothing the tier owes. Under A the bracket closes these on the first attempt, so the guard is false in the good state as well as in today's. The fixture becomes a document that does retry: the pad at 10ε reads 22 retried on main (`sym_9_the_drive_writes_the_ladders_receipt`'s own comment), and the guard's message says it is a premise to re-cut, not a claim about reach. Reach stays pinned at `sym11`'s bracket floor, which A should bring back to at least 1329 proved and at most 53 frozen (the SYM row's own closing test). (likely)

**Ratified text.** None changes. E12's sentence "so no rim identity is registered" and the allowlist's "what is not registered" stay as they are. `Arc2::register_endpoints`' doc and the allowlist's description of it are re-worded with the code if the carrier-end half retires (descriptive, not a decision).

**Confidence.** A: likely. The fillet holds both radials: sure. Recording them recovers the 25: likely, one probe decides. The rows' guard is a premise: likely. Nothing in the tier should change: likely. The 6 unexplained are the same cause: unsure.

## For the orchestrator

**The probe that decides (P1), on main, nothing else changed:** `fillet_arc`'s line×line caller records `.radial([−σ·n̂(u1), −σ·n̂(u2)])` (`n̂(u) = (−u.y, u.x)`, `σ = sgn` as `fillet_arc_carrier` takes it; only where `fillet_facts` is `Registered`). Same instrument as the Mechanism section: `bracket(10ε)`, nine leaves, per-predicate symbolic / numeric, rung and attempt, frozen per leaf.
- **All 25 per leaf proved again (or more), frozen near 54 or lower:** A is the whole answer. Expect `retried` 0, which confirms the rows must move.
- **About 19–20 back, about 6 not:** a second phenomenon. Trace one `carrier_endpoint_end`: I expect a reader still building `Arc2::carrier_end` or the reversed arc's end from the vertex, not the radial.
- **Few back:** my reading is wrong at this fixture. Then check whether `axis_or` already gives these axis-aligned radials as exact axes (the bracket's legs are axis-aligned, so `t − c` may have a proved-zero component), and look for the root in `t₁`, `t₂` instead: `line_line_fillet_trims`' `half_tan.abs()`. Run P1b: setback spelled `sgn·radius·half_tan`. The shape of A holds (spell the sign, record what is known); the site moves.
- Also read under P1: the pad and the link (`sym11`), and the D-tab's four theorems, since "the bracket's loss and the pad's gain are one line".

**P2:** after P1, delete the four carrier-end entries of `register_endpoints`; if no decision moves on the five measured documents they retire. **P3:** which documents read `retried > 0` on main over more than one leaf (the pad at 10ε and at 1e3·ε), for the two rows; the second row needs a drive that splits.

**Sequencing (yours, not Ev's).** The rows' re-cut does not depend on A and makes main green; A is a `profile` unit with a FULL review (it changes what a verb stores and a `Facts` type). I would not hold main red for A: the red adds nothing `sym11`'s pin and the SYM row do not already say.

**Not checked / assumed.**
- Nothing was run; I was told to build nothing. Every count above is the lane's or a test's own comment.
- That the 19 first-attempt door closures at `39e0` were `carrier_end` through `/rim`: inferred from the diff of `arc.rs` (PR 7686 respells `carrier_end` from `/self.rim(a)` to `/self.radius`), `mint_radial` (still `/rim`, its doc saying `/radius` is red on two `sweep` rows), and the lane's "only the six attempt-1 closures move when the rim pair is removed". A probe at `39e0` that removes the carrier-end entries would confirm it.
- The arc-leg fillet's radial `σ·τ·spoke/ρ` is hand algebra on `Leg::tangent_point`'s doc as the two-signs row quotes it; I did not read `sugar.rs`'s offset carriers.
- I did not read PR 7686's two review reports in full, only the log's account of the ruling and the SYM row. "Ev declined its family on #3283" (option C) is the DECIDE row's claim; I did not open #3283.
- Whether any other verb is `Registered` with no radial: by grep, `lowered`, `tangent_arc_geom` and the circle record them; the fillet (`path.rs` line×line; `fillet_select.rs` and `sugar.rs` set `Facts::Registered` for centres) does not. I did not trace the via/onto arm.

**Errors in the brief or the rows.**
- The red row's "Ruling: the rows stay as written and red; the floor is not re-based" was made before the mechanism. With it, re-basing the fixture is the right repair of the rows, and it is not what fixes the regression.
- The Mechanism section's "What the rim fact is" is right; its closing sentence ("holds only where the plain walk reaches the theorem") understates it. For a fillet arc there is no theorem for the plain walk to reach: `√(r²) = r` is not one.
- The signed-radius row's "Closed" names the two kept registrations and not the respelling of `carrier_end`, which is what parted the registrant from its reader.

**Rows this touches (no new row needed if A is cut as one unit):** `work/sym/the-bracket-proves-fewer-and-freezes-more-with-the-radius-stored-as-decided.md` (its "not measured" is now answered; A is its fix), `work/profile/the-fillets-registered-tangency-says-it-holds-where-the-doors-decisions-hold.md` and `work/boxfinish/the-fillet-reads-two-signs-off-numbers-into-what-it-stores.md` site 2 (both close with A), `a-constructed-loop-keeps-its-directions-beside-its-segments` and `a-recorded-direction-claims-a-unit-and-is-held-as-two-numbers` (A's radials should be that unit's `UnitVec2`; take A after it or with it). Stale docs to fix with A: `fillet_facts`' "the rim at each is the radius … the door's decisions hold for", and the test file's "the two-hole plate, whose arcs state their rims" (they no longer do).
