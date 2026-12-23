**Thread fork, reopened: designer B**

**Recommendation**
- **2. Always model the thread.** Performance does not rule it out, on one condition: the kernel must know that a thread wall is a screw. Read as a general fitted surface, one thread is already too dear.
- **3. Unchanged:** a placed solid, subtracted.
- **1. One sweep operation.** The helix is one of its ways to state the motion, and it keeps its own exact logic.
- **4. One mechanism:** a named value read from a pinned document. Fonts and thread tables both use it.

Confidence: always model 80%, placed solid 70%, one sweep 75%, one reference mechanism 60%.

No builds, no bench runs. "Measured" means recorded in the repo. "Estimated" is my arithmetic, from a throwaway script at `/tmp/claude-0/s/247852690265/scratchpad/threadB.l99a/all.py`. The mix is 20 sizes: M2 to M16, lengths 2d and 4d, 19 turns on average.

## (a) Performance

**What copies share.** A part is evaluated once per pin, and its copy is that body under a motion (ASSEMBLY.md A2). A moved finished body keeps its verdict (`FinishedBody::moved_by`), and a product carries its arrivals' tier 3 (`validate_assembled`). So 1,000 bolts cost about 20 bolt evaluations.

Three things are not shared:
- The product is one flat body. `gather_into` grafts each copy's data in, moved.
- The picture is one flat triangle list, drawn with instance range `0..1` (`gpu.rs`).
- **Tapped holes are not copies.** Each is separate faces in its host, so 1,000 holes in one plate share nothing.

| Stage | Plain | Real threads | Basis |
|---|---|---|---|
| Self-overlap certificate, one part | not looked up | **56.7 s** for the tour's 6-turn round-wire spring, as a general spline wall; a 19-turn thread is likely worse | measured (PR 8913). The gate is not on main yet; EMBEDGATE is landing it |
| Contact check, one bolt in its hole | decided, I believe | up to about 8 "could not look" findings per pair: 8,000 at 1,000 | read from `backstop_face_proximity`; count estimated |
| Gather | 162 ms at 641 small solids, growing as n^1.3: about 0.3 s / 6 s at 1,000 / 10,000 solids | same shape, plus the splines: 0.1 to 0.4 GB / 1 to 4 GB | first figure measured; rest estimated |
| Graft sweep (debug assertions, still on in release) | 32 s at 3,200 cubes, quadratic: about 3 s / 5 min | at least the same | first figure measured; rest estimated |
| "Is a bolt inside its host?" | bolts × host faces if one host holds them all | same, about 3 to 4 times the faces | read; I found no box tree in `solid_contain.rs`; untimed |
| Triangles at the opening δ of 0.1 mm, bolt and hole | 103 | 3,850 (37×) | estimated, ideal mesher |
| Same, 1,000 / 10,000 pairs | 0.1 M / 1 M | 3.8 M / 38 M | estimated |
| Rebuild the drawn scene (every hide or focus change) | 6 / 64 ms | 0.24 / 2.4 s | 62 ns a triangle measured; rest estimated |
| Picking | small | tables shared by face for unmoved copies; holes are not | read |
| Saving | recipe only | recipe only | by design |
| STEP, holes only, 1,000 / 10,000 | small | 0.13 to 0.63 GB / 1.3 to 6.3 GB at a 1 nm fit; from 0.04 / 0.4 GB at 1 µm | estimated |

The triangle counts assume the mesher sizes a thread ideally. On the tour's spring it draws about 450 triangles a wall-turn where about 17 would do. Most of that is the spline's own cuts, so the ratio may not carry to finer δ. It is a warning, not a factor to apply.

**What breaks first, in order**
1. **At one thread: the self-overlap certificate.** The carry that EMBEDGATE is building still re-asks any face an operation trims, and a tap's walls are trimmed at the hole's mouth. At about a minute each, 1,000 holes would take most of a day.
   - **The fix belongs to the design:** a screw wall is stored *as a screw*. It cannot meet itself exactly when its flat cross-section does not, which is a 2D check. A trimmed piece inherits the answer. Volume is section area times length.
2. **At one bolt in one hole: the contact check says "could not look".** The fix is the lane already agreed, two coaxial threads of one lead compared in one half-plane. Bolts at the same relative pose could share the answer.
3. **At about 260 pairs: the viewer's one-million-triangle budget.** Coarsening cannot rescue it. Every turn keeps at least about 7 pieces, so past about 470 pairs the coarsest mesh is still over budget. Plain cylinders reach the same budget near 9,700 pairs.
4. **At about 1,900 pairs: one position buffer passes 256 MB**, which I believe is the graphics library's default limit (from memory, not checked).
5. **Between 1,000 and 10,000: graft sweep, gather, containment.** Plain screws hit these too.
6. **STEP**, for holes.

Items 3 to 5 are ordinary engineering:
- draw one mesh per source with many placements;
- choose δ per copy from its size on screen;
- let a mesh be coarse *as a body*: once δ exceeds half the thread's depth, a smooth tube is within δ of the thread, and an honest picture;
- keep the product as a list of placed sources, which `[placement]` already asks for ("no placement's data is repeated");
- store one turn of the fit and repeat it.

