# Designer C: what a rounded file states about its corners and edges
## Recommendation
**One rule, two decisions.** The rule: *a file states its topology exactly and its numbers to ε_in, and it states a
body by its surfaces. Import builds, at ε, the body whose surfaces are the file's (moved only by a reported heal that
reads Zero at the file's band) and for which the file's topology holds. A printed curve or point that the surfaces and
the topology already determine is not a second statement of where the edge or corner is. It is evidence of two things
only: that it lies on each thing the file puts it on, within ε_in, and which piece or which corner is meant.*
- **Decision 1 (cases 2 and 3, one decision): a printed vertex or edge curve is held to the surfaces it is stated on,
  each at ε_in, and to naming one corner or one piece of their section; never to its distance from what is built.**
  Reason: that distance is ε_in divided by the sine of the angle the surfaces meet at, a number the file nowhere
  states, so a test on it refuses sound files and adds nothing the two real tests do not already give. `likely`, close
  to `sure`.
- **Decision 2 (case 1): that the surfaces around one stated vertex share its point is a relation the file states, so
  healing makes it exact; and a class of relations is solved jointly by the least move, so that whether it heals never
  turns on the file's order.** Reason: the vertex is in the file's topology, which is stronger evidence than the
  tangencies and common axes that healing already infers from values alone; and a corner of four is a state native
  bodies reach only with the surfaces concurrent within ε (`[tolerance.boundary]`). The first half `likely`; the form
  of the solve `likely`, with a defensible alternative (below).
- **One question or two.** They are one question in principle and two for Ev: decision 1 is how step 2 of `[import]` is read and needs no new
mechanism; decision 2 widens what import may move.

## The premise, checked
- **Confirmed.** `build_vertices` places every vertex through `file.agree_at(v, Reading::VertexBuilt, moved)`, which
  passes only Zero at the file's band, so a built corner more than ε_in from its print refuses (case 2). `own_piece`
  (its doc comment) reads a printed curve "within the file's band of both walls", with a second cap where the section
  is in closed form: "inside the file's band's escalation of it too: a curve farther off a known section than that is
  a miss, however small the angle" (case 3). The healing catalogue (`snap.rs` module doc, `SnapRelation`) has coaxial,
  tangent, axis-normal and one locus, and nothing for a vertex (case 1).
- **Correction 1: the framing "what a printed vertex is evidence of when the run is finer than the file" puts cases 2
  and 3 in the wrong place.** They do not come from ε < ε_in. A vertex within ε_in of three surfaces that meet at sine
  0.24 stands up to several ε_in from their corner at any ε. The cause is that the code measures a printed thing
  against a *derived* thing. Only case 1 is truly about ε < ε_in.
- **Correction 2: what the issues are evidence of.** (a) Nothing in the importer says which of the file's numbers are
  statements in their own right and which restate others; every printed value is compared with its built counterpart
  by one distance test. (b) Healing is a list of pairwise closed-form constructions anchored by file order. It cannot
  express a relation among four surfaces, or two relations on one surface. Case 1 is the third row that says so, after
  `a-snap-class-whose-solve-moves-a-surface-twice-refuses` and
  `a-relation-the-snap-catalogue-does-not-make-exact-refuses` (a cylinder tangent to three planes, a fillet with a
  coaxial partner).

## The semantics
Terms. *Primary statement*: a number of the file that nothing else in the file determines (a face's surface; a curve
that lies inside one surface, such as a seam; the place of a vertex along a carrier where the surfaces leave it free).
*Restatement*: a printed value that primaries plus topology determine (the curve of an edge between two surfaces; a
vertex its surfaces fix). *File's band*: the three-armed reading at (ε_in, K·ε_in): Zero, in band, apart.

