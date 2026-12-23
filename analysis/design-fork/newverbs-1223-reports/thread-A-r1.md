# Designer report: what a thread is in this kernel

## Recommendation (likely)

**A thread is a screw sweep, and the kernel should gain the screw as its third rigid sweep, beside extrude and revolve.** A screw sweep carries a profile by one rigid motion: a turn about an axis with an advance along it (a *lead* per turn). It has no path and no frame law. Extrude, revolve and screw are the only one-parameter rigid motions there are (Chasles), so the set is then complete.

A **thread** is a document statement on a cylindrical face that holds what was written ("M6 × 1", or pitch and profile). It lowers to a screw-swept groove subtracted from that face, as real geometry.

The same primitive answers CARVEREST's open question, as far as its two recorded needs go: both are screws, so no twist law on a path sweep is needed.

## Premise corrections

1. **"The section must hold its angle to the axis" is not a frame problem.** The row treats a thread as a path sweep along a helix whose rotation-minimizing frame must be overridden. A thread profile is defined in the plane through the axis, and it is carried by a screw about that axis. Nothing is transported along a curve. The row's first two prerequisites (a held frame, a helix in the document's path) fall away. (sure)
2. **CARVEREST's two needs are the same verb.** The spring whose wire keeps a face to its axis is a screw of the wire's section about the coil's axis. The square that turns about a straight path is a screw whose axis is the profile's normal. Neither needs the author to state "how a section turns". A twist rate along a general curved path has no recorded need, so I would not build it. (sure on the geometry, likely on not building)
3. **"A helical spline face against the coaxial cylinder" assumes the flank is an anonymous spline.** If the flank carries its description, its meeting with a coaxial cylinder is known in advance, not found by marching (see "The cut").
4. **`docs/KERNEL-VERBS.md`'s helix row names the gap as "no helix among the curve kinds".** No helix curve kind is needed: every helical edge is an intersection or a chart line, and its 3-D curve is a certified cache, as `[edges]` already says.
5. **The cosmetic question cannot defer the rest.** CARVEREST and PYDOOR need the screw whatever is decided about threads.

## The final state

### 1. The surface: `Approx` with a second description (likely)

A screw-swept wall is not a NURBS: the helix is transcendental. The kernel already has the right carrier. `Surface::Approx` is "a fitted net carrying the intensional description of what it approximates", with the certified bound on the face's slot (`crates/geom-brep/README.md`, O2, O3, O5). O2 lists "any other description" as *Not yet*, and `SurfaceDescription` has one inhabitant, `Offset`.

- Add `SurfaceDescription::Screw { generatrix, axis, lead }`, with chart `(s, θ)`: `s` along the generatrix, `θ` the turn, not periodic. The fit is certified to the run's ε against it.
- This is also the answer to what Ev called "pretty busted" on PR 10012. The station sweep fits through stations, strays between them (18 mm on the Klein loop) and says nothing. A screw wall is fitted too, but it states what it approximates and proves the bound. A thread must not be built on `sweep_body`: a rod's and a nut's flanks would each wobble differently.
- **Alternative, a `Helicoid` surface kind.** It loses by the ratified rule in `[surfaces]`: a swept locus earns a kind where a line meets it in closed form and a plane cuts it in a curve kind that exists. A helicoid fails both. Taking this route would mean changing that rule. It would give exact evaluation and exact coincidence of two flanks, but export needs a fit anyway (STEP has no helicoid), and only the straight-flank case would be covered.
- **Alternative, interpolate a helix and sweep with a twist.** That is today's stand-in with one more knob. It keeps the stray, and it has two laws for one path.

### 2. The sweep door (likely)

`sweep::screw_body(profile, axis, angle, lead)`, built as revolve is: one wall per run, the two caps being the profile at the start and at the end. Each cap is flat and blunt, as a partial revolve's is.