The graft-sweep row says its fix goes to Ev first, whatever happens here.

## (b) Ways of having both

| Way | What the body is | Who decides | Fault |
|---|---|---|---|
| 1. Always modelled | the thread everywhere: mass, clearance, STEP, print | nobody has to | needs the work above |
| 2. Never modelled, thread is a note | a cylinder; mass, clearance and print are wrong | nobody | can't print; a clearance answer is about another shape |
| 3. A switch on each thread | depends on the switch | author | two bodies for one statement, and a mate can join a real thread to a plain hole |
| 4. A light/full mode on the document or assembly | depends on the mode | whoever opens it | the same document has two masses |
| 5. **Always modelled; each output may ask for less** | the thread, always | whoever draws or exports | none in the document |

**I recommend 5, which is 1 with the coarsening named.** δ is the precedent: it changes the picture, never the model. STEP could later offer "leave threads as cylinders", with the file saying so. I would not build that until someone needs it.

An author who wants a plain hole draws a plain hole. That is a different part, truthfully stated, and needs no feature.

**What makes me fairly sure:** every cost that grows with count is a missing share or a missing index. The cost that doesn't grow with count has an exact answer for screws.

**What would show I am wrong, before much is built:**
- Place 1,000 copies of the tour's square-wire spring (6 turns, 4 spline walls) and time gather, census, index and a frame. It exists today and needs no thread code.
- Prototype the screw certificate on one tapped hole, *after* the mouth is trimmed. If trimming forces the general walk, always modelling fails.
- Cut 1,000 plain holes in one plate and time the chain. That bounds the host's cost with no threads at all.

If the second fails and can't be repaired, I would fall back to 3.

## (c) Question 3

Not changed. A statement on a face makes a light version trivial, since the plain face is already there. That matters only under 2, 3 or 4. Under 5, a thread tool knows its own form, so an exporter could still swap in a cylinder. The earlier reasons stand: a thread's start angle, and one thread running across several faces.

## (d) Question 1

**Yes, one general form is the better final state:** a section carried by a motion, with a family of ways to state the motion. This changes what the PR said ("the sweep keeps one frame law").

- **Helix**: an axis, a lead, a length, and how the section stands.
- **Path with a roll**: a path, and how the section turns along it. The default is today's law, which adds no twist.

**Only a path with a roll can write:** a bar twisted along a bend, a handrail that stays upright, a twisted strap, a cable's strands round a curve, a spring whose pitch closes at its ends.

**Only a helix form can promise exactly:** crests and roots that are true cylinders, one turn's proof serving every turn, the 2D self-overlap check, exact volume, the coaxial contact lane. The custom logic Ev imagines "later on" is what makes threads affordable, so it comes first.

**What a general roll needs in order to be certified:**
- a law with bounded derivatives, stated along the path's length and joined smoothly or refused;
- the no-twist frame held at every scalar (today a *Not yet* in `[sweep.frame]`);
- a fit bound for each piece;
- the general self-overlap walk, at spring-like cost.

**Order.** Starting with the helix leads to the general form if it is stored as *a form of the sweep's motion* from the start. As a node of its own it would have to be migrated. One rule keeps it one way: a constant turn about a straight axis is always written as a helix. The kernel reads the form as written and never guesses it from numbers.

## (e) Question 4

A reference to standard data should be **a named value in a document, pinned by content**. "M6" would be the value `M6` in a thread-table document, holding 6 mm and 1 mm. A font is a value in a font document.

**One difference:** a thread table is tiny, public and wanted by everyone, so the program should ship it as a document that always resolves. A part that says M6 then builds wherever it is sent. Fonts need the "hold a cut-down copy" option because they are large and personal. Threads don't.

- **Gain:** a house table (inch threads, bottle necks) is just another document, with no change to the program.
- **Cost:** shipped tables must keep every version ever pinned.
- **The alternative** is a fixed table in the program, like the unit table. It is simpler, and right if nobody will want their own threads. That is my main doubt.
- `Metric{d, P}` stays for a thread in no table. It is a definition, not a copy.

**Effect on PR 10202:** its two questions stand. Its limit, "fonts and nothing else until something needs more", should go, because thread tables are that something. Its first question should cover any named value from a pinned document, with fonts as the first use.

## (f) What needs Ev, and what is plain

**Needs Ev**
1. May the sweep take its motion in more than one form, a helix first and a path with a roll later, as one operation?
2. Is a thread always real geometry, with only pictures (and perhaps exports) allowed to be coarser?
3. Is a thread a solid you place and subtract, as the PR proposed? (Performance gives no reason to change it.)
4. May a document read any named value from another pinned document, and may the program ship standard tables that way? (Asked once, in PR 10202.)

**Plain**
- "M6" is a reference: Ev has said so.
- The helix keeps its own exact logic.
- The viewer and gather work is ordinary engineering.
- The three experiments in (b) come before the build.
- The PR body should admit that threads today would be slow at *one*, not at thousands.

**What would change my mind:** the trimmed-hole prototype failing (2, and then 3); no real wish for non-helical rolls (1); no wish for house thread tables (4).