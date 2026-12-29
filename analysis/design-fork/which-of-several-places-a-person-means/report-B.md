# Designer B: saying which of several places is meant
## Recommendation
**Where a name fits several places, the selection also says which side of a plane the place is on. The plane is one
that the part's author made, or one built from things they made.** For the rods: "this corner, above the plane through
rod A's axis and the middle of rod B's end". The program works out which planes tell the places apart, writes the
statement on a click and shows it in words. The person can change it. The part itself is not changed.

*Why:* a name says how a thing was made. Two places made alike differ only in where they are, and today a selection has no
word for *where*. A split has one, since a read of one half says where, but it costs a change of the part. This is that
statement without the split. It is about one place and never about its siblings. So a cut or a new twin can make it refuse,
and cannot move it.
## The premise, checked
- **The brief's question is right, and its cause is one level down: a selection is `Vec<StableName>`** (`var.rs`, `Select`),
  so there is nowhere to put an answer. "Refine the reference until one candidate remains" (`sentence.rs`,
  `REFINE_THE_TIE`) is the advice today, and no reference can follow it.
- **The click does not refuse; what uses it does.** `hit.rs`'s `entity_name` returns a tied name with no word that it is
  tied. The refusal comes later, from the tool or the evaluation. The tie should be met at the click (sure, by reading).
- **Most of what is needed exists.** `PoseDef` builds planes from faces, axes and points, `PoseDef::Carried` takes one to a
  copy, and `pose_distance_sign` decides a point's side with a margin. `select_where` can ask the question already, and a
  tie that it tells apart is refused as "mixed".
- **It has been offered to Ev once.** PR 3523's body names "a declared datum-side discriminator" as an optional follow-up,
  "the only per-candidate choice the designers could ground covariantly". It was never put as a question. Ev's remark on
  12283 is the first sign that it is wanted.
- **Some ties are only gaps in the names**, where what the author made does tell the two apart (tracker row
  `a-bosss-two-outside-touch-vertices-tie-though-their-faces-differ`). Those are cured in the names. This is for the rest.
## The design
**Stored.** `Reference { name, sides }` replaces the bare name in every place that holds a selection: a selection variable,
a paint key, both ends of a `Rebind`. `sides` is a set, usually empty, of `(plane, half)`. The plane is an ordinary read of
a pose variable, and the half is the one that a split's read uses. Names and the name table do not change: the table goes
on saying "tied", and no operation reads a side.

