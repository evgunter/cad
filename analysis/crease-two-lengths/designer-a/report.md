# What makes an edge a crease, where part of it is within the band 

## Recommendation

**An edge's class is read from two lengths of the whole edge, and from nothing else about it.** Let the *margin* at a point be how far the faces part there (sine times arm), signed by side. Let **P** be the most the faces part on the convex side anywhere on the edge, and **N** the most they part on the concave side. Each is an ordinary length against the ordinary band (zero up to ε, decided past 10ε):

| | N within ε | N undecided | N past the band |
|---|---|---|---|
| **P within ε** | tangency | undecided | concave crease |
| **P undecided** | undecided | undecided | undecided |
| **P past the band** | **convex crease** | undecided | changes sign (PR 10571's vertex) |

Where the margin is small (at an end, between the ends, both), for how long, and at what order it leaves zero are not asked.

**One exception, for the body and not the sign.** Where the faces are *folded* (outward normals opposed, one lying over the other), a stretch short of the band is conceded only if it runs from an end of the edge and the margin rises from that end until it is past the band. A folded dip between the ends leaves the edge undecided, and the body refuses.

The reason: this is the sentence Ev approved on PR 9884 ("its faces part decidedly on the convex side and are nowhere more than ε on the concave side"), with nothing added. The dependence on cutting comes entirely from what the code adds: an "approach" that stops where the cover first *decides* a crossing. Where a cover first decides something is a fact of the cover. The most the faces part is a fact of the edge.

Confidence: **sure** on the two lengths, and that they cure both defects. **Likely** on the fold exception's form. **Likely** that `CreaseCloses` should go.

## Premise check

- **The question is about a concept that should not exist.** "At the ends, between them, or both" presumes the edge divides into approaches and a middle. No reader of the sign needs that division, and it is the unstable part. The two defects, the P1 loft row and the exclusion of dips are one matter.
- **Dips were excluded for want of a means, not on principle.** PR 9884's body told Ev: "The same principle says it is a crease if it comes back on the same side, so this refuses more than it must."
- **PR 10745 already lets a body stand with its class undecided**, so the loft could be made to build without this. It is still worth deciding: that seam *is* convex, a selection or a fillet should be told so, and the present rule cannot be stated without the cut.
- **The box/member difference is no false crease.** By PR 9884's rule the box is right and members 11, 13 and 15 are refused wrongly. So the cure is to accept more, not to refuse the box.
- **The square–circle–square seam dips flat, not folded** (the walls' normals stay aligned, by the row), so it reads a convex crease here.

## Why it is right

1. **Independent of the cut.** A piece only bounds P and N. Cutting finer tightens the bounds and moves neither number. An inserted knot can matter only within a rounding of ε or 10ε, or where the work cap is spent, and then the answer is "undecided", never another class.
2. **Alike for a box and its members.** Each entry is "every point is at most this" or "some point is at least that". Shown over a box, both hold of every member, on the same cuts, by bounds at least as tight. A member needs no more halving than its box.
3. **It repairs an argument the code already makes.** `contact_read` rereads at a longer arm and says a finer cut only adds crossings. That is false today (review A, m1), because an added crossing moves the approach's end. Here a longer arm can only raise the lower bound on P or N.
4. **It is `[tolerance.epsilon]` directly**: a reading is right where what it says is true of the geometry to within ε.
5. **Less code.** `Approach`, the order-0/1/2 read, `EndFactor`, `Ends` (but for the fold), the lean's special cases and the "touch beside a crossing is no turn yet" test all go.

**What I ran** (`d1/two_sizes.py`, `d1/fold.py`: python, stated forms, margins in ε, unit arm, no kernel code):
- The brief's five-piece example: the box and all of 8, 9, 11, 13, 15 read crease. My imitation of the approach rule reproduces the defect (11, 13, 15 open).
- 7,574 decided boxes, 6 members each: 0 differ. The imitation: 141 of 5,532.
- One random knot inserted in 20,000 covers: 0 verdicts moved, with or without the fold rule. The brief's degree-4 example is a crease both ways.
- 15,405 creases sampled densely: 0 false.
- The fold rule: 952 boxes read as a crease, 4 members each, 0 differ.
- Not modelled: norms, arms that vary by piece, rulings, symbolic scalars.

## Who relies on the class

*All read at 42b0fae60c7, none run.* The question for each: does it go wrong if a dip between the ends is conceded?

| Reader | Needs the dip refused? |
|---|---|
| **Check 4, legality of the body** (`topo::edge_wedge`, `validate::wedge_reading`) | **Yes, where folded; the one that does.** A crease verdict passes the edge. Two folded faces that close between the ends touch at a point that has no vertex to read it, and may pass through each other beside it. PR 10571 measured the like: a fold cut in two passes, though the body crosses itself. Where the normals agree the faces run on to opposite sides, and nothing is in doubt (PR 10745). |
| `Intersection` certificate of a curve *found numerically* | It needs the curve *located*, a different question: at a dip a second common curve may touch the edge. A spline is asked that by its own uniqueness tube. Between two analytic faces only the class is asked, so see "Open". |
| Fillet (`resolve_link`) | No. Its arms take constant dihedrals only. A future one along a varying dihedral must read its own band's width, at ends as much as at dips. |
| Glue (`rim_edges_convex`) | No. It needs "never more than ε inside the material", which is N ≤ ε. |
| Embedding, carrier arm | No. It signs each piece itself. At a dip it fails to sign, and tries another separator or refuses. |
| Embedding, `held_to_turns` | No, but it compares the class with a side read from an enclosure's sign, **with no band**. A sound lean below ε can then refuse as `TurnContradicted` (review B demonstrated the reading). True at an end too. It should compare only sides decided past the band. |
| Embedding, `closing_crease`, the lens and arc nodes | No. They read the class at a vertex, beside a tie that tier 3 keeps. |
| `Seam`'s second-order arm | Unaffected: a crease concedes no zero rate. |
| Describers, `classify_shared_rim`, marks | Class only. |

**Nobody needs the order at the end.** It was the means of trusting the sign near the vertex when the first piece could not be bounded. "Leans by at most ε" already says all that the class claims there.

**Why the fold test has that form.** "The first place it is past the band" is again a fact of the cover. "Rises from the end until past the band" is not: a point past the band followed by a rise stays past it, so a member that crosses earlier than its box still passes. It holds at a lens node, at a shallow cusp, and for PR 9884's edge A (−0.9ε, rising). It refuses a folded margin that wiggles inside the band, which is the safe side.

## `CreaseCloses` and `Tier3Facts::closes`: delete both

EMBEDCORNER's unit (Ev, PR 9909) needs three facts, and `closes` is none of them:
- **That the two faces share a tangent plane at the vertex.** Read at the vertex: it is the premise for calling the corners overlapping at all.
- **The shared crease's sign, to within ε.** That is `EdgeClass::Crease(turn)`, already kept.
- **The relative curvature's sign over the sector.** The unit's own reading. The crease's sign is not a substitute: a margin may leave the vertex downward, to −0.9ε, and then rise, so the curvature at the vertex can decidedly have the other sign. The unit must read its own sign, and refuse where the two disagree.

"Closed at this end" is a property of the vertex restated on the edge. Deleting it removes review B's MAJOR 1, the apex named closed on a spline carrier, and the raised decision counts. The tracker row names `closes` as the source of the sign and needs that sentence changed. The ruling (tier 3 keeps the side, the question reads it) stands.

## Ratified text to change

- **C7, `crates/geom-brep/README.md`.**
  - *A crease's sign is a claim about distance*: add that this is the whole of it, wherever on the edge the margin is small.
  - *An edge's ends…*: retire "read at the next order" and "a stretch between the ends leaves the class undecided". Keep that no decision reads the stretch's length, and that the last ε along the edge is the vertex's (both lengths are taken off it). Add the fold sentence.
  - *Stations*: a smooth station and a creased one do not disagree. Two decided opposite signs do.
- **DESIGN `[topology.conventions]`**: "Along one edge they meet as a convex crease, a concave crease or a tangency. Where that changes…" should say that the change is **of sign**. Read literally it puts a vertex where a tangent stretch becomes a crease, against PR 9884 ("how long … is read by nothing"). That place is known only to about ε over the slope, so no vertex could be put there.
- **DESIGN `[edges]`**, "definitely transverse at some stations and definitely smooth at others": keep it for a curve found numerically, and give its reason, which is that the curve must be located.

**Provenance.** The end's order is Ev's yes to PR 9374 question 4 ("this sounds good") on agent-written text, reworded under PR 9884 (`87007700a22`). So retiring it **needs Ev**. It is a means of the rule Ev then approved, not a rival to it.

## The alternatives, as final states

- **B. Concede only a stretch that rises from an end; any other in-band stretch is undecided.** The coherent form of today's rule, and also stable under cutting. The square–circle–square body could still build, as an edge without a class. It loses because, where the faces lie flat, no reader is served: a convex seam cannot be called convex, and −0.9ε is treated one way at an end and another beside it. **It is the fallback if Ev wants dips kept out**, and the recommendation contains it for folds, so moving between the two is a small change.
- **C. Keep the approach and fix its end** (at the first cuts, or by halving to a fixed depth). First cuts are knots, and a fixed depth is a piece length. It moves the dependence and does not remove it.
- **D. Leave it, and have a box log an escalation when it concedes a hump.** Cures the box and not the knot, and adds splits to certify what is already proved.
- **E. Concede folded dips too.** The simplest rule, but check 4 would pass a pinch that no one reads. It becomes right once check 4 asks a folded blade's thickness itself (`crates/topo/README.md`, "They oppose", *not yet* built). The exception then moves there, and the class is the two lengths alone.
- **F. Demand the right sign at every point, or cap the stretch's length.** Ev turned both down on PR 9884.

**Consequences to tell Ev plainly.** An edge exactly tangent for half its length and creased for the rest is a crease. So is one creased, tangent for a metre, and creased again the same way. The first already follows from PR 9884; the second is new. An edge that dips to −5ε is undecided. Reversible: nothing is stored but the class.

**Worked example.** Margins 100ε, −0.9ε in the middle, 100ε, normals agreeing. Today: refused as mixed if a station lands in the dip. Here: P = 100ε, N = 0.9ε, a convex crease. Tilting a wall by less than ε removes the lean, so it is the same edge as one with no lean. With the normals opposed: undecided.

## For the build

- **Prove P at points, N on hulls.** One value past the band settles P. Then halve only pieces whose lean is not yet within ε. With no such value yet, halve pieces that could still hold one, then those not yet within ε for the touch. My first sketch halved everything open, and the work cap made the answer depend on a knot.
- **`unread_throughout`** must stop only where a lean is undecided at a *point*, or it brings the cut back.
- **Over an open cut** (a pairing the edge may not hold), take N over both readings, and P only from pieces the edge surely holds.
- **Ask the whole-edge reader first** (likely). Where it proves a crease, an undecided station refutes nothing and need not be logged. That would end the doubled log (B 3) and the edge no drive can certify (B note 10), and the certificate's repeated reads. A station *decided* the other way still refuses as a contradiction.
- "Folded" is decided by the cosine: an in-band piece not decided to lie flat counts as folded. At an apex the margin rises linearly from the end, so it passes.
- Two guards need tests: the lean metered at the *greatest* reach (review A's mutant gave 26,074 false creases) and the contrary station.
- PR 10403 as written should not merge. Its tests of the lean, the cone and the cylinder pair carry over. Its rows that refuse a dip turn round where flat, and need folded twins.
- PR 10099's meter changes what the margin *is*, not this rule.

## Open, and what I could not check

- **A witness in a dip** (unsure): an analytic pair's `Intersection` is named by its mid-parameter point. If that lies in a conceded stretch, two branches may pass within ε of it. PR 10403 has this at a long approach already. I would require the witness itself to be past the band; file it.
- **The turn bound** carries a crease only between creased stations, so a dip on an edge no other method reaches stays undecided. Mark it *Not yet*.
- A closed rim has no ends, so a flat dip is conceded and a folded one is not. I did not trace the boolean's rim routing (`Transverse`) at such a dip.
- I did not establish that a valid body with a folded dip exists; the exception rests on the unread pinch, not on a body.
- PR 10868 (check 4's `Open`) is unmerged. I read its body, not its code. The two agree in meaning, and both touch check 4's fold.
- Not run: any kernel code. The reviews' figures are quoted, not repeated.
- Off the question: `held_to_turns` reading a side with no band wants its own row (EMBED).
