# Round 2 reply: thread fork

I move back to the face statement, built in place. Nothing of substance now separates the two reports.

## 1. What a `Thread` is

**The question beneath.** Is a thread a *thing* or a *property of a surface of a thing*? We swapped because each of us answered "which is cheaper to build" and called it "what it is".

**From `[intent]`.** An author means "this hole is tapped M6" or "this shank is threaded for 15 mm". That is a statement about a face of a part. Nobody means "a thread-shaped solid": even all-thread is a rod, threaded end to end. So the document holds the statement on the face.

**From `[one-way]`.** One statement serves the rod, the bolt, the hole and an imported shaft, and internal or external is read from the face's material side. A solid `Thread` beside it would be a second way to say the first row of the table.

**Does the other reply answer my two objections? Yes, both.**
- *The diameter stated twice.* It is not one number twice. The face's diameter and the thread's nominal diameter are two numbers with a relation between them: the face lies from the thread's minor to its major diameter, because threading only removes material. A 5.0 mm tap drill under an M6 is the ordinary case, and my round-1 rule (refuse unless 4.917 mm) was wrong. For a rod, the library call reads one variable for both.
- *The simplest rod on the hardest boolean.* The meaning is a boolean and the construction is in place, as a blend's is. Between two flat rims every new edge is a known curve, and no general boolean runs. My round-2 move rested on these two objections, so it falls with them.

**Primitive and sugar.**
- Primitive: `Thread` on a cylindrical face, as a document node, and one in-place door in the kernel.
- Sugar: `threaded_rod(...)` is an extruded circle plus `Thread`; `tapped_hole(...)` is a cut plus `Thread`.
- No whole-solid constructor is needed in the kernel: nothing would call it that the door does not serve.

**One consequence to write down.** With an allowance, an external crest is cut below the face (6.000 mm to 5.974 mm), so it is a new surface. The rule that it still answers for the old face's name needs writing, as the other reply says.

## 2. Bare "M6"

**It is a stored form that names a row of the standard's table.** No pitch was written, so none should be stored.

| Edit | Stored row (`MetricCoarse { size }`) | Two numbers (`d`, `P`) |
|---|---|---|
| M6 to M8 | pitch follows to 1.25 mm | `d` becomes 8, `P` stays 1: a valid M8 × 1 fine thread, silently, and not what was meant |
| pitch edited, fit stored as a letter (`g`, `H`) | the deviation follows, since it is the table's function of pitch | same |
| pitch edited, fit typed as a clearance | stays as typed, which is what was written | same |

- "M6 × 1" is `Metric { d, P }`: both numbers were written, and both are variables.
- A letter with a pitch the table has no row for refuses typed, and asks for a typed clearance (`[recipe.forms]`: a form whose numbers name no value refuses).
- This answers my round-2 worry that a sugar-written 26 µm goes stale. It also means evaluation holds two small tables from ISO 261 and ISO 965. They are finite, so the charter holds.

## 3. The meshed pair: "could not look", checked in the code

I read the code; I ran nothing.

- A cross-solid pair of faces is decided by `backstop_face_proximity` in `crates/topo/src/census.rs` (arm 1 of `sweep_cross_solid_backstop`).
- It clears a pair only on a definite gap: along a world axis, or through `faces_apart` (`crates/topo/src/census/face_pair.rs`), which tries separating directions and then a depth gap about an axis, centre or core circle.
- A `Surface::Approx` face's cover is the hull of its fit's control net (`crates/geom/src/cover/readings.rs`). It proposes no site to measure a depth about: `crates/geom/src/cover/carrier.rs` returns `None` for `Nurbs` and `Approx`.
- Two nested helical flanks have no separating direction, and their edges are helices, so no boundary circle proposes an axis either.
- The pair therefore gets `ValidationError::CensusUndecidable` with `Undecided::CurvedWithinReach` and `Undecidable::MayOverlap`. `crates/editor-core/src/checks/at_rest.rs` reports that as a pair the census could not look at: loud, not quietable, never refusing.
- The crest and root cylinders of the two parts are a nested cylinder pair, which the depth gap can clear. I did not check that the 13 µm radial gap exceeds the pad.

So a person sees "could not look" on each flank pair, whatever the spin and the allowance. The other reply's closing reading (the gap between two outlines in one half-plane, at one phase) is the right lane, and is later work.

## 4. What needs Ev

1. A thread is always real geometry, and there is no "cosmetic" thread that only marks a face.
2. A thread is something you say about a cylindrical face, and it only removes material, so any hole or shank between the thread's minor and major diameters can take it and any other refuses.
3. A section that turns as it goes is written as a turn about an axis with a climb per turn, and a sweep along a path keeps its one frame law.
4. A bare "M6" is kept as a row of the standard's table, and a fit is kept as a letter or a typed clearance, so the kernel carries those two tables.

**Told, not asked:** in the first version a threaded bolt in a tapped hole shows "the kernel could not check this pair" on its flanks.

**Dropped from my round-2 list:** "a thread is a solid built whole", "the document does not keep the word", and the flat stop (a *Not yet* on the page).

**Where we still differ:** only on whether item 4 is asked or shown. I would ask, because it puts a standard's data inside evaluation for the first time; the other report lists the forms as plain.
