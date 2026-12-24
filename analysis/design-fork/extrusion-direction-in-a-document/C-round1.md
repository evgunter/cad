# Round 1, designer C: how a document states a slanted extrusion

**Position now: I move to A's build and B's principle.** The slant is the far end's two slides in the profile's axes, `0, 0` when upright, and that is the one form built. The ratified text states that a slant is kept in the form written (`[recipe.forms]`) and gives the slides as today's means; a tilt and a read line are named nowhere as promises, and join when someone authors one. I drop my `Option`, my `Tilted`-first ordering and the output port. I hold two things: a read line is the one intent nothing else can say, and an angle form, if it ever exists, takes a direction of the profile and not a bare angle.

## What moved me (facts and arguments, each stated on its own)

- **Upright is an ordinary value of the slides and a singular value of the angle.** At `(0, 0)` every derivative exists; at tilt 0 the heading's derivative is zero, so a first-order tolerance study cannot see which way an out-of-square extrusion leans (B). I had treated the singularity as a storage problem and solved it with absence; it is a problem of the chart, and the slides do not have it.
- **The vocabulary exists.** A loft's later sections already stand "so far along x, y and z of the first section's axes" (A and B, read in `StationMove::Slide`; I had not looked). `[one-way]`: the extrude should say what the loft says.
- **The one use in the tree is written as slides**: lily wall 3 is `(0, 0.3, 0.04)`, and as an angle it is 82.4°, which nobody wrote. I had noted this and not weighed it.
- **A's formula argument holds against a bare-angle form**: `slide x = depth * tan(lean)` keeps `lean` as a named, shareable, toleranced variable, so nothing written is lost. (B's objection, that the depth must then have a name, is a cost in typing, not in what is recorded.)

## 1. Different intents, or derivable?

Three statements, of which two are distinct intents the document can hold only in their own form:
- **Slides**: where the far end lands. An edit of the depth changes the angle.
- **An angle whose heading is a number**: derivable. It is a formula over the slides that keeps what was written (above). It records nothing the slides with a formula do not, so by `[recipe.forms]` ("never for the kernel's convenience", and by extension not for a spelling a formula already gives) it does not earn a form.
- **An angle whose heading follows a drawn side, and a line read off a body**: not derivable. A formula reads scalars, and neither a `Direction2` read nor a pose is one; a construction may not read a measurement. Copied into numbers, "parallel to that edge" becomes a coincidence by value (`[intent.checked]`).
So B is right that the forms differ in what an edit means, and A is right that for the bare-angle form the difference is already sayable. They do not contradict: the non-derivable content is *following geometry*, not *being an angle*.

## 2. Is upright `0, 0` or absence?

`0, 0`, the exact constant twice (FORK-MOVE: a freedom nobody named holds the constant `0`). My `None` existed only to keep an unobservable heading out of the document. With slides there is nothing unobservable, and `None` beside `Slid { 0, 0 }` would be two spellings of one body, which `[one-way]` rules out. Upright is then not a kind: an extrude always has a slant, usually zero.

## 3. What is ratified and what is built; which principle governs

- **"Don't build for an imagined case" governs what is built**: slides only. No document, scene or gesture states a slant by angle or by a line. As a final state, `Node::Extrude { profile, distance, slide: [Length; 2] }` is right today; it becomes an arm of an enum on the day a second form is authored, and nothing is released, so that costs nothing to defer (A).
- **`[recipe.forms]` governs what the ratified sentence says**, and it already says enough: a form joins a family "only because it is how someone authors the value". So the sentence should not list forms nobody has authored. CLAUDE.md's rule that a detail in ratified text is the current means, and that an unbuilt rule carries a *Not yet* with a tracker row, points the same way: a listed `Tilted` and `Along` would be two *Not yet* rows for work nobody asked for. Proposed: "an extrude's signed depth, the distance between its end planes along the profile's normal, and its slant, where the far end stands sideways, kept in the form its author wrote (`[recipe.forms]`); today that is two slides along the profile's axes."
- **`[one-way]` governs the reading**, and is the one build constraint the later forms impose now: every reader takes the lowered translation `(s, d)` and never the stored slides, so a form whose `s` depends on `d` (B's table) can join without touching a reader. A's "one course from document to kernel" and B's "hand the kernel depth and offset in sketch coordinates" are this.
- Where I differ from B: B builds `Tilted` now and writes all three into DESIGN. I would not, for the reasons above. Where I differ from A: A calls the read line a gap to "add when someone asks"; I agree on timing but would have the `[ev]` body say plainly that it is the only slant no document can state after this lands, so that Ev can ask for it now if sketch-on-a-face parts want it.

## 4. If the angle form exists, what is its heading?

A direction of the profile (`Direction2`: an angle, a ray, or along a drawn piece), never a bare angle. By answer 1 a bare-angle form is a formula over slides and should not exist at all; the form is justified only by the reading a formula cannot give, the heading that follows a side. So it waits for the `Direction2` kind (PR 10323's `Pose2Def`; the path sweep's `heading` row B and A both cite) and moves with it. Its tilt is signed with no stored range, refusing only where its cosine is not decided nonzero (all agree).

## Did the others answer my arguments?

- *"Slides answer where, not which way"*: answered by A's formula for the numeric case; stands for geometry-following (answer 1). I had asked the question in the brief's words ("which way") and let them pick the form.
- *A checked 3-D direction is an open condition, so the revolve's argument does not forbid a read line*: A says the same in other words (premise 3); nobody disputes it. It stays as the reason `Along` is admissible later.
- *The line is unoriented and the depth's sign alone picks the side*: B has it independently. Note the consequence both A and B state and I had not: under a negative depth the slides keep the far end at `(x, y)` below the plane, while a line or tilt runs back down the same line. Each is what its words say; the docs of `Node::Extrude` should say it.
- *The output `direction` port*: nobody took it up and no reader asks for it. Dropped as an imagined case.

## For the orchestrator

- Questions for Ev, as I would now put them: (1) depth stays the distance between the end planes (all three agree; worth asking only because it is costly to reverse); (2) the slant is the far end's two slides, replacing "a heading and a tilt", other forms joining under `[recipe.forms]` when authored.
- A's build notes are the ones I had missed and would carry into the unit: `swept_tangent` (`crates/editor-core/src/coincide.rs`) proves tangency from the frame's z and would quiet a finding falsely under a slant; the negative-depth lift in `wire_extrude` must be the whole translation.
- Confidence: slides as the built form, `sure` as to scope and `likely` as to form; `0, 0` over absence, `sure`; ratified text naming slides only, `likely`; heading as a direction, `likely`.
- Not checked: the loft station code and `swept_tangent` are taken from A's and B's reading, not mine.
