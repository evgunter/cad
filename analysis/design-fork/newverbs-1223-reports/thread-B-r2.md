# Round 1 reply: what a thread is

**What changed.** I give up the thread as a solid body in the document. The author's statement is A's: a thread on a cylindrical face. I keep my construction, which builds the threaded walls directly instead of subtracting a groove. Three of my smaller points moved too: the coarse designation, STEP for offsets, and how I described an unthreaded assembly.

## 1. A statement on a face, built in place

**What moved me:** the imported shaft and the bolt. With a solid, both need the shank cut off and a thread glued on, and the part no longer says "this shank is threaded". With the statement, internal or external follows from the face's material side, and the axis is read rather than written.

**What A does not answer:** lowering to "a groove subtracted from that face" makes even a plain rod wait for the hardest boolean, with coaxial surfaces over many turns. That is a choice of means, and it can be avoided.

**My answer.** `Thread { face, form, fit, hand, from rim, length }` takes a body and gives a body.
- Its *meaning* is a boolean: material outside the thread's outline is removed over that length.
- Its *construction* is in place, as the fillet's is (`crates/sweep/README.md`, "A blend's result is a Boolean"). The cylinder face is replaced by crest, root and two flanks. Every new edge is a known curve: at a flat rim, a coaxial cone or a flat stop, it is a straight line in the flank's own coordinates. No general boolean runs.
- Anything else in the thread's reach refuses, as a blend's reach does.

**Which diameters fit.** A refuses a designation that disagrees with the face, and wants 4.917 mm for an internal M6. That refuses the ordinary 5.0 mm tap drill. Since threading only removes material, the rule should be: the face's diameter lies from the thread's minor to its major diameter. A 5.0 mm hole then gives slightly wider crests, which is what a tap leaves. Outside that range it refuses and names both numbers, so an M6 on a 20 mm shaft is caught.

| Case | Author writes | Document holds | What an edit does | Kernel work first |
|---|---|---|---|---|
| Rod, end to end | `threaded_rod(metric(6 mm, 1 mm), 20 mm)` | extruded circle; `Thread` on its wall, both rims | length: follows. Diameter: one variable read by both, so it follows | walls; faces that wind many turns; flat rims |
| Bolt | head and chamfered shank as today; `Thread` on the shank from the tip, 15 mm | those nodes; `Thread` | shank to 8 mm with M6 kept: refuses, naming both. Chamfer: follows | the same, plus cone rim and flat stop |
| Tapped blind hole | the hole as a cut; `Thread` on its wall from the mouth, 10 mm. Library: `tapped_hole(...)` | the cut; `Thread` | hole shallower than the thread: refuses. Drill 5.0 to 5.1: follows. Hole deleted: `face` is unresolved, typed | the same as the bolt, material side reversed, no cone unless countersunk |
| Imported shaft | Rust: import, pick the face, thread it | nothing today: I found no document node that holds an imported body | a re-exported file may lose the pick | the bolt's work in Rust; an import node, which is separate |

With a solid: the rod is one node; the bolt is a union on a coincident cap; the blind hole is one subtraction with no pilot; the shaft is an intersection, a placement and a union. It wins only the first row, and a library call levels that. Confidence: likely.

**Names:** the crest keeps the face's name where it stays on the same cylinder. Where it does not (6.000 mm turned to 5.974), it should still answer for the old face, so that mates to the shank survive. That rule needs writing.

## 2. The designation: a typed form holding the numbers written

- **A's argument against sugar does not reach mine.** I stored `d` and `P`, never `0.866 P`. The form `Metric { d, P }` *is* "M6 × 1" as written, and the text shown is made from it. No string is stored.
- **A's principle does reach bare "M6".** There no pitch was written, and my sugar would freeze `P = 1 mm`. Changing M6 to M8 would then keep the wrong pitch. So the family gains `MetricCoarse { size }`, where `size` is a row of the standard's table, chosen from a list and never matched from a length.

Confidence: sure on the first, likely on the second.

## 3. Allowance is part of the design, and is written on the thread