What ε_in means in the file is a coincidence distance: two items nearer than it are to be taken as incident. So what
the file says of a vertex is "this point is on these curves and faces", and of an edge curve "this curve is on these
two faces". Neither says "this is within ε_in of the exact crossing". `[import]`'s opening sentence already has it:
import "reconstructs the intensional descriptions the extensional data *satisfies*". Data satisfies the description
"the section of S₁ and S₂, this piece" when it lies on S₁ and on S₂ within the tolerance and names the piece. That is
also the native meaning: `[edges]` says of two surfaces that barely part, "every curve in it lies on both to within ε,
so the pair and a point name no one of them", and that the stated place "is no claim that the part fixes the place".
Decision 1 is that sentence at ε_in.

Why surfaces are primary and not points. Derivation runs one way (`[one-way]`): surfaces, then edges, then vertices,
and step 2 already says no printed value becomes a cache. I checked the opposite reading honestly: a printed point is
the *best-conditioned* number in a rounded file (its error is the last digit, while a plane's is the last digit times
its lever, then divided by the sine). So a fit of the surfaces to the printed points would often land nearer the
writer's model. It loses because the file declares one ε_in for everything, so no number is stated better than
another; because it moves every surface of every coarse file where nothing requires a move; and because a face's
record would stop following the file ("Records follow the file").

What "a body the file does not state" then means, given that the shared gate certifies validity at ε: a wrong piece, a
wrong corner, or a surface moved by more than Zero at the file's band. Those three are the refusals that must stay. I
do **not** claim the built body is within O(ε_in) of every other reading as a point set: a thin wedge's tip moves by
ε_in over the angle. That spread is the file's own, since it printed the two planes to those digits.

