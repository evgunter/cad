# Round 1 reply: thread fork

I move to the other report on points 1, 2 (in part), 3 and 4. I hold a narrower position on 6, and add a caveat on 5.

## 1. What a `Thread` is: a solid built whole

**What moved me.** Two things I could not answer:
- The rod as one construction (a transverse outline turned as it rises) needs no boolean at all. My design made the simplest rod depend on the hardest section.
- My face statement with a designation states the diameter twice: once in the blank, once in "M6". I had patched that with a mismatch refusal; a refusal is not a fix for a duplicate.

**Was my argument answered?** Mostly. I argued that a face statement derives axis, diameter and side, and keeps the crest on the face's own surface record. In a native part, one variable `d` read by both the blank and the thread makes the coincidence structural (`[intent.structural]`), so that is answered. It is not answered for an imported shaft, which has no variables.

| Case | Author writes | Document holds | An edit that breaks | Kernel work first |
|---|---|---|---|---|
| Plain rod, end to end | `thread(metric("M6"), 20 mm)` | one `Thread` node; `d`, `P`, allowance, length | none: one source for each number | described fit; faces winding many turns |
| Bolt: head, shank, chamfer | `head ∪ shank ∪ (thread ∩ chamfered blank)`, all reading `d` | three or four nodes, lengths shared by variable | shank and thread reading different diameters leaves a step, loudly (contact lint) | cone × flank and plane × flank sections; coaxial cylinder coincidence at the shank |
| Tapped blind hole | `part − place thread(internal, depth)` | a subtract and a placement, as every hole is (MIRROR-DESIGN P6) | moving the hole off the part: an ordinary subtract result | plane × flank only. A drill point or deeper pilot adds a coaxial cylinder on the root |
| Imported shaft, end threaded | `shaft − place die`, the die being a sleeve minus an internal thread, mated to the shaft's axis | import, die, mate, and an assertion | re-import at another diameter: the assertion fails and says so | everything the bolt needs, plus a coincidence decided by value |

- Under my face statement the bolt and the imported shaft read better: one statement, anchored to a rim. They need the same coaxial sections as the constructive form, so the face form buys words, not kernel work.
- **My answer now:** `Thread` is a solid built whole, and the rod and the hole come first. "Thread this face" is possible later sugar over the die form, and only the import case argues for it. I would not design it now.

## 2. The designation: numbers, with one part still open

- **Moved.** "M6 × 1" is literally a diameter and a pitch. Storing both as variables loses nothing the person wrote, and they can then be named and varied. A stored word beside them could disagree.
- **Not fully answered.** A bare "M6" and a class "6g" are table lookups: the pitch 1 mm and the 26 µm are not numbers the person wrote. If sugar writes 26 µm and the person later edits `P`, the allowance is stale and nothing says so. `[recipe.forms]` bans "a derived number stored in place of the one written".
- **My answer now:** `d` and `P` are variables that the sugar writes. The allowance is a written length in the first version, with that staleness named as a known cost. Tables stay in the host: the expression language is finite by charter.

## 3. Allowance: part of the design

- **Moved.** I had deferred it as "tolerance classes later". At the basic sizes the rod's and the hole's flanks are one surface, so every meshed pair is a coincidence across two documents. That is a design fact, not a refinement.
- **My answer now:** the metric form has an allowance slot, a length that may be zero. The node has no default. The sugar writes it. Reading a bare "M6" as 6g outside and 6H inside is the standard's own meaning; I checked the 26 µm for 1 mm pitch from memory of ISO 965, not from a table.

## 4. How the profile stands to the axis: one pose, three written forms

- **Moved.** My single tilt slot made the author compute the lead angle for a wire that is square to its path. That is a derived number typed by hand.
- **My answer now:** it is one thing, the profile's rigid pose against the axis. It is written in three forms that lower through one reading: holds the axis, square to its path, square to the axis. A free tilt is not a fourth form until someone needs it. "Square to its path" needs a radius, which is the profile origin's distance from the axis.

## 5. The assembly

- I agree with the other report's account: the bolt meshes only at `spin = turn · (x/P)`, and at any other spin the interference finding is true.
- **My caveat stands.** In phase, the flanks sit about 13 to 26 µm apart over 20 turns. The census must then decide two nested fitted flanks. If it has no lane, the person sees "could not look" on every flank pair, and `[assertions.quiet]` lists nothing that quiets that. I did not check whether it has a lane.
- **Acceptable for a first version?** Yes if it is in phase and the census decides it. If it reports "could not look", I would still ship, but that is Ev's call, and plain-cylinder fasteners stay the assembly idiom meanwhile.
- **The number that decides it** is not in the groove probe: whether `⊔` on an in-phase M6 × 1 rod and hole returns a verdict, and how long it takes.

## 6. Export

- **The reason the writer gives** (`crates/step-export/src/writer.rs`, at the `Surface::Approx` arm, and `lib.rs`): printing the fit "would be a lie of omission", since AP214 cannot say "this B-spline stands in for an offset, to within ε". It adds that AP214 has `OFFSET_SURFACE`, which is "its own conversation".
- **That reason is about offsets, and does not carry to a screw.** An offset has a STEP entity for its description; a screw surface has none. The writer already has a rule for that case, the spiric: "no STEP entity", so it writes a spline "at a bound the FILE states".
- **What is right:** a described fit whose description has no STEP entity is written as a B-spline, with its certified bound stated in the header. A screw flank follows the spiric rule.
- **Where I differ from the other report:** I would not free offset fits by the same change. By the writer's own rule that the native entity wins where one exists, an offset should print `OFFSET_SURFACE`, and that belongs to EXPORT.
- I found no ratified clause behind the refusal, only code comments, so I think this is plain. I did not search history for it.

## 7. What needs Ev

1. A profile can be carried by a screw motion, written as an axis and a lead, and sweeps along a path keep their one frame law. This closes CARVEREST's question.
2. A thread is always real geometry: there is no way to mark a plain cylinder as threaded.
3. A thread is a solid built from a diameter, a pitch, an allowance, a length and a hand, and a tapped hole is a part minus a placed thread.
4. "M6" is library shorthand that writes those numbers, with 6g and 6H allowances for a bare designation, and the document does not keep the word.
5. A threaded bolt in a tapped hole shows interference unless its spin is written to match its advance, and may show "could not look" even then.
6. A first-version thread stops flat at each end, with no fade-out.

**Plain, shown but not asked:** the flank as a described fit; edges and faces that wind more than one turn (unless that rule's history shows Ev chose it); the STEP rule above.

## What turns on the groove measurements

- None of answers 1 to 7 turns on them.
- They set the order and size of the bolt and imported-shaft cases. The deciding numbers are whether a 20-turn groove against a coaxial cylinder builds at ε = 1e-9, and its time.
- If it builds, also the margin where a crest helix crosses a rim at about 3° (M6 × 1); a fine thread such as M30 × 1 crosses at 0.6°.
