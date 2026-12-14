**Lane C, round 4 (the cap only).** I read A's and B's round-3 replies in full and re-read `walk.rs`'s `settle`, `closed` and `root_lever`, and `solved.rs`'s `Reach`, at `7a3fd5cdae8`. Nothing was built or run.

**What moved me.**
- *The factor: I move to two.* I argued `zero ÷ sine` because a leg asks only about the model's root. That is still true of the leg. But the door states one reach for every reader, and its contract is already written: `Reach::along` is "how far another admissible candidate's point lies from the admitted one's". DL5.2's reader rule says the same. A second, shorter reach for readers that store nothing would give `Along` two meanings. The factor costs nothing that matters, since both figures shrink with the tolerance.
- *B's posed-only point changes the wording.* The cap must say "where the crossing is posed", not "for a steep bracket". I had the restriction in round 3 but not the right word for it.
- *B's "no" does not move me,* because two of its four grounds do not hold in the tree (questions 1 and 2 below). The other two are a wording condition and the reason it is Ev's.

**Is my earlier argument answered?** On the factor, yes, and I concede it. On soundness, no: B's objection that the walk never reads the middle is wrong for the walk as a whole.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**One question for you: may the door cap a posed crossing's reach at twice the band's zero over its sine? My lean is yes (likely), as a small follow-on.** Today a searched crossing's reach is its bracket's length along the edge. The cap would make it the lesser of that and `2 · zero ÷ sine`, where `zero` is the band's zero and the sine is the lower bound the walk already computes. The cap applies only where the crossing is *posed*: its lever is inside the rounding reach, so its root is read as a real number. That is the steep case of PR 9181's first sentence. A shallow crossing keeps its band bracket, and `ε ÷ sine` stays rejected there.

**Terms.**
- *Candidate*: the one number the search proposes for a crossing.
- *Bracket*: the stretch of the edge the search proved holds the model's crossing.
- *Reach*: how far along the edge another admissible candidate could lie from the one proposed. The path carries it as an allowance on every decision.
- *Straddle*: the allowance leaves a decision open.
- *Coarse edge*: an edge whose parameter steps farther per float than the band. The measured fixture steps `2.4·10⁻⁷` m.

**Why the cap holds (likely).**
- The walk proposes a crossing only where its candidate reads on the surface within the band's zero. Otherwise it returns a window and proposes nothing. (sure, read in `settle`)
- The walk proves the crossing lies on one monotone piece, and bounds the sine from below over every in-band point of that piece. (sure, as documented at `root_lever`)
- So the model's crossing is within `zero ÷ sine` of the candidate. Any other candidate that reads on is within `zero ÷ sine` of the crossing, which is at most twice that from the first.
- At `f64` this is a statement about real numbers only where the crossing is posed. That is the same footing every steep bracket already stands on.

**What it changes in ratified text.**
- DL5.2's rule is that a reader gets "how far another admissible candidate could lie from it". The capped length is exactly that, since a candidate is admissible only inside the bracket *and* on the surface.
- The same paragraph then names the bound as "the enclosure's length along the edge". That wording came in on your PR 8145, whose body said "no `zero × lever` term". It is agent-written text that you approved.
- The cap brings the sine back as a ceiling, never a sum. It can only shorten today's reach, so none of the trim-edge refusals PR 8145 removed come back.
- The sentence I would add after that phrase: "or, where the crossing is posed, twice the band's zero over a lower bound on its sine, if that is shorter".
- It rests on PR 9181's first sentence and fits beside it.

**What it buys, and how much.**
- On an ordinary edge, nothing: a steep bracket is about `10⁻¹⁶` m, already far under the cap.
- On a coarse edge, it applies to every crossing that is proposed at all, since each of those has a candidate that reads on. The reach drops from one float step to about the band's own stretch.
  - The measured fixture then answers "short of the end", which is the model's answer.
  - Every straddle then has a reach that shrinks with the tolerance, so "a tighter tolerance may decide it" is true of all of them.
- Most crossings of a coarse edge are *not* proposed, because no float reads on. One analysis puts that at over 99% on the fixture's edge. The door refuses those itself, as its own limit, and the cap does nothing for them. Neither does anything else in this design.
- So the cap matters only on coarse edges, and they are rare.

**If you say no.** Nothing breaks. On a coarse edge a straddle is still set aside in band, and its advice ("move the point") is still true. Only the claim that a tighter tolerance may decide it is false for that case.

**The positions.**
- Two analyses lean yes, now both as `min(bracket, 2 · zero ÷ sine)` where posed.
- One leans no:
  - the benefit is confined to coarse edges;
  - it re-states a term PR 8145 retired;
  - PR 9181's pose is still in front of you.
  
  Those are fair reasons to decline. Its claims that the walk does not check the candidate, and that the straddle survives the cap, do not hold as I read the tree.

**The agreed unit, which needs no ruling (all three analyses).**
- A searched crossing leaves `OnSurface::meet` as its point with its reach, as one value.
- The region path places it along a leg as a span and decides the leg's start, its end and the order of two crossings on that span, with the reach as an allowance.
- The section side that PR 9176 reads at every scalar moves onto the same reach. Shallow and `Interval` crossings are then read wherever they stand clear.
- A straddle sets the path aside in band, with its margin kept, and the walk reads its next path. There is one class for every straddle and no flag on the reach.
- A reading is zero only where both bounds read zero.
- The measured case was not a wrong answer. The defect is latent, and it becomes live once the section side stops refusing long brackets, so the two changes land together.