## Decision 1 as a final state
- **True afterwards.** A vertex its surfaces fix is built as their corner. Its printed point must (i) read Zero at the
file's band against every surface around it, and (ii) name that corner alone: no second corner of the same surfaces,
and no other vertex of the model, lies in the region the print admits. An edge between two surfaces the same: within
the band of both, and one piece proved (what `own_piece` and `crossing_on` already prove). The move from print to
built is reported in metres (`VertexBuilt`, `CarrierBuilt`) and decides nothing.
- **Refuses.** A print that misses a surface it is stated on (the file's contradiction); one in band (the file's
ambiguity); two corners or pieces the print does not tell apart (ambiguity, as `Crossing::Ambiguous` today); and
surfaces whose crossing itself is not definite at the file's band over the edge's run (`Reading::PlanesCross` and its
kin), which is the tangent case and belongs to healing.
- **No cap on the move.** The vertex row asks for "the move below the escalation of the file's band (10 ε_in today)",
and `own_piece` holds the closed-form arm to the same. I would drop both. Ask what breaks without it: nothing that the
other guards do not catch. A point within ε_in of surfaces that definitely cross is within ε_in over the sine of their
corner by geometry, so the cap tests the *angle*, and refuses a sound file at 0.05 rad that it accepts at 0.2. The
bound that follows from the rule is relative to the feature: the crossing is read definite only where sine times the
faces' run clears the band, so the move is already less than the run over K. I could not find the cap's reason stated
anywhere; if one exists it should be written as the principle it serves. `likely`; the cap is the one point where the
row's proposal and mine differ.
- **Worked example** (the vertex row's). ε_in 1e-7; printed vertex 0.97e-8, 2.98e-8 and 0.74e-8 m from a wall, a plane
and a cone whose normals have determinant 0.16. Today: the corner is built 1.628e-7 m from the print and the import
refuses "the file's statements miss each other". Under the rule: each of the three distances reads Zero, the corner is
the only one within reach, the vertex is the corner, and the ledger reports a move of 1.628e-7 m. A print 1.5 ε_in off
one surface still refuses.

## Decision 2 as a final state
- **True afterwards.** Where more than three surfaces (or fewer, where they do not fix a point) are the faces around one
`VERTEX_POINT`, and they share a point at the file's band and not at ε, the surfaces move so that they do, each move
read Zero at the file's band over its faces and reported, every relation of the class re-read at ε afterwards, and the
body gated as always. Certification is not loosened: the vertex is within ε of every surface or the import refuses.

**Why healing and not the alternatives.**
- *Refuse (today).* Coherent, and every file of few digits with such a corner is lost at any ε finer than its print:
  20 of 20 wedge files, 102 of 144 cone-hole refusals.
- *A vertex allowed off a surface by ε_in.* A per-entity tolerance; `[tolerance]` forbids it, and the brief does.
- *Two corners of three joined by a short edge.* It is what four generic planes are at ε, but the file states one
  vertex, and which way the short edge runs would be decided by rounding: a guess.
- *Pass the surfaces through the printed point.* Simple and uncoupled, but a printed value becomes built geometry, and
  a plane with four such corners cannot meet four printed points at ε.

**Which surface moves: two coherent states.**
- **S1 (my lean): one joint solve per connected class, over every relation in it, by the least move.** The catalogue
  becomes a closed list of *relations* (what exact means for each: coaxial, tangent, axis-normal, shared vertex), and
  one solver makes a class exact. No order enters, so renumbering a file cannot change the body or whether it imports.
  It closes the two older rows as well. A plane with several such corners, the row's own question, is the ordinary
  case and not a special one. It changes ratified text: "a symmetric construction keeps the earlier record" (Ev's yes
  to decision 3 of PR 7074, 2026-11-18, on agent-written text, per `work/importgate/log.md`). I would keep file order
  for the *discrete* choice it was ratified for with `[topo.one-record.kept]` (which of several records of one locus
  is the one), where nothing continuous can decide, and drop it for continuous moves. Later text leans the same way:
  the one-record unit was built so that "the outcome must not turn on the file's order" (log, PR 8221), and
  `[import.revision]` says a file's numbering "is the order in which one writer printed". Today's means of "least"
  needs a metric; the farthest a point of the record's faces moves is the one `SnapMove` reads.
- **S2: keep anchored constructions, add one for the shared vertex** (the later record moves onto the corner of the
  earlier three). It keeps PR 7074 as ratified. It leaves possible what should not be: a later plane asked to meet
  more corners than it has freedoms refuses though the class is solvable, and whether a file imports still turns on
  its order, which the anchor row already records as a defect.
- **Feasibility**, apart from the ranking: S1 is a real solver (the older rows are cost H). S2 can land first and S1 replace
it without changing what the clause says, if the clause states the principle (jointly, least, order-free) and marks
the anchored constructions as today's means. Both decisions are reversible: decision 1 is a reading.

## Text I would change in `[import]`
- **"Two tolerances"**: add the rule in the first paragraph above, and say that "Healing may move geometry by up to
  O(ε_in)" is about the surfaces healing moves; an edge or vertex built from them stands from its print by as much as
  the angle makes of that, reported.
- **Step 2**: for "having verified that the file's curve lies within ε_in of it", write "within ε_in of each surface
  the description names, and names one piece of their section"; add the vertex sentence the row asks for (`[import]`
  has none today): a printed vertex is held to the surfaces around it, each at ε_in, and to naming one corner of
  theirs.
- **Step 3**: add the shared vertex to the relations; under S1, replace "a symmetric construction keeps the earlier
  record" by the least joint move, and keep the sentence on several records of one locus.

## Confidence and what the orchestrator needs
- **Not checked**: I ran nothing (no build allowed). That the guards of decision 1 exist as proofs rests on the doc
  comments of `own_piece` and `crossing_on`; the vertex row says a corner given by a root "is not asked for a second
  one today, and would have to be". I did not read the review file on `origin/importgate/review-two-bands`, so "cause
  C is the same" is the brief's claim, not mine. PR 12479's text I know only from the brief and the code.
- **Assumed**: a relation among the faces of one vertex is the only stated many-surface relation. The corner row also
  says "more than two a line"; an edge has two faces, so I read that as two collinear edges meeting at a vertex, which
  the shared vertex covers. Worth confirming on the wedge files.
- **Off the question**: the opening paragraph of `crates/step-import/src/lib.rs` still says "Edges still carry the
  file's parsed carrier as their cache", which its own step 4 ("No curve or point the file printed is a cache")
  contradicts: a stale sentence, for a row in `work/importgate/`. The wording "the file's statements miss each other"
  for `VertexBuilt` blames a sound file; under decision 1 that refusal no longer exists for this cause.