**What it means.** Take the places that the name fits *as made* (12283's rule, so later cuts have no part in it). Keep those
that lie wholly on every stated side. A corner lies there by its point, an edge or a face by the whole of itself. Then:

| Places that are kept | Answer |
|---|---|
| one, and the body has it | it resolves |
| one, and the body does not | `Vanished`: "the place you mean was cut away by *Block*" |
| several | `Ambiguous`, with offers |
| none | `Vanished`: "no such corner is on that side now" |
| a side is within the tolerance band | refuses, naming the plane |
| the plane is gone | the read is unresolved, as any read is |

A selection whose name fits one place needs no side, and is offered none. If it states one, that is read the same way.

**Who writes it.** The program computes the offers: the sets of sides that hold the picked place and no other, each tried
on the part before it is shown (DESIGN `[intent.checked]` asks that of a finding's edit). The order is fixed:
1. planes that read only what the tied name cites, so that no later cut can take them away;
2. a plane that is in the document before one that must be built (a frame through an axis and a point; two planes' cut);
3. fewer sides before more;
4. then the order in which the author made the things read.

- **In the viewer**, a click on a tied corner selects it and fills in the first offer. The chip reads "corner of rod A and
  rod B, **above** [plane through rod A's axis and rod B's end]". The plane is drawn, the other places are shown as ghosts
  (one that was cut away says by what), and the bracket opens the other offers. Going on with the tool commits it. So
  there is **no extra press**, and nothing is stored that was not shown.
- **In a script**, the library fills in nothing. The pick and the refusal both carry the offers as values, and the script
  writes `corner.on(plane, above)`. A mixed `select_where` returns the same offers in its refusal.

**Is this a live query?** (PR 286: "answered once and kept".) No. The name still picks the thing, and is a lookup. A side only
says which of equals, as reading one half of a split does, and that is allowed today. It never gathers things, and never turns
one answer into more. On PR 11176 Ev parted the two cases: if the author "actually said something amounting to" the
description, following it "seems right". Here the words are the author's, seen and accepted, so following the plane is right.
**On PR 11426:** the program proposes and the document holds what was accepted. No answer turns on an unseen pick.
## The cases
1. **Rods, one corner left.** The ends' own planes do not help, since both corners lie level with them. The plane through A's
   axis and the middle of B's end holds both axes, and one corner is on each side.
   - The block grows over it, or moves to its side: refuses, "cut away by *Block*". The block is taken away: it still
     resolves, to the same corner. Today it would be tied.
   - A rod is turned about its own axis, moved along the other, or tilted about the line through the two corners: it holds.
   - A rod is tilted or moved so that the axes no longer meet: the rods do not touch there, and it refuses.
   - **The limit:** turn B half round about that line in one edit, and B's end is on the other side, so "above" is now the other
     corner. The statement is still true as written, and the selection has moved without a refusal. See alternative 1.
2. **Both corners there.** The same statement and the same click.
3. **Shaft and cross hole.** Four places need two sides: toward this end of the shaft (from the hole's axis), and toward this
   mouth of the hole (from the shaft's axis). With one end cut off, two are left and the statement still has both sides,
   since the lost ones count. Both planes are built from the shaft and the hole, so no cut removes them.
4. **Several on one side of everything drawn.** Planes that can be built are offered as well as those that were drawn, and
   sides combine. For a straight edge through a ring, the name already says enters or leaves, so one plane through the ring's
   axis finishes it. If no set works, it is case 7.
5. **A tied edge or face** is on a side only if all of it is. The two halves of a symmetric cut are told by the plane of
   symmetry. If a plane crosses the picked piece later, it refuses. The existing `PlaneDistance` will not do for these: it
   reads an edge or a face at its carrier's origin, a point that the kernel picked.
6. **Copies.** A selection made inside a part goes with every copy, since it is part of how the part is built. One made on a copy
   states a plane of that copy (`Carried`), so it moves with it. In a pattern's binder it is written once and reads the
   member's own plane. A mirror's copy needs a plane read off the mirrored body. Paint stated on a source shows on its copies, as now.
7. **Nothing tells them apart.** No offer is made. The person sees both places and "Nothing in this part tells these apart.
   Make a plane between them." The plane is a datum: it adds a line to the document and changes no body. It is theirs, named
   and movable. The program does not make one itself, since its position would be a number that nobody meant. Two corners at *one
   point* (a pinch) are out of reach of any plane. The refusal says so, and the cure is in the names.
8. **The refusal:** "This corner's name fits 2 places: this one, and one that *Block* cut away. Say which you mean: ▸ above
   the plane through *Rod A*'s axis and *Rod B*'s end ▸ make a plane between them." On a stored selection, pressing an offer
   writes it there.
9. **Who reads it.** Dimensions, assertions, fillets, sketches and paint all hold the one `Reference`, so all behave alike. A
   fillet of a tied edge names its band by that edge, so two such fillets in one step tie, and a selection of a band states a side too.
## The alternatives
1. **Keep a witness**: store the values at the time of the click, and follow the place as they move to today's, as
   `[sketches.drawing]` does for a sketch's solutions. *The closest rival*, and the only one that survives the half turn in case 1.
   It lost on three counts. An inserted step or a re-pointed input gives no path to follow. It refuses for events on the way
   (B passing parallel to A) that neither part has. And the person can neither read nor correct what is stored. A sketch needs
   it because nothing else says which solution is meant; here the author's own geometry can. If the half turn proves common it could be added.
2. **Put the side in the name, for everybody.** The kernel would choose the plane, which is a pick, and every downstream name
   would grow and change with it. PR 3523's designer B wrote it there; the reference is the better home, since a side says what a
   person meant and nothing about how the thing was made.
3. **"The nearest to X", or "the first along the edge".** One plane fewer to build, but the answer depends on the siblings: a new
   place that is nearer takes the selection in silence. A side makes the same event a refusal.
4. **"The corner at the end of that edge", or "of that face".** It reads well and would reach a pinch. It lost because the
   neighbour is usually tied too, and a cut can remove it. The set of statements can take it later.
5. **"The one that is left".** It is today's behaviour, and 12283 has just ruled it out.
6. **A candidate's number, or the clicked point.** A number is storage order (PR 3523). A point is stale once a size changes.
7. **Leave it as it is, and split the part.** Coherent, and it means the same. It lost because saying where should not need
   two new bodies and a re-pointed reader.
8. **Ask on every click instead of filling in.** One more press each time, and it buys nothing, as the statement is on screen
   before it is committed. Defensible, and trivial to change later.

**Against the clauses.** `[loud-failure]`: every change but a swap of sides refuses. `[one-way]`: one kind of reference, one plane
type, one word for a side. `[determinism.equivariance]`: a side turns with the part. A reflection that swaps the two places
swaps "above" too: that is the residual which the clause allows and asks to have written down. **Reversible:** `sides` is one
field, and a document without one means what it means now.
## For the orchestrator
- **It needs 12283's build first or with it**: the places as made, and which of them each cell of the body came from. Neither is
  at hand where a name is resolved. That is the large part of the work; the statement itself is small (likely).
- **Also needed:** "is all of this edge or face on this side of a plane", as one reading. I found no public one in `topo::query`.
- **Unchecked:** nothing was run. Whether a host can state a plane that only a part's inside holds: `[placement.placement]` says
  that a copy carries its source's poses, and I did not confirm it in the code for an instance.
- I did not read PR 12283 itself, to stay clear of others' answers, and rely on the brief for it.
- **Off the question:** `entity_name` handing out a tied name unmarked deserves a row even if this design is refused.
## Closing
- **Answer:** a selection whose name fits several places also states which side of an author's plane its place is on; a click fills
  that in and shows it, a script writes it, and it refuses when that place is gone or no longer told apart.
- **Argument:** the places differ only in where they are, and a side says that of the one place in the author's own terms, so no cut
  and no new twin can move the selection (only the plane passing over both places in one edit can).
- **Confidence:** likely on the whole; sure that it belongs beside the name and not in it; likely on sides over a witness; unsure
  how often the first offer is the one that a person would choose.
- **Framing:** accepted, with one correction: what is missing is a place in the reference for the answer, and the tie has to be met at the click.
- **Ratified text: yes**, in four places (all current means of the tie rule that PR 3523 approved, or of PR 286's §4):
  - `names/README.md` N2, "Verdicts and ties", the last bullet: "**A tie is settled by saying where.** A reference may state, beside the
    name, which side of a plane its place is on, for as many planes as it takes. It then means the one place, as made, that lies wholly on
    all of those sides. Where the body no longer has that place, where several lie there or none, or where a side is in the band, it
    refuses. The planes are poses of the document, so they are what the author made or built, and the kernel offers those that tell the places
    apart and stores none unasked. A feature that tells the places apart settles it too, and so does a `Rebind`. There is no choice by
    number, because a candidate's number is storage order and nothing the author wrote." In the bullet above it, "Today that is a read of
    one half of a split" gains "or a side that the reference states".
  - `names/README.md` N5, the repair for `Ambiguous`: "state a side, `Rebind`, or a discriminator".
  - `docs/SELECT-DESIGN.md` §4: "A GUI's selection is the value a recipe stores, a list of references: each a `StableName`, with the sides
    that say which place is meant where the name fits several." DESIGN `[operations]`, "Selections": "by `StableName`" gains
    "and, where that fits several places, by the side of a plane".
