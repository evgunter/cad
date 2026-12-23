# Designer A: answer to Ev's reply on the thread PR

**Short answer.** We cannot get away with always modelling at 1,000 fasteners today, and at 10,000 not even after the ordinary fixes. So a thread should have two forms picked by one written choice: *cut* (the real helical walls) and *blank* (the part before its grooves are cut). That does not change my answer on question 3. On question 1, Ev's framing and ours fit together: start with the screw, and it becomes the helix leg of the general sweep. On question 4, one mechanism serves fonts and thread tables, and PR 10202 should ask for it in general. Confidence: likely throughout, unsure on the numbers marked estimated.

## (a) Performance

**What is measured, and what is not.** No thread exists in the tree, so every thread-specific number below is an estimate. The measured numbers are for plain parts, and they already decide a good deal.

| Stage | Plain cylinders | Real threads | Source |
|---|---|---|---|
| Evaluate one fastener document | milliseconds | one fit and certificate per flank; unknown, paid once per distinct size (20) | estimate |
| Evaluate a part with N holes, each a placed cutter subtracted in turn | 100 holes: **47 s**; 50: 7.9 s; 25: 1.7 s | each tap adds about 6 many-turn faces where a drill adds 1, and the cost is in re-checking every face after every cut, so several times worse | measured, release, `work/perf/a-chain-of-cuts-re-checks-the-whole-body-at-every-cut.md` (open, P0) |
| Instantiate | every copy is copied into one aggregate body, moved (`Framed::graft_into`, `Assembled::graft_finished`); its verdict is carried, not re-derived (`Assembled::keep`). 641 solids: 162 ms, growing as n^1.3 | the same path, but each copy carries its own flank nets: about 100 KB per 20-turn thread, so 200 MB at 1,000 pairs and 2 GB at 10,000 | gather measured, `work/perf/assemble-gather-is-the-cost-after-the-census-filter.md`; bytes estimated from 13 quintic spans a turn |
| Contact census | 161 solids, 966 flat faces: 9 ms release, 313 ms dev; linear after the BVH filter | each bolt in its hole gives about 8 flank pairs that `backstop_face_proximity` cannot part, so 8,000 "could not look" findings at 1,000 | census measured (`docs/perf-data/rebuild-latency/`, PERF-12); the pair reading is from the code, last round |
| At-rest checks | 981 ms dev on the heat sink | where the census does decide an overlap, the check intersects the two copies (`checks/at_rest.rs`); thread against thread is the hardest boolean there is, once per bolt | measured for plain; not run for threads |
| Mesh at the viewer's 0.1 mm (`scene::INITIAL_DELTA`) | an M6 shank: 26 triangles | a 20 mm M6 × 1 thread: about 2,100 to 3,100 (13 chords a turn × 20 turns × 4 helical faces); about 80 to 120 times the plain face | my script, from `mesh::sizing::sagitta_step` and its angular cap |
| Draw and pick | 1,000 pairs: about 0.1 M triangles | 1,000 pairs: 4 to 6 M; 10,000: 40 to 60 M. The viewer aims at 1 M (`scene::TRIANGLE_BUDGET`) by coarsening the tolerance for the whole picture | counts estimated; budget from the code |
| Save | the recipe only | the same: "M6" and a length | `[recipe]` |
| STEP | small | each flank is a B-spline of about 1,000 control points; about 0.25 MB a thread, 0.5 GB at 1,000 pairs | estimate; I did not check whether the writer shares geometry between copies |

**A known mesher fault makes the triangle count worse today.** A six-turn helical wall meshes 26 times under its tolerance (`work/tesslane/a-long-helical-wall-meshes-far-under-its-delta.md`, open). Until that is fixed, a thread could cost tens of thousands of triangles.

