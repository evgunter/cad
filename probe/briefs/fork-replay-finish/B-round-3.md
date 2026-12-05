## For Ev

**We agree on everything but one thing, and that one is yours to rule on.** Terms: the *record* is the `f64` build of the same document, where the gates ran; a *step* is one door of the build (a Boolean, a blend, a move); a *dual run* repeats the build with a tangent beside each number.

**Agreed, and I have nothing to add (likely).** "Finished" is not said of a dual body. No gate of any tier runs at a dual, the move's session-box ask included. The type a door takes is renamed to its operand, which at a dual claims nothing.

**1. What moved me, and what did not.**
- Moved: the other reply's framing that a door needs its base point to lie in the door's domain, and that this is a fact about the base point, not about the tangent. I take that wording.
- Not answered: the other reply rejects "no dual body through the kernel" as a hand-written linearization of every door. That is not the state I put. Mine runs the same generic door, at dual numbers, inside each step. The only difference between the two states is what is *kept between steps*.

**2. PR 5689, in your words.**
- Asked for: "it was supposed to be impossible at the type level for a dual to enter into certification." Both states keep this.
- Asked for: "surely if the dual value drifts it'd be a bug that we should catch rather than ignore?" State X below catches it at one number, at the end; state Y at every step.
- Declined: "it feels like we shouldn't be reverse engineering the cache keys like that?" Neither state uses the cache's keys.
- Left open: "B's note sounds good, assuming that the dual object doesn't carry the values itself (it probably should not carry the values itself but something else you said made me not sure)". The note was that a dual run takes the validated `f64` evaluation by type. This bears toward Y.
- Left open: "i am a little torn on values in the dual--they are obviously a risk for putting the dual into places it doesn't belong, like certification, but if they're needed for anything legitimate then we don't want to, like, store them paired with the base shape in a way where they could end up mis-paired". You never ruled on whether they are needed. The designers answered that they were, and you approved the result without returning to it. I think they are needed inside a step and not between steps (likely).
- A question, not a ruling: "why does it still need to find its anchor / maintain a correspondence like this?" It was asked of a dual that kept its values *and* walked the record comparing them. It bears against Y's per-step comparison, unless the comparison is what lets the values not be kept.

**3. The one decision: what is kept between steps of a dual run.**

**X. A dual body: base point and tangent together, a second copy of the record's numbers.**
- The record is read for one fact per step: whether it built anything there. A dual run skips a step whose record built nothing.
- Makes true: no correspondence beyond that fact and identity of inputs. One storage shape for every scalar.
- Leaves possible: a dual body the record never finished, wherever a caller skips the record. Three things outside the type hold that off: the evaluation door's bound, a CI gate over production code, and a test door plus the gate over test code. The values exist twice, equal by determinism, compared at one number.
- With it: the parked witness question closes "no"; the test door is needed; DL3 takes the per-step rule.

**Y. A tangent, held with the record's finished body it is tangent to.**
- Each step lifts its operands to dual numbers, runs the same generic door, and lowers the result onto the record's result for that step: every value compared bit for bit, the tangent kept. Dual numbers exist only inside a step.
- The kept tangent can be the kernel's own body type at a "tangent-only" number, zipped with the record's body to lift. So there is no second storage shape (unsure: not built).
- Makes true: the door's domain condition holds by type, since the operand contains a finished body. A tangent at something no gate finished cannot be constructed, in production or in tests. The values exist once. Drift is caught where it happens.
- Leaves possible: nothing I can name at the type level. What it adds is the per-step correspondence your question was about, and a lift and a lower at every step.
- With it: the witness question and the test door dissolve; DL3's "nothing pairs the two evaluations node by node" reverses.

**Where I stand (likely on the lean, unsure on feasibility):** Y. By the two tests that usually decide between final states here, a bad state made unrepresentable and nothing stored twice, Y is ahead. X is ahead on having no correspondence. I do not count the work of getting there.

**What would move me to X.**
- Your ruling that a per-step correspondence is itself unwanted, whatever it buys.
- The probe failing: for every step of every dual evaluation in the corpus, lift the record's operands with the tangents, run the step, lower onto the record's result. A failure is a result whose keys or value bits differ from the record's, or anything a later step reads that the record's body plus tangents cannot give back. The measurement already in (6,175 comparisons, 0 structural differences) is the first half; value bits and the lift are not yet measured.

**Decisions.**
1. A dual body is not finished; no gate runs at a dual; the doors' type is renamed to the operand. Yes. Rejected: the round-1 definition.
2. X or Y. If X: accept the three items listed under it. If Y: commission the probe, and build X's renaming first either way, since Y needs it inside a step.

## For the orchestrator
- Your reading of where we stand is right. One correction to the other reply's state 3, above: it describes a per-door hand-written derivative, which neither of us proposes.
- Under X, I agree with the other reply's decisions C, D and E as written, including C's sentence for DL3.
- I read PR 5689's issue comments in full in round 0. I did not read its review comments (inline on the diff); if any exist they are unread by me.
- The "tangent-only number" form of Y needs the body type to store a number that is not an arithmetic scalar. I have not checked the body type's bounds. That is the first thing the probe lane should look at.
- If Ev rules X, nothing in this fork waits on a measurement, as the other reply says.