- **Axis forms.** A line in the profile's plane gives the thread and the meridian-section spring. The profile's normal through a point gives the turning square. The general case is one more slot, a tilt out of the plane; a wire spring whose *normal* section is square needs that tilt (equal to the lead angle).
- **Refusals, typed.** A section that reaches across the axis. A meridian section taller than the lead, so that turns overlap. A lead decided zero, which is a revolve and should say so.
- **Strut edges** (a profile vertex's helix) are the row that two walls share, as in a loft.

### 3. The cut (math sure, kernel plumbing unsure)

For a straight flank, in the flank's own chart:

| Other face | The section |
|---|---|
| coaxial cylinder | `s = const`: a helix, and a straight line in the cylinder's chart too |
| plane square to the axis | a straight line in the flank's chart |
| coaxial cone (a chamfered rod end) | a straight line in the flank's chart |

- These are **structural selectors** in `[edges]`'s sense: the curve is known, so it owes no transversality margin and no marching.
- **The missed-closed-curve guard of PR 10012 is answered from the description.** A screw surface whose radius is monotone along its generatrix meets a coaxial cylinder in exactly one helix, so no closed curve exists. That is one more stage under `[one-way.readings]`, in the same spirit as Ev's "of course it should care about the actual faces".
- Anything not coaxial goes to the general lanes, or refuses typed.
- **Unsure: a face spanning many periods of a periodic chart.** The crest land and the root strip are helical bands on a cylinder, 20 turns long for a 20 mm M6. The README says "a chart coordinate never wraps; it lives in the chart's cover", which suggests one face can do it. I did not verify that point classification, meshing and the lift handle it. If they do not, the options are to make them, or to cut each band once a turn; the second adds cuts that the author did not write. The measuring lane's numbers should settle this.
- **Unsure: shallow crossings.** A crest helix crosses the end rim at the lead angle: 3.0° for M6 × 1, and 0.6° for M30 × 1. Fine threads may sit near verdict margins.

### 4. What the author writes (needs Ev)

A `Thread` document node, not host-side sugar. `[recipe.forms]` says the recipe keeps the form that was written, and sugar that emitted profile numbers would store 0.866 P in place of "M6 × 1". The `Tube` node is the precedent.

- **It reads a cylindrical face.** That gives the axis, the diameter and which side the material is on. So external and internal are derived from the face's material side, not written as a flag (`[intrinsic]`).
- **A family of spec forms:** an ISO metric designation (diameter and pitch, with hand), or pitch and a profile.
- **A designation whose diameter disagrees with the face refuses, naming both numbers.** An M6 external thread wants a 6 mm face; an M6 internal one wants the 4.917 mm minor diameter.
- **Extent:** from a named rim, over a length or the whole face.
- **One call each** is then library vocabulary over it: `threaded_rod(spec, length)`, and a tapped hole as a drilled cylinder plus `Thread`. Rust, Python and the viewer get it through the document layer (LIBRARY-DESIGN L3).

### 5. Ends

- **Through a rim** onto a coaxial plane or cone: the sections in the table above.
- **Stopping part-way along the face:** the blunt cap. It is honest geometry, and it is what SolidWorks's and Fusion's modelled threads do. A real blunt start (the Higbee cut) looks like it.
- **Not built:** a tapered run-out, which is not a screw motion, and a relief groove, which the author can already write as a revolve.

### 6. Cosmetic or modelled (needs Ev; I lean modelled)

- **What other systems do.** SolidWorks, Fusion, Onshape and FreeCAD default to a cosmetic thread: a note on the face and a texture. Modelled geometry is slow in their kernels, drawings use a simplified convention, and machinists cut from the callout. Each also offers a modelled thread, wanted for printing. OpenCASCADE's own tutorial builds a thread from straight lines in a cylinder's chart, the same fact as the table above.
- **Why modelled here.** A cosmetic thread is a note with no geometry. Nothing in this kernel would read one today: there are no drawings and no annotation export. The body would also be wrong for mass, clearance and printing. So a note is code without a caller. It can be added later as a second realization of the same `Thread` statement, when something reads it.
- **The cost of modelled, to tell Ev plainly.** DESIGN says of a bolt in a nut that "the thread inside the nut is an interference finding that an assertion quiets". That stays true for plain-cylinder fasteners. With modelled threads, the census has no lane for two screw surfaces, and no mate ties spin to advance. So a threaded bolt in a threaded nut reports "could not look" or an overlap nothing can quiet, until those two things exist. Plain fasteners stay the assembly idiom meanwhile.

## What needs Ev, and what is plain

**Needs Ev:**
- Modelled first, cosmetic deferred (section 6), with the assembly consequence.
- CARVEREST is settled by a screw verb and not by a stated twist law. That adds a reading to `[variables.kinds]`'s `Profile` sentence ("a line and a lead") and re-points `[sweep.frame]`'s sentence on the spring.
- The `Thread` node and what a designation means (section 4).
- Blunt stops as the first run-out form (section 5), which could instead land as a *Not yet*.

**Plain:**
- `SurfaceDescription::Screw`. O2 anticipates a second description, and no ratified rule changes. Say so in the PR body.
- The fit's means, the refusals, the bindings, the demo cell, and the edit to KERNEL-VERBS.

## Units

1. **`geom` / `geom-brep`:** the `Screw` description, its fit and its certificate lane. The certificate type is named for offsets today.
2. **`sweep::screw_body`**, with measure, mesh and STEP for its bodies, and CARVEREST's comparison cell (the two springs, and the turning square).
3. **`Node::Screw`**, Python and the viewer. PYDOOR's projectbox row flips here if the tilt slot is in.
4. **Booleans:** the three coaxial sections, the guard's stage, and many-period faces. A thread can then be written by hand as `subtract(rod, groove)`.
5. **The `Thread` node**, the ISO table and the two one-call verbs. The NEWVERBS row closes here.
6. **Later rows:** a helix leg in `Path` (the screw is its natural leg, as a line is an extrude and an arc a revolve); the census lane and a screw mate; the cosmetic note; tolerance classes (6g/6H); the tapered run-out.

**The smallest version that is honest and useful alone is units 1 and 2.** It gives a certified helical solid, closes CARVEREST's question, and replaces the interpolated coil. It writes no thread yet.

## What I could not check, and what I assumed

- I ran nothing. I did not read `loft.rs` or `path_sweep.rs` beyond the README.
- I assumed ε = 1e-9 m and that a certified fit of a 20-turn flank is affordable. Neither is measured.
- The provenance of DESIGN's "thread inside the nut" line: `git log -S` shows only merge commits from 2026-12-19 on, which may be a shallow graft. I do not know whether Ev wrote it.
- Whether `Approx`'s "a question about geometry reads the fit" (O2) permits a structural selector that reads the description. `[edges]` suggests it does, but I did not find it stated.

## Off the question

- `a-fitted-sweep-strays-from-its-path-and-says-nothing` (LATHE, on `sectarms/orchestrator`) could take the same contract: a station sweep's wall as an `Approx` with a sweep description and a proved bound. That is its owner's call.
- KERNEL-VERBS's helix row should change with unit 2. Its "no helix among the curve kinds" points at the wrong fix.
- Nothing here came from memory; the session's memory folder had no notes.