- **My argument was not answered.** A lists tolerance classes as "later". Without one, a rod and a hole at the same size and in phase share their flanks exactly. Every meshed pair is then a contact over its whole length, and a printed pair will not turn.
- **Who writes it:** the node has a required slot, with two forms. One is a standard deviation letter (`g` outside, `H` inside). The other is a clearance the author types, such as 0.2 mm for printing. The library's `metric(...)` writes `g` or `H`, because ISO 965 reads a bare designation as 6g/6H.
- **Correction to mine:** store the letter and not the grade. "6" is a range of manufacture, and nothing here would read it.

## 4. How the section stands: one thing, three spellings

It is one quantity, the angle between the axis and the profile's plane. One reading should serve all.
- **Holds the axis:** angle zero. The square-wire spring.
- **Square to its path:** the lead angle. The round-wire spring.
- **Square to the axis:** a quarter turn, about a written point. The turning square.

A's three agree with these. The difference is that A has the author type the tilt. For a spring that is `atan(lead / 2πR)`, a number already fixed by what they wrote, and it goes stale when the lead changes. So "square to its path" is a form of its own, and no free angle is offered until someone needs one. A thread waits for none of this: it shares only the wall's description with the screw sweep.

## 5. A threaded bolt in a tapped hole

**A is right that I passed over the census.** In a first version a person sees one finding per bolt:
- **"Could not look"**, if there is no lane for two such flanks. That is A's reading; I did not check it.
- **An interference**, if there is a lane and the spin is arbitrary. That finding is true.
- **Nothing**, only with a lane, an allowance, and the spin set in phase.

**Acceptable for the first version, not for calling threads finished.** Nothing refuses and nothing is false. But the commonest assembly there is should not carry a finding that its author cannot settle.

**What closes it** is a reading, not a search. Two coaxial threads of one lead keep the same relation at every height. So their gap is a distance between two outlines in one half-plane, at one phase. For M6 with `g` that gap is about 6.5 µm, far above ε. The spin is authorable today as `turn · (x / P)`; a screw mate would be better and is later.

Until then an author can leave the thread off, and DESIGN's sentence about the nut stays true as it stands. So I withdraw my proposal to change that sentence now.

## 6. Export: print the fit and state its bound

- **The reason given:** AP214 cannot say "this B-spline stands in for an offset, to within ε", so the certificate would be lost.
- **The crate already answers it for curves.** `Spiric` has no AP214 entity. The writer emits a cubic and states its bound in the file's header, as "the one approximation". So the bound need not be lost.
- **The rule:** print the exact entity where AP214 has one; otherwise print the fit and state its bound in the header.
- **Correction to mine:** I said this also frees shelled lofts. It does not. An offset *has* an entity, `OFFSET_SURFACE`, and `work/export/approx-face-has-no-step-printer.md` already holds that. Only the screw description prints its fit.
- **Not Ev's,** unless the refusal turns out to be Ev's ruling. It follows a precedent, and EXPORT should be told.

## 7. What needs Ev

1. A thread is always real geometry, and there is no "cosmetic" thread that only marks a face.
2. A thread is something you say about a cylindrical face, and it only removes material, so any hole or shank between the thread's minor and major diameters can take it.
3. A section that turns as it goes is written as a turn about an axis with a climb per turn, and a sweep along a path never turns its section by itself.
4. In the first version, a threaded bolt in a tapped hole shows a finding that says the kernel could not check that pair, or that they overlap.

Point 4 could be told rather than asked. Everything else is plain: the described fit, the forms, the allowance slot, STEP, and the flat stop.

## What the measurements would decide

- **Nothing above turns on whether the groove cut succeeds today,** because no unit uses it.
- **Two numbers would change the order of work:**
  - *Does a cylinder face that winds more than one turn pass point-in-face, mesh and area?* The one-period gate says its edges refuse today. If the readers cannot be fixed, each band is cut once a turn, with edges the author did not write.
  - *Time and triangles per turn for one flank.* If a 20-turn M6 takes minutes, the wall's cost comes before the node.
- **If the cut builds and certifies quickly for 20 turns,** A's lowering becomes possible, and in-place construction must win on robustness alone. I would still choose it: its edges are known, not found.

**Smallest honest version now:** the `Screw` wall description, many-turn faces, `Thread` on a full cylinder between two flat rims, its node and Python, and STEP. That is the M6 rod in one call. A tapped *through* hole in a plate needs the same kernel work with the material side reversed, so it should land with it and complete the row. The cone rim and the flat stop come next, and give bolts and blind holes.
