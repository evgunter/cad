# A thread is a solid turned by a screw motion

## Recommendation

**1. One new motion answers both open questions: the screw.** A *screw motion* turns about an axis and climbs along it in proportion; its *lead* is the climb per turn. A section carried rigidly by a screw gives the thread, the square-wire spring and the square that turns about a straight path. No path is written, and no sweep gets a frame option. Confidence: sure for the kernel, likely for the document form.

**2. A threaded rod is one wall-by-wall construction, not a groove cut from a cylinder.** Cut an ideal thread square to its axis. The outline is one closed loop: a crest arc, a root arc and two spirals. The thread is that outline, extruded while it turns.
- Single-start with flat ends, it has 6 faces, 12 edges and 8 vertices at any length.
- It needs no boolean, no self-overlap check and no surface coaxial with another. So the probe lane's result does not decide whether a rod can be built. It decides chamfers and bolts.

**3. A thread is always geometry.** One node holds the numbers a person writes. There is no "cosmetic" switch.

**4. A tapped hole is the part minus a placed thread**, as every hole is today (`docs/MIRROR-DESIGN.md` P6).

## Premise check

- **"The section must hold its angle to the axis", as a sweep's frame.** The need is real, but it is not a frame law. In all three cases the author means the motion, not a path plus a rule for rolling about it. `[sweep.frame]` stays as it is, for a rod bent without twist.
- **"A helix in the document" is not needed.** The screw is written by axis, lead and turns. A `Path` stays planar. That serves `projectbox`, one of the four stops in PYDOOR's G2. The other three are one body, `twisted_duct`, along a twisted cubic, and that still needs a 3-D path.
- **"The cut" is avoidable for the rod.** For a hole with no pilot it meets only the plate's planes.
- **"Cosmetic first, since it may defer the rest."** It defers nothing: a plain cylinder can already be authored.
- **Export is missing from the row's list.** Its "done when" says "export", and the STEP writer refuses every fitted surface (`Surface::Approx`, `crates/step-export/src/writer.rs`).
- **The register is stale:** `docs/KERNEL-VERBS.md`'s helix row now says "any number of turns", not a half-turn limit.

## What the author writes

**The general node, `Screw`:** a profile, an axis, turns (or an angle), a signed lead (the sign is the hand), and how the section stands. The last is a family of forms (`[recipe.forms]`):