**What breaks first, and at what count.**
1. **Building a part with many tapped holes: at about 25 to 50 holes in one part.** This already breaks for plain holes cut one by one. A plain hole has a way out (draw it as a loop of the profile: 100 holes in 0.69 s). A tapped hole, as a placed tap, has none.
2. **The picture: at about 200 to 300 threaded pairs.** Past the 1 M budget the viewer coarsens everything. At 1,000 pairs the tolerance goes to about 0.5 mm, the depth of an M6 thread, so the threads turn to mush and so does the rest. At 10,000 the picture is useless.
3. **The assembly's checks: at any count, in kind.** Every meshed pair is a finding nobody can settle, or a boolean per bolt.
4. **Memory and gather: at about 10,000.** Plain parts already take seconds there (162 ms × 15.6^1.3 ≈ 6 s, extrapolated).

**Ordinary engineering or a change to the design?**
- Ordinary, and each is already a tracker row or a named unit: the chain of cuts, the reading of two threads on one axis, the mesher fault, the gather's growth.
- **Not ordinary: sharing one copy's geometry among its placements.** `[assemblies.document]` says an assembly's evaluation is "one kernel `Body`" and "the kernel has no assembly type". Drawing 20 meshes 1,000 times, or storing 20 sets of flanks, needs copies that stay copies. That changes ratified text.
- **Inherent, whatever is fixed:** real threads cost about 100 times the triangles and far more bytes on the faces they replace. Every mature system reached the same conclusion, which is why cosmetic threads exist.

## (b) Having both

Always modelling cannot be got away with, so here are the coherent ways to have both.

| Way | What the body is | Who decides | Says one thing once? |
|---|---|---|---|
| **1. A note on a plain face, beside real threads** | whatever was written: plain, or cut | the author, by which statement they write | No. Switching means deleting one statement and writing the other |
| **2. One thread, with a written choice of form** (recommended) | *cut*: the helical walls. *Blank*: the part before its grooves are cut | the author, through a variable that every thread in the document can read | Yes. The thread is said once; one variable says which form |
| **3. One thread, and whoever evaluates picks the detail** | two bodies for one document | the reader: an assembly, the viewer, an export | Yes, but a document is then no longer one model (`[pure-model]`). Names of flank faces exist in one body and not the other, so a mate or a selection can break by changing a setting |
| **4. Always real in the kernel; only the viewer simplifies** | always cut | nobody | Yes. It fixes the picture alone, and leaves the build, the checks, memory and STEP |

**Why 2, and what "blank" means exactly.** The blank form of a thread tool is *what the tool removes at every spin*: for a tap, the cylinder at the thread's minor diameter (the drilled hole); for a die, only the allowance off the shank. Four things follow.
- **The body has a true meaning.** It is the machinist's blank, drilled and turned but not yet threaded. It is not a part that says M6 and is something else: the document says "M6, as blank".
- **It contains the cut part**, and differs from it by at most the thread's depth. Mass is over by a known amount. Clearances are on the safe side.
- **The start angle stops mattering**, as it should for a thread nobody models.
- **DESIGN's sentence comes out as written.** A blank bolt (6 mm) in a blank hole (4.917 mm) overlaps by the thread's depth, and "the thread inside the nut is an interference finding that an assertion quiets".

Stated choices that change topology are what the recipe's charter provides for (`[recipe]`: structural parameters are "stated, not emergent"), so this is no new kind of thing.

**What a person sees.** A print or a STEP export of a document with blank threads should say so, as a lint finding (`[intent.checked]`). A library bolt is blank or cut by its own document, because an instance evaluates at its own parameters; an assembly cannot ask one bolt document for both. That is the weak point of 2, and it is where 3 would be right.

**What would show I am wrong, early.** Build one flank fit and place 1,000 copies of it. If a 20-turn flank is under about 10 KB, the gather stays near linear, and the viewer can draw a repeated source once, then always modelling holds to about 1,000 and the blank form is only needed past that.

## (c) Question 3 is unchanged

I still recommend the thread as a placed solid that is subtracted, at about 70%.

- **The blank form is cleanest there.** A tool has a core, and subtracting the core is an ordinary subtraction. As a statement about a face, the blank form is a node whose output equals its input plus a mark that nothing reads.
- **One fact now leans the other way.** A placed tap pays the chain-of-cuts cost per hole, in either form. A statement over a set of faces, on holes drawn as profile loops, would not. Every placed cutter has this cost today, and its row is P0, so I do not rest on it. If that row cannot be fixed, the statement on faces gets stronger.