**Confidence.**
- The agreed unit: likely.
- The cap being sound where posed: likely. I checked the argument but not the constants.
- The factor of two: likely.
- The cap being a change to PR 8145's sentence: sure.

## For the orchestrator

**1. B's claim about the on-read: half right, and wrong where it matters.**
- B: "The walk does not require the middle to read on. `closed` never reads it; only the storing door does."
- `closed` does not read it. That part is right.
- `settle` does. Its last `match` is `decide(ROOT_ON, on, band)` on each meeting:
  - `(Ok(Sign::Zero), _) => walked.propose(t, bracket)`;
  - a crossing that reads anything else becomes a window, `MeetFault::Unsettled(Unsettled::Meter { row: ROOT_ON })`;
  - an escalation becomes a window too.
- `settle`'s doc says "A crossing must read ON". The module doc says "The bracket's middle must read ON (`spline_composite_root_on`)".
- **Does it hold for every proposal `meet` receives?** Likely yes.
  - `settle` has one call site in the composite (`walk.rs`, near line 398), and `walked.propose` is how a crossing leaves it.
  - `meet`'s `keep` comment says the ring composite is the only searched door that proposes against a plane.
  - The band is the one `meet` was called with, which is the region's.
- Not checked:
  - that `off(t).1` is the metred distance and not the form's value;
  - that no other constructor of `Held::Composite` bypasses `settle`.
- PR 9176's body agrees independently: "With the root elsewhere between two scalars, neither scalar is on the plane, and the door leaves the crossing in a window of its own."

**2. The fraction.**
- B's "under 1%" is the share of a coarse edge's *crossings* whose candidate reads on. I accept the arithmetic: `zero ÷ (sine × step)`.
- Of the crossings that are *proposed*, the share is all of them, by point 1. An unproposed crossing never reaches `meet`'s kept list, so it has no leg place and no straddle.
- B's question 3 ("with the root mid-step, no float reads on, and the bracket and its straddle return") therefore describes a case that cannot occur. That crossing is a `Meter { row: ROOT_ON }` window, which `landings` already blocks on the edge as the composite's limit.
- One real caveat. The cap bites only where `2 · zero ÷ s` is below the step, and `s` is `root_lever`'s lower bound, built from least and greatest coefficients. It may sit well below the true sine. On the fixture (true sine about 0.7, step 240 zeros) the cap bites if `s` is above about 0.008. I did not compute `s` there.
- A second caveat. The candidate is `mid_param` of two adjacent floats, which is one of them. If the root is near the other float, the candidate may not read on though its neighbour would. That is a property of the door, outside this design.

**3. The factor: two.**
- `solved.rs`, `Reach::along`: "How far another admissible candidate's point lies from the admitted one's." `admit_stored` hands `along.metres()` into exactly that field.
- DL5.2: a reader "gives the answer every admissible candidate gives".
- A leg needs only the root, so the factor of one would be sound for it. Two readers at two admissible candidates would each cover the root and could not contradict.
- But `Along` is one statement read by storers and deciders alike. Stating the shorter figure there would break the storing door's contract by a factor of two, and a second field for deciders is a second meaning. So the door states `min(arc, 2 · zero ÷ s)`.
- Cost to the leg: one extra `zero ÷ s` of allowance, proportional to ε.

**4. Wording: yes, B's point changes it.**
- The condition is the pose, not the bracket's shape.
  - In code that is `Closing::Proved` at a rounded scalar, which is exactly `posed(far * root_lever)`.
  - At `Interval`, `posed` is always true and the enclosure carries its own rounding.
- "Whose candidate reads on" need not be a condition, since it is true of every proposal. It belongs in the sentence as the reason.
- Where `slope_row` is not one-signed, `root_lever` returns infinity. The crossing is then shallow, and the cap does not apply.
- The `[ev]` edit is one clause after "the enclosure's length along the edge", as quoted in `For Ev`. Put it on PR 9181 or directly after it, since it uses that PR's "posed" and must not read as reviving the `ε ÷ sine` reach 9181 rejects for shallow crossings.

**Mechanics if Ev says yes.**
- `Bracket::Crossing(Bisected, Closing)` drops the sine. The walk must hand `s` (or the capped arc) to `Held::Composite(bracket).along()`. `settle` has the band, so the cap can be formed there.
- `Along.arc` then carries the capped length. `over` stays the bracket's parameters, because no parameter outside the bracket is stored.
- B says the region's path would need to run the on-check. It need not: `settle` already ran it.
- The conic's `Bisected` and the line's `Advance` have no `root_lever` and keep their brackets.
- Rows: the measured fixture answering, and a posed crossing whose cap exceeds its bracket (unchanged).

**Sequencing.** The unit lands without the cap. The cap is a follow-on, after Ev's answer and after PR 9181's first sentence is ratified.

**Carried over, unchanged.**
- A signed sibling of `decide_reaching`.
- `Along::metres` needing `Bounds`.
- The straddle's ending offering no tolerance.
- `Escalated` naming the face and not the edge.
- `landings`' window-middle arm.
- The leg's end read twice on the leg-across-edge arm.
- `Place::point()` and `Place::value()` being public and bare.
- The second spelling at the edge's own span ends.