| Form | For | Note |
|---|---|---|
| holds the axis (axis in the profile's plane) | square-wire spring | a rectangle's inner and outer faces are exact cylinders, which is literally "keeps a face to the axis" |
| square to its path | round-wire spring | a round wire is round only in this plane. An ellipse drawn in the axial plane misses by about 8 µm on the tour's spring (my calculation) |
| square to the axis | the square that turns as it rises | the same square at every height; it can never overlap itself |

In the first two forms, a coil that meets its next turn, or a section that crosses the axis, refuses.

**The thread node, `Thread`:** a form, a length, a hand, and starts (default 1). It outputs a body and its axis. Like `Tube`, it exists so that the numbers given are the numbers held. A person has no other way to write the spiral outline.
- The form is `Metric { major diameter, pitch, allowance }` today. A one-pitch outline drawn by the author (trapezoidal, ball screw, worm) joins when wanted. Both lower through one reading.
- Derived, never stored: triangle height `H = (√3/2)P` and minor diameter `d − (5/4)H`, 4.917 mm for M6 × 1.
- The standard's table is library sugar. `metric("M6")` writes `d = 6 mm` and `P = 1 mm` as variables. The word "M6" is not stored beside them, since the two could disagree.

**Allowance must be written, by the sugar or the person.** At the basic sizes, a rod's and a hole's flanks are the same surface. ISO 965 reads a bare "M6" as class 6g outside and 6H inside. The sugar should follow it: 26 µm off the rod's diameters, 0 on the hole. This is the largest metal the class allows.

    rod  = thread(metric("M6"), length = 20 mm)
    hole = part − place thread(metric("M6").internal, depth) at the hole's axis

**In an assembly**, a bolt advanced by `x` must be turned by `x/P` turns to mesh. A person writes `spin = turn · (x/P)` with today's values. At any other spin the interference finding is true.

## The geometry that is built

- **A segment parallel to the axis sweeps an exact cylinder.** Crest and root are `Cylinder` faces.
- **A flank is a described fit:** `Surface::Approx` with a second description, `Screw { generator, axis, lead }`, beside `Offset`.
  - The description says what the wall is. The fit is certified within ε of it, or the build refuses. So a thread cannot stray and say nothing, which is what Ev objected to in the bottle.
  - Every span of the fit is a rigid screw image of the first, so one span's bound proves the wall at any length, up to the rounding of the images.
  - Textbook error constants give, for M6 at ε = 1e-9, about 59 cubic or 13 quintic spans a turn. At 1e-12, about 332 or 40. Not measured in the kernel.
- **Every edge of a standard thread is known in advance.** On a straight flank, use the turn angle and the distance along the generator as coordinates. A plane square to the axis, a coaxial cylinder and a coaxial cone each cut it in a *straight line* there. So these edges take the structural selector of `[edges]`, with no marching and no missed-loop search.
- **The flat-ended rod needs no trimming at all.** With height as one coordinate, all four sides of each wall are rows of it, as in a loft.

**What it asks of the kernel's pages:**
- *An edge may wind more than one turn.* The pcurve gate refuses more than one period (`AzimuthPeriodExceeded`), and `crates/geom-brep/README.md` says an edge's span is at most one. On the edge side that rule closes an ambiguity of *periodic* carriers, and a helix's carrier has no period. The chart already "never wraps" (C4), so the rule should be limited to periodic carriers. I have not checked that every reader of a multi-turn cylinder face (point-in-face, mesh, area) then works. This is the main kernel unknown.
- *STEP writes a described fit as a B-spline.* The writer refuses today because AP214 cannot say "within ε". But the file states a length uncertainty, and the writer already fits spirics as splines. The refusal is one rule applied to surfaces and not to curves.

## Alternatives, as final states

| Alternative | Why it loses |
|---|---|
| **A sweep takes a frame law** (minimal rotation, fixed to an axis, twist rate) | Three facts (path, law, axis) must agree to say one motion. A helix path plus "hold to the axis" states the axis twice. It keeps a fitted path under the thread. It is the right answer only for a twist along a *curved, non-helical* path, which nobody has asked for, and it can be added later |
| **`Revolve` gets a rise, `Extrude` gets a twist** | Defensible, and close. The kernel construction is the same. It splits one motion over two nodes, and the round-wire spring fits neither without a lean. Easy to reverse |
| **Exact `Helix` and `Helicoid` kinds** | `[surfaces]` gives a kind to a swept locus that a line meets in closed form and a plane cuts in an existing curve kind. A helicoid fails both, and has infinitely many sheets, so no single-valued residual. The gain, an exact surface, is only ε |
| **Groove or ridge swept by `Screw`, then a boolean** | Same solid, but every rod then depends on the hardest section: coaxial, many turns, seams at the core. It stays available for odd shapes |
| **`Thread` as sugar over other nodes** | Only possible through that boolean. The document would hold a helper profile and three nodes, and the thread's own numbers would be derived ones |
| **Cosmetic flag on the node** | One node would mean two solids, and mass, clearance and export would all be wrong while the document says "M6" |
| **Cosmetic as the default** (most CAD tools) | It exists for drawings and speed. There are no drawings here. A viewer may draw a thread cheaply without the body changing |

**The honest case for a note:** a shop often wants a plain 5.0 mm bore marked "M6". That is a real need, and it belongs with drawings or annotated export. It would be a statement about a *plain* face, never a mode of `Thread`. Not now, since nothing would read it.

## What needs Ev, and what is plain

**Needs Ev:**
1. A section turns by a screw motion, written as such, and sweeps keep their one frame law. This settles CARVEREST's row. It adds a sentence to `[variables.kinds]` on what a sweep reads.
2. A thread is always geometry, with no cosmetic mode. The text on "the thread inside the nut" changes with it: it is an interference where the thread is left out or not in phase, and clears where it is modelled and in phase.
3. STEP writes a described fit within the file's stated uncertainty. This also frees shelled lofts, so EXPORT could ask it alone.

**Plain, to show but not ask:**
- the flank as a described fit (`[surfaces]` and O2 already decide it; O2 names a blend as the next description, and this comes first);
- the one-turn rule limited to periodic carriers, unless its provenance shows that Ev chose it;
- `Thread` as a node, its form family, sizes in library sugar, and 6g/6H;
- a tapped hole as a subtraction.

## Units

| # | Unit | Size | Needs |
|---|---|---|---|
| 1 | `Screw` description: fit, certificate, re-derivation at rest | H | |
| 2 | Edges and cylinder faces that wind many turns: rows, point-in-face, mesh, measure | H | |
| 3 | Kernel `thread` with flat ends | M | 1, 2 |
| 4 | `Thread` node, Python, metric sugar | M | 3 |
| 5 | STEP for described fits (STL should follow the mesh) | M | Ev 3 |
| 6 | Plane × flank as a structural section; tapped hole in a plate, through and blind | M | 3 |
| 7 | Kernel `Screw` in its three forms, node, Python; `projectbox`'s spring moves to it, with the two-spring demo cell | H | 1, 2 |
| 8 | Coaxial cylinder and cone × flank: chamfered ends, undercuts, a pilot hole wider than the minor diameter, bolts as `head ∪ (thread ∩ turned blank)` | H | 3, probe |
| 9 | Viewer tools for both nodes | M | 4, 7 |

This is a program of its own, not one row. Units 1 and 2 can start together.

**Smallest honest version: 1 to 5.** An M6 × 1 rod in one call, flat-ended, that exports. Unit 6 completes the row's "done when".

*Not yet, and said so on the page:* a run-out that fades as a die leaves it (the thread stops flat at a shoulder), rounded roots, and tapered pipe threads, whose motion is not rigid.

**LATHE's row** (`a-fitted-sweep-strays-from-its-path-and-says-nothing`) should take the same rule: a wall says what it is, and its fit is certified to that. Unit 1's loop is reusable there, but nothing here waits for it.

## Confidence and gaps

- **Sure:** the prism structure and its counts; straight-line edges on a flank against coaxial planes, cylinders and cones; the STEP refusal; the one-period gate.
- **Likely:** the fit's cost; `Screw` as one node.
- **Unsure:** unit 2's true size. Mesh cost also needs watching: `work/tesslane/a-long-helical-wall-meshes-far-under-its-delta.md` reports a six-turn wall meshed 26 times finer than asked.
- **Not checked:** no code was run. I did not establish whether an interval lane can carry the new fit; a scalar with no fitting lane refuses (`ApproxLaneUnsupported`).
- **Provenance not found:** the checkout is shallow, and my history search for the `[surfaces]` kind rule, the nut sentence and P6 did not finish. Find those before the `[ev]` PR says whose words they are.
- **Ev's words on record:** on PR 9154, Ev suggested "always a square cross section but rotating" might come "through a different tool". `Screw` is that tool.