## (d) Question 1: the general sweep and the screw

**They are the same design at two levels.** The ratified `Path` already works this way: "a line leg is an extrude, an arc leg a revolve" (`[variables.kinds]`). Each leg is built by its own exact rigid motion. A helix leg, held to its axis, is a screw. So "the helix as one of a family of ways of specifying the path, with custom logic for the helix" is what the path sweep is already built to be, and the screw is that custom logic.

**What each lets an author write.**
- *Only the general form:* a spring with straight lead-in legs; a ribbon that twists along an arc; a twist whose rate changes; a tapered pipe thread (a helix on a cone, which is no rigid motion).
- *Only the screw, unless the general form grows a slot:* a profile that stands in the plane through the axis, as a thread's does. A path sweep sets its section square to the path.
- *Both:* the spring, the turning square.

**What a general roll law needs in order to be certified.** The wall must be described by something the kernel can evaluate exactly, so that a fit can be proved against it.
- The least-turning frame has a closed form only on a line, an arc, a helix and a planar path. Along a general space curve it is the solution of a differential equation. That is why the station sweep "chooses the roll at `f64`", and it is what lets it stray.
- So a certifiable general sweep is: legs of line, arc and helix, with a roll that is none, held to the leg's axis, or a stated rate; or any path with a frame held to a stated axis. A free spline path with least turning needs a certified solver for that equation, which is separate and hard work.
- Only true screws get the two bonuses: one span's proof covers every turn, and the sections with coaxial faces are known in advance. The rest are certified span by span and intersected by search.

**Does starting with the screw close anything off?** No, it leads there. The wall's description, its fit and its certificate are what a helix leg needs. If the general sweep later says everything the `Screw` node says, the node becomes one written form of it or is retired; nothing is released, so that costs nothing. I would start with the screw.

## (e) Question 4: a reference to standard data

**One mechanism serves both: a document reads a named value from another document that it pins.** PR 10202 proposes exactly this for a font, and says "fonts and nothing else until something needs more". The thread table is the something.

- **What "M6" is:** a reference to a row of a table held by a document, at a pinned version. Changing M6 to M8 changes the row. A revised standard is a new version, and moving to it is a recorded edit (`[assemblies.pins]`).
- **Why a document and not a table compiled into the kernel:** thread standards are an open family (metric, unified, pipe, trapezoidal, a company's own), they get revised, and people will want their own. That is data.
- **What ships:** the kernel carries its standard documents (the ISO tables, the line font we draw), addressed by their pins. A part that reads one builds anywhere the kernel is, with no folder.
- **Where they differ:** a font is opaque bytes read by a library. A table is small typed values, which a document's variables can already hold. The clearance letter is a rule of the pitch (for `g`, 15 + 11 P micrometres, by my memory of ISO 965), so it is an expression in that document.

**This changes what PR 10202 should ask.** Its first question should be whether a document may read a value from another pinned document, with fonts and thread rows as the first two kinds, and whether the kernel ships such documents. Asking for fonts alone would have Ev rule twice on one thing.

## (f) What needs Ev

1. May a thread have two forms chosen by one written setting, *cut* (the real helical walls) and *blank* (the hole drilled and the shank turned, grooves not cut), with a warning when a blank one is printed or exported?
2. Is it acceptable that the author of a part decides that, so a library bolt is one or the other and an assembly cannot choose per copy?
3. Is a thread a solid that is placed and subtracted, as before (still recommended, still close)?
4. May we build the screw as its own tool first, to become the helix leg of the general sweep, with the screw tool then folded into it or dropped?
5. May a document read a value from another document that it pins, for fonts and for standard tables alike, and may the kernel ship such documents?

**Plain, to show but not ask:** the performance rows (chain of cuts, the reading of two coaxial threads, the mesher fault, the gather); the measurement in (b) before much is built; that sharing geometry between copies would change `[assemblies.document]` and is not proposed here.

**What would change my mind:** on (a) and (b), the 1,000-copy measurement above. On (c), the chain-of-cuts row proving unfixable. On (d), a real need for a twist along a spline path, which would make the frame's certification the first unit. On (e), Ev wanting standard data fixed in the kernel, like units.
