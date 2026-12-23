# Designer A: question 2, after reading B

**I move to B's answer: a thread is always modelled, and a picture or an export may ask for less. Confidence 65%.** The blank form stays as a named fallback, with the results that would trigger it.

## 1. What moved me, and was my argument answered

**What moved me, as arguments I can state:**
- **The blank part can already be written.** A plain hole and a plain bolt are "a different part, truthfully stated". So my blank form adds only two things: the document keeps the word "M6", and one variable flips it. That is a thin reason for one statement to mean two bodies.
- **The one real bolt.** Under my design, showing one library bolt with its thread means forking the library's document, because an instance evaluates at its own parameters. I called that the weak point; it is worse than that for Ev's own case.
- **A coarse picture is honest in the way δ is.** Once δ passes half the thread's depth, a smooth tube is within δ of the thread. That changes the picture and never the model.
- **I was wrong on the text** (point 3 below), so sharing is not a change of design.

**Was my argument answered?** In part.
- *Answered:* the hundredfold triangles, by drawing one mesh per source and choosing δ per copy.
- *Not answered:* **tapped holes are not copies.** A thousand holes in a plate share nothing, so their build time, their flank data and their STEP bytes grow with count whatever is shared between bolts.
- *Not answered:* the author must set every bolt's spin to mesh, or the overlap is real. That is a burden, though not a performance one.

## 2. Ev's case: many library screws, in holes the author tapped

| | Cut or blank (mine) | Always modelled (B's) |
|---|---|---|
| The author | sets the thread variable to blank; uses the library's blank bolts; an assertion per bolt, written by the tool | places bolts; writes each spin from its advance (a formula in the pattern); taps the holes |
| The document says | "M6, as blank" | "M6" |
| Mass | over by the grooves, about 0.7 g a steel M6 × 20 by my arithmetic | exact |
| Contact report | one overlap per bolt, each quieted | clean once the coaxial lane exists; "could not look" on every pair until then |
| Picture | plain cylinders, with no sign of a thread | tubes far away, threads up close |
| STEP | small, plain | large for the holes, unless the exporter writes cylinders and says so |
| One bolt shown real | fork that bolt's document, flip that hole, set its spin | zoom in |

## 3. Sharing a source's geometry: what the text allows

- `[assemblies.document]`: "its evaluation is one kernel `Body`, generally multi-solid: the kernel has no assembly type."
- `[placement.placement]`: "a sub-assembly is a body written with `⊔` in its own space and placed as many times as it is wanted, and no placement's data is repeated."
- `[placement.frame]`: "A part's data is what was recorded in the frame it was built in. An operand in another frame is read through their relative motion, which … moves none of its data. … A copy of the data moved into another frame is a cache, and answers a reading only where it gives what the record would."

**B is right, though by the third clause more than the one B quoted.** "No placement's data is repeated" reads, in its sentence, as a statement about the recipe. `[placement.frame]` is the one that settles it: the record is the source's data plus a motion, and the flattened copy is a cache. `[assemblies.document]` says what an assembly *means*, one body, and does not say that each copy's data must be stored again. So a mesher, a viewer or an exporter may read the placed sources and never the flat copy, with no ratified text changed. What the text would not allow is a new assembly type in the kernel, and sharing does not need one. I withdraw my claim.

## 4. What remains at 10,000 pairs that only a blank form solves

After every ordinary fix, and with sharing: **nothing that needs a written form.** What remains is all on the holes:
- **Build time of the host:** 10,000 taps cut, each trimmed at its mouth. This is acceptable only if a trimmed screw wall inherits its certificate.
- **Flank data and STEP bytes for the holes**, which no copy shares. An exporter that writes each thread as its core cylinder, and says so in the file, solves the STEP half. That is a blank form at one output; it should be defined as I defined it (what the tool removes at every spin), so that it is principled and not ad hoc.

## 5. Order, and which risks less

- **Always modelled first, blank later: nothing to undo.** The blank form is one more slot on the thread's form, and a tool's core is defined from its numbers.
- **Blank first, cut later: also nothing to undo**, but it builds a plain cylinder with a name, which can be written today, and defers every hard part.
- **Always modelled first risks less.** If the measurement goes badly, the fallback is a small addition. The reverse order learns nothing.

**Which measurement settles which point:**
- *1,000 copies of the spring* (gather, census, index, a frame): how urgent sharing is. It does not decide question 2.
- *Many plain holes in one plate:* the floor for a host's build, threads or not.
- *Not in the cloud run, and the decisive one:* B's second experiment, a screw wall's certificate after the mouth is trimmed. If trimming forces the general walk (56.7 s on the spring, per PR 8913), always modelling fails at one thread, and I return to cut-or-blank.
- A second trigger: if one tapped hole still costs more than about 50 ms to build after the fixes, 10,000 take eight minutes, and the blank form earns its place.

## 6. Final answer on question 2

**Always modelled; a picture, and an export that says so, may be coarser. 65%.** The remaining 35% is the trimmed-hole certificate and the cost of a host with thousands of tapped holes.

## 7. The questions left for Ev

1. Is a thread always real geometry, with only a picture, or an export that says so, allowed to show it as a plain cylinder?
2. Is it acceptable that this holds only if two measurements come out well (a tapped hole keeps its thread's proof after its mouth is cut, and a part with thousands of tapped holes builds in minutes), and that otherwise a thread gains a written "blank" form?
3. Is a thread a solid that you place and subtract, as the PR proposed?
4. May the sweep take its motion in more than one form, a helix first and a path with a roll later, as one operation?
5. May a document read any named value from another document that it pins, and may the program ship standard tables that way? (Asked once, in PR 10202.)
