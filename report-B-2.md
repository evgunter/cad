# Designer B, round 1

I read A's report whole. I move on the door and on the criterion, hold on two details of the door, and nearly agree on the text. Nothing new was measured this round; A's figures are taken as A's.

## 1. The door: I move to A's general door in geom-core, with two conditions

**Position now.** One door in geom-core, callable from `T: Decide`, is the general form; a `ScalarLanes` method is sugar over it and the fallback. I withdraw the `ScalarLanes` method as my first choice.

**What moved me** (each stated without reference to your question):
- *Sites outside geom-brep.* My own §8 sends other sites behind the lane trait, and several of the row's sites are in topo (`solid_contain`, `census`). topo cannot add a method to a geom-brep trait, so my answer was really "one trait per crate, one method per question, the same body five times". That is a special case repeated, and A's door is what it is a special case of.
- *The bound.* Raising `pair_section` to `T: ScalarLanes` names the same scalars as `Decide` (the trait is sealed over the kernel's scalars), so it says nothing about meaning. A is right that it narrows callers for a reason that is not semantic.
- *A's premise 2.* `SpanLocate::structure_bracket` already answers a bracket at every scalar under `Decide`, so the door needs no new bound on `Real::Value` and no per-scalar trait.

**Does A's shape meet PR 7898's reason?** That reason was: "any generic function could then read a bracket through `T::Value` without a `Bounds` bound the gate can see." Tested against the purpose (Ev: the gate exists "to avoid the dangerous pattern when not necessary"), the dangerous pattern has two halves, and A's shape closes one fully and the other only by convention:
- *A dual losing its tangent, or a `T` invented from a value:* closed by type. Nothing typed `T` comes back.
- *A bracket deciding outside the trilean:* not closed as A wrote it. `ask: fn(Pose<Interval>) -> S` is concrete `Interval` code, where `lo()` and `hi()` are in scope, and a `bool` computed from two ends is a perfectly good `S`. Generic deciding code would then be one call away from a bracket comparison, with no bound anywhere for the gate to read. That is the PR 7898 objection again, moved inside the closure.

**So my two conditions:**
1. *The question is a type with one method generic over a sealed enclosing scalar that grants `Decide` and not `Bounds`* (the shape `Real::certified` already uses for a certify half: a value whose one method carries the bound). Its one member today is `Interval`. Then the reading code cannot compare ends, by type, and "brackets never decide" is structural, as I proposed for the sweep itself.
2. *`S` admits no number.* A names `HoldsNoScalar` as the candidate; `scalar_map.rs` says of it "an `f64` field is a number and so not one", which reads as though `f64` passes. If it does, an end can come back as an `f64` and be compared in generic code, which is the `fn margin_of<T: Bounds>(…) -> f64` the #990 ruling refused. `S` should be an enum, integers and the decision's diagnostics.

With both, A's door answers PR 7898 better than my lane method did: my `Sym` arm still read a bracket under a named compound bound, and A's reads none that generic code can see.

**Where I hold.** A says "no change and no entry" under the scope rule. By the letter that is right: no `T` gains `Bounds`. But A's own off-question item 3 is the counter-example: `structure_bracket` was also letter-clean, and it is now a bracket read in about 40 files that the bounds gate cannot see, some of them comparing ends. A door built on it should be recorded where bracket crossings are recorded: one `bounds_allowlist` entry for the door itself (what it reads, that nothing comes back, that the question cannot name `Bounds`), and the gate A proposes listing its uses. One entry, not one per site. If A's gate is that record under another name, we agree.

## 2. When a selection goes through the enclosure: neither sentence as written; one sentence does it

- **Mine was too wide.** Its first half ("a sign or a range certified over a set") would send every subdivision bound to `Interval`. A bound over a cell computed at `f64` is ordinary geometry when its slack covers its rounding, which is what Ev's answers on PR 8299's thirteen non-rounding PRs treat it as. I drop that half.
- **A's is right in order and soft in test.** "No well-conditioned pose of the question is known" puts re-posing first, which is correct, but "known" is about the author, not the quantity.
- **One sentence:** *"A selection is made over the enclosure only where what it decides on stays ill-conditioned after re-posing: its rounding, read as the length it is decided as, is bounded neither by the run's admission rule nor by a pose decided first."* A's requirement that each use names the quantity and why it cannot be re-posed is how a use shows it meets the sentence; that belongs in the gate, not the README.

## 3. The least text

- **"No site holds a rounding bound": one added sentence**, the one in §2 with its route: "…; code generic over the deciding scalars then hands the question its value's enclosure and takes back a selection (DL5.3)."
- **A's second sentence ("a search made there keeps its own coordinates exact") is not needed.** DL5.2's place row already says a cell corner is a place held as an `f64`; the sweep on main breaks that row, and a sentence restating it here would be a second copy.
- **DL5.3: no change is required, and I do not object to A's clause.** Today's sentence already covers `within_band`, whose `f64` body evaluates enclosures; "certifying arithmetic at the value scalar" at `f64` can only mean that, since plain `f64` arithmetic certifies nothing. A's six words ("or over the value's enclosure at `Interval`") remove the doubt and cost nothing. I would not ask Ev about them separately.
- **DL5.1, DL5.2:** unchanged, as both reports say.
- **`real.rs`:** the one ledger entry of §1, if you take my side there.

So the least is one README sentence and one ledger entry; A's is two README sentences and a DL5.3 clause. The difference is small.

## 4. A's exhibited wrong verdicts

- **They close my second choice.** I called charge-free `f64` "the defensible second choice" and listed "someone shows each cell test's rounding is covered" as what would prove me wrong. A's two 60-digit checks ("tangent" at a 49 ε gap at 1e-12; "transverse" at 9.33 ε, inside the band, at 1e-6) are a fact I did not have: my ten seeds of one fuzz family showed none. I did not reproduce them. On A's word, that alternative is measured wrong, not merely unproved, and that line of §7 goes.
- **They do not change the criterion; they are its instance.** The slope over `2D` with `D` free to vanish is exactly a reading the admission rule does not bound and no pose bounds. They do remove my reason for the wide first half of my sentence, which I had kept as a second support.
- **One thing they add to the alternatives:** A's rival 3 (critical angles as roots at `f64`, then the distance at each) is one I did not weigh. I agree it loses for A's reason: the claim needed is that no other critical value exists, which is completeness of a root finder near a multiple root, and the pipe along the tangent is a triple root of `G′`.

## 5. Whether A answers my earlier argument

My argument for the lane trait was that it is ratified, sealed, and the one place a bracket is crossed. A answers the first two (a general door needs Ev either way, and is one function) and not the third as written: A's door is one place, but its closure is another. Condition 1 above is what makes it one place again.

## 6. Where we stand

Agreed: the sweep at `Interval` and not generic; search points exact; no charges; no `T` back; `at` dropped; a general door in geom-core; re-posing first; U6's "read `D′` from the unit offset" removes no lever.

Split, stated: (a) whether the question handed to the door may be plain `Interval` code (A) or must be unable to name `Bounds`, with `S` holding no number (me); (b) whether the door is recorded under the scope rule's ledger (me) or only in its own gate (A). On (a) I hold firmly: without it the door is the escape hatch PR 7898 refused. On (b) I hold lightly.

Confidence: general door with conditions 1 and 2, likely; the one-sentence criterion, likely; that charge-free `f64` is wrong here, sure on A's measurements, which I did not repeat.
