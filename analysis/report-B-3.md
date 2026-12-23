# Designer B, round 2

**Position: a method on `ScalarLanes`, the sweep at concrete `Interval`, one ledger entry, one README sentence.** I return to my first answer on the door, on two facts, and accept A's sentence with a small rewording. Nothing substantive is left split.

## 1. The door

**Is A right that my condition 1 does not enforce itself? Yes.** [R] `SpanLocate::structure_bracket(self) -> Option<(f64, f64)>` is a method of `Decide`'s supertrait (`spline/locate.rs`), so any bound that grants `Decide` grants both ends as `f64`. A question generic over a sealed enclosing scalar can still compare them. My condition closes nothing by type, here or in my original report, where I gave the same reason for a one-member bound. I withdraw it: the sweep is written at concrete `Interval`.

**Does the hole I raised in the general door then stay open? Yes, and that decides it.** Without a type that stops the question comparing ends, a general door from `T: Decide` rests on review alone, with nothing in any signature. That is PR 7898's objection, and A states it better than I did: the bound is what tells a reader, and the gate, that code reads enclosures. A named method on a sealed trait is that statement; a gate listing uses of a free function rebuilds it by hand.

**Is there a real second user after re-posing? I checked two topo sites and found none.** [R]
- `topo::solid_contain` (`reach_margin`, the torus root slack): the charges are `rounding_charge` of norms taken from the world origin and of `|t|` along the ray. Those are pads on point evaluations, which go by reading about the point and the ray's foot (PR 9015's shape). And the ray is the kernel's own choice: a graze already returns `RayFault::Graze` and another ray is taken. Nothing is left ill-conditioned.
- `topo::census` (`pierce_span`, `span_reach`): the quotient `r0 / lever` is formed only after the lever is decided past the band (`enclosure_reading`, `pm_census_ef_pierce_lever_straddle`), which is a pose decided first; what remains is `rounding_charge(|t|)` and a world-origin term on the edge's point. Pads again.

So my round 1 reason for the general door ("several of the row's sites are in topo") does not survive looking: both sites belong to the re-pose and pose-first bins. The gap is the only user anyone has shown, and a general door would be built for a case nobody has. If a second crate shows one, that case is the evidence to reopen with.

**What moved me:** the `structure_bracket` fact, and the two sites. Not A's change of side.

**Which has the better claim as the final state:** the `ScalarLanes` method. It is the general form only in the sense that matters today: one question, one name, one sealed trait, one ledger entry, a dual forwarded.

## 2. The sentence

I accept A's. Mine says nothing it misses: my "nor by a pose decided first" is covered by "no re-posing brings within it", since the README files pose-first under "Re-posing, never charging". A's "itself well determined" is something mine lacked, and it is needed to keep this apart from the least turn's pole, where the answer itself does not exist.

One change, for CLAUDE.md's "principle first, each detail marked as its current means": the lane trait is the means, so it goes last and is marked.

> *A selection that is itself well determined, but is read through a quantity whose rounding, as the length it is decided as, the run's admission rule does not bound and no re-posing brings within it, is made whole at the enclosure of the value, and every build scalar takes that one answer (DL5.3); today its reader is a method of the scalar's lanes.*

## 3. The rest of A's round

- **A's third error, on my seed 2:** accepted. I reported the extra `Interval` refusal without a verdict on it; A shows the pose's gap is 4.638 ε, so the refusal is right and bare `f64`'s "transverse" is wrong. My "0 mismatches" for bare `f64` measured the row's blindness near a degeneracy, not soundness, and should not be quoted as support for anything.
- **Return no station:** agreed. Neither of us found a reader.
- **Integer stations:** agreed that neither probe ran them. A's point about the seam at 2π is a reason they are required and not a nicety: with float ends the cover of the turn is not closed.
- **DL5.3 unchanged, one `bounds_allowlist` entry in the same `[ev]` PR:** agreed.

## 4. What I would still hold against A

Nothing on the design. Two things for the PR and the unit, which A also raises in part:
- **The evidence against over-refusal is thin for torus and cone partners.** Both probes were mostly cylinder against torus. A row at 20 ε for each partner, against an oracle that finds interior maxima, should land with the change.
- **The `[ev]` body should say the gap is the only user shown**, so that the sentence is not read as an invitation. The two topo sites above are the examples of what it does not cover.

Confidence: door, sure; sentence, likely; no second user in topo, likely on two sites read, not a census.
