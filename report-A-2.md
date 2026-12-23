# Designer A, round 1

Marks: [M] measured, [R] read, [I] inferred.

**Position now.** I move to B on the door: a method on `ScalarLanes`, not a general door from `T: Decide`. I drop my DL5.3 change. One README sentence is enough, and I would cut half of B's version of it. New evidence: **on B's own seed 2, the pose that `Interval` refuses and bare `f64` answers is an `f64` error.**

## 1. The door: I concede (sure)

**What moved me**
- **The scope rule's purpose, which I had tested only by its letter.** The bound tells a reader, and the gate, that code reads enclosures. My door lets any `T: Decide` body pass a `fn` that compares `lo` and `hi` and returns a `bool`, with nothing in the signature. That is PR 7898's objection to `Real::Value: CertifiedBounds`, and it applies to my door too. The gate I added to list its uses would have rebuilt by hand what the bound already gives. "No change and no entry" was true in letter only.
- **My own falsifier.** I wrote that the general door is wrong if the gap is its only user. It is the only one either of us has shown; my Q1, Q5 and Q11 are inferences.

**Does B's correction 1 answer my alternative 4?**
- *"Narrowing for a reason not about meaning"*: **yes.** The sweep means something only at an enclosure, so asking for the lane states a meaning. `AtRestPolicy` already requires `ScalarLanes`, so the boolean loses no scalar. Between `Decide` and `ScalarLanes`, the duals over `Probe` and over `Sym` have no impl; they have no `AtRestPolicy` either. [R]
- *"A method per question"* and *"cannot serve sites outside geom-brep"*: **not answered**, but neither decides this fork. One named method per question is what keeps each use reviewable. If a second crate shows a real need, reopen it then with that case.

**The scope rule under B's door:** untouched in purpose as well. The new method owes one ledger entry, as B says, because its `Sym` arm reads a bracket. Put the entry in the same `[ev]` PR.

**Three smaller points**
- **Take B's integer stations over my "exact floats".** They come from DL5.2 as it stands. Float ends also leave a seam of about an ulp where the last cell should meet the first at 2π, so my version does not strictly cover the turn. [I] Neither of us has run integer stations; both probes used float points.
- **Return no station.** B returns the tangency's integers so that a caller can form the core point. Neither of us found a reader, so return the selection and its margin.
- **Write the sweep at concrete `Interval`**, not over a sealed bound with one member. B's reason is that such a bound can decide only through the trilean, but `structure_bracket` comes with `Decide`, so the bound does not enforce that. (likely; low stakes)

## 2. When a selection must go through the enclosure

**B's second limb is right. B's first limb and my rule are both wrong.**
- **Mine** said "no well-conditioned pose is *known*". That tests our knowledge, not the site. B's test, rounding measured as the length it is decided as against what the admission rule bounds, can be checked.
- **B's first limb**, "a sign or a range certified over a set", is too broad. A cell cleared by `|D − L| − R·w` is a claim over a set and is well conditioned, so `[simple.conditioned]` reads it as exact at `f64`. Taken literally, the limb moves every such sweep to `Interval`, against B's own §8 ("It does not license moving a well-posed reading to `Interval`").
- **The evidence fits the second limb.** In all three bare-`f64` errors I checked at 60 digits, the cores' least distance is tiny: 1.6e-12, 2.4e-14 and 4.6e-12 m. That is where the slope's lever `R/D` blows up. [M for the distances; I for the cause]

**One sentence, yes:**

> *A selection that is itself well determined, but whose reading's rounding, as the length it is decided as, exceeds what the run's admission rule bounds, and which no re-posing brings within it, is made whole at the enclosure of the value, by one reader reached through the scalar's lanes (DL5.3), and every build scalar takes that answer.*

"Itself well determined" is needed to keep this apart from the README's existing rule for a decision that is singular at its pose (the least turn's pole), where the band widens and the run refuses. There the answer does not exist; here the gap is a good number and only the proof's quotient is singular.

## 3. The text

- **One sentence**, the one above, in "No site holds a rounding bound", after "…whose enclosure is the bound."
- **DL5.3: no change; I withdraw mine.** `within_band` at `f64` already evaluates in `Interval` under today's words "certifying arithmetic at the value scalar" [R], so my clause restated approved practice. B's optional clarification is not needed either.
- **DL5.1, DL5.2 and the scope rule:** no change. **`bounds_allowlist`:** one entry.
- "A search keeps its own coordinates exact" needs no text: DL5.2's place and station rules already say it.

## 4. My measurements

**The two errors stand.** I re-ran both seeds, and the three fixed rows that also went red. Bare `f64` fails all five; base and `Interval` pass all five. [M]

**A third error, from B's data.** B reports one more refusal at `Interval` than at bare `f64` on seed 2, which could look like over-refusal. It is not:
- I compared the two modes sweep by sweep over B's 10 seeds, 8,400 sweeps. Every verdict agrees except one pose, read three times: bare `f64` says transverse, `Interval` refuses. [M]
- At 60 digits its critical gap is **4.638 ε**, inside the band (ε to 10 ε). The refusal is right and "transverse" is wrong. [M]
- It is a cylinder against a torus, R 61.6, equal tube radii, from the search's "pipe along the core's tangent" family. B's "0 mismatches" for bare `f64` missed it because that row does not check a definite answer this close to a degeneracy against the gap.

So the wrong verdict B sketched does occur, in the family the brief is about. That settles B's §6 against deleting the charges with the sweep as it is. It does not rule out a different `f64` algorithm (my alternative 3), which nobody has built.

**What B's report makes me weaken**
- **My "8 in base and 0 in `Interval`" is weaker than I made it sound.** The row accepts a refusal up to 16 escalation widths (160 ε) from a degeneracy, so it cannot show the absence of over-refusal between 10 and 160 ε. The better evidence is my constructed family (0 undecided at 20 ε and 200 ε, line × core only) and the comparison above. I have not checked the refusals both modes share.
- **Torus and cone partners remain thinly tested for over-refusal.** Before merging, I would want a row at 20 ε for each, against an oracle that finds interior maxima.

## Where that leaves the split

- **Agreed:** `ScalarLanes`, one `Interval` sweep, no charges, no `T` returned, DL5.3 unchanged, one README sentence, U6 not built as written.
- **Still split:** B's first limb, which I would cut; and, minor, returning the station and the one-member bound.

**Confidence:** door sure; criterion likely, its wording unsure; bare `f64` with today's sweep unsound, sure. My probe is reverted and nothing is pushed.
