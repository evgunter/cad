# Round 2 reply: what a thread is

## 1. The question beneath, and my answer

**The question: does threading need the part in order to know what to remove?** Fillet, chamfer and shell do. Their region is made from the part's own faces, so no placed tool can say it, and each earns an operation on a body. A thread's region is fixed by an axis, a start plane and its own numbers.

**So `Thread` is a solid built whole, and it is the primitive.** I move back, for these reasons:
- **`[intent.statements]`: location is a placement.** `face`, `from rim` and `length` on my face statement were a second way to say where a thing stands. Mates to the face's axis and the rim already say it.
- **`[one-way]`:** taking material away is `−`. An operation on a face would be a second subtraction that applies only to threads.
- **The diameter has one source.** My rule "any face between minor and major" was a repair for stating it twice.

**What answers the case that moved me last round.** I had said a solid forces a bolt or an imported shaft to be cut and re-glued. A's die removes that: `shaft − place die`, where `die = sleeve − thread`. A hole is `part − place tap`. Both are what a machinist does.
- **On a plain cylindrical end at nominal size this is also easy geometry.** With the `g` allowance, the die's flanks stop 13 µm inside a 6.000 mm shank. The shank's surface therefore never meets a flank. Only flat planes do.
- **A coaxial section is still needed** for a chamfered end, and for a 5.0 mm pilot, which crosses the tap's flanks. That is the same work under either form.
- **This drops my in-place surgery.** Nothing needs it.

**Which is sugar:** "thread this face" is a library call and a viewer tool. It writes the die or tap, its mates and the `−`. Where the face's diameter is a variable, the thread reads that variable.

**What this gives up:** a tap in a hole that is too wide removes nothing, and a die on a thick shaft turns it down. No refusal names the mismatch. The sugar should check the diameter when it writes. Whether an assertion can keep checking it afterwards I have not verified. Confidence: likely.

## 2. Bare "M6": a stored form that names a row

| Edit | Two numbers written by sugar | A form naming the row |
|---|---|---|
| M6 to M8 | `d = 8`, `P` stays 1: a valid M8 × 1 *fine* thread that the person did not ask for, and nothing can say so | `P` follows to 1.25 |
| pitch 1 to 1.25, allowance typed as 26 µm | stays 26 µm, stale | with the letter `g`, follows to 28 µm |

- **I hold this.** The person wrote a size and a class. `P` and 26 µm are then derived numbers, and `[recipe.forms]` bars storing one in place of what was written. A names that staleness as a "known cost", and it is avoidable.
- **"Tables stay in the host" does not follow from the charter.** The charter keeps the *expression language* free of recursion and loops. A sealed table read by a node is neither, and `quantity::UNITS` is a precedent: a stored value names its row.
- **The family:** `Metric { d, P }` for "M6 × 1", where both numbers were written; `MetricCoarse { size }` for "M6". The allowance is a letter or a typed clearance. The library's `metric(...)` writes the letter, `g` or `H`.
- **The node outputs `d`, `P` and the minor diameter,** so a shank or a pilot reads them instead of repeating them.

The 26 and 28 µm are from my memory of ISO 965. They need checking against the table before they are coded.

## 3. The meshed pair in today's census: "could not look"

Read from the code, not run:
- The pair reaches `backstop_face_proximity` (`crates/topo/src/census.rs`), arm 1 of `sweep_cross_solid_backstop`.
- It clears a pair only by a gap between boxes, or through `faces_apart` (`crates/topo/src/census/face_pair.rs`): a gap along some direction, or a gap in distance from an axis (`depth_gap::apart_in_depth`). Each reading takes the *whole face*.
- Two flanks that interlock over many turns have none of these gaps. Their boxes overlap, and so do their distances from the axis. The true gap is never measured, so 5 µm, 26 µm and 1 mm all answer alike.
- The result is `ValidationError::CensusUndecidable` with `Undecided::CurvedWithinReach`: "the kernel cannot yet tell whether curved faces of two parts touch".
- `crates/editor-core/src/checks/at_rest.rs` files that as `AtRestEvidence::NoLane`: loud, never refusing, and by its own docs "unquietable".

**Consequences:**
- **It comes per face pair.** I count about eight for one full bolt: four flank–flank, and four where one part's flank spans the other's crest. Crest against root clears, by its 13 µm depth gap. I did not check how the viewer groups them.
- **Setting the spin in phase does not help.** The author cannot clear it.
- **Correction to my last report:** the gap measured square to the flank is 6.5 µm, half the 13 µm radial shift. A's "13 to 26 µm" is not the gap that a reading must certify.
- **The missing lane** is a reading of two coaxial threads of one lead: the distance between two outlines in one half-plane. It should be a named unit, and threads are not finished without it.

## 4. What needs Ev

1. A section that turns as it goes is written as a turn about an axis with a climb per turn, and a sweep along a path never turns its section by itself.
2. A thread is always real geometry, and there is no way to mark a plain cylinder as threaded.
3. A thread is a solid of its own, and threading a part means subtracting a placed tap or die, as every hole is made today.
4. "M6" is kept as written, so changing it to M8 changes the pitch and the clearance with it.

**Dropped as questions:**
- *The assembly finding.* It is a limit to state in the PR under 2, since it is what a person sees: a threaded bolt in a tapped hole reports that the kernel could not check them, until the lane exists.
- *The flat stop.* It is a *Not yet* on the page.
- *STEP.* It follows the spiric rule.

**If A still disagrees, it is on 4 alone.** It comes down to whether "M6" is a thing the person means, which should carry its pitch when edited, or shorthand for two numbers that then live on their own. I hold the first, because the second turns an ordinary edit into a different real thread without a word.
