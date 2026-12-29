# Designer A: how a person says which of several places they mean

## Recommendation
**A reference to a tied name may say which place it means by a side of something
that the author made, and that is the only thing it may say.** The selection keeps,
beside the name, a set of *sides*: each is a pick of a plane (a planar face of the
body the selection reads; I would also admit a datum's plane) and one word, *beyond*
it (where its normal points, out of the material for a face) or *behind* it. No
number, no coordinate, no candidate index. The reference resolves where exactly one
of the name's places, counted as they were made (the rule of PR 12283), lies on
those sides by a decided margin, and that place is still in the body.

The reason: a tied place has no identity of its own, only its relation to something
else, and the only relations that are not the kernel's pick (`[intrinsic.contingent]`,
PR 11426) are to things the author made. A side is a sign and not an order, so it
reads nothing about the place's siblings (NS3) and cannot rank them.

## Premise check
1. **"Today the way through is a change of the part" is half right** (likely). A
   split consumes nothing (`[operations]`: reading is the only dependency), so a
   split added only to be read leaves the part as it was. What it changes is where
   the reference is *sited*: at the half, not at the part. A dimension can live
   there. A fillet, a sketch on the part and paint cannot, since each needs a cell of
   the part's own table (N5; N1 on paint). So the gap is narrower than stated: **a
   reference sited at the part's own read has nowhere to say its side.**
2. **What the issue is evidence of**: a concept nothing represents. N2 says a tie
   "ends where the reference itself says which place it means", but the one means is
   a by-product of an operation (a half), not a thing a reference can hold.
3. **It need not be a new kind of thing.** SELECT §1 has it: an entity's signed
   distance from a planar face of the body, decided (GS-Q6, the `sel_*` sites).
   GS-Q4 asks that atom of every candidate of a tie and refuses a mixture. The
   proposal keeps the atom on the reference and lets a mixture of *exactly one*
   answer. A split's half is the same statement, made by cutting.
4. Not checked: the counts; that as-made places carry geometry to classify (the
   jump's tracker row says that is not built); that no feature can take a reference
   sited at another read.

## The design as a final state
- **Stored**: in the selection (`VarDef::Select`), per name, `sides: set of (plane
  pick, Beyond | Behind)`. Empty for every untied name. The name is untouched (N1:
  no float, and a candidate's number stays out, PR 3523). The plane pick is a name
  like any other and fails by N5 like any other.
- **Who writes it**: the person, by a press on an offer; a script, `corner.beyond(face)`.
- **Resolution**, in order: a side's plane does not resolve → the reference fails
  with that plane's own N5 error, as a cascade. A place within the band of a plane →
  refuses, naming the plane. No place on the sides, or two or more → `Ambiguous`,
  with the count now and the offers. Exactly one, in the body → resolved. Exactly
  one, cut away → `Vanished`, citing the cut that took it. Downstream of the
  selection's read, the place is followed by the candidate identity that N4 already
  keeps, so the side is decided once per evaluation, at the reference's own read.
- **The offers**: the refusal lists every side, of planes that the reference's read
  can name, that holds the clicked place and no other. It is a set, in name order;
  the kernel recommends none. The viewer may group them by a fact: the faces of the
  cut that took the other places first.
- **Pressed**: click → the refusal → a popover with one button per offer, in the
  author's words ("the corner beyond the block's top face"). All places of the name
  are lit, cut-away ones as ghosts. With no offer: "place a datum between them".

## The cases
1. **Twin cut off.** The block's face F stands on the body between the two places,
   so one offer: *beyond F*. Block grows past the corner: no place beyond F, refuses.
   Block moved across: F is no face of the body now (or neither place is beyond
   it), refuses; **no jump**. Block removed: F's node is gone, the cascade says so,
   two places are offered. Rod turned about its axis: nothing changes. Moved along
   the other, tilted: holds while F separates the two, loud when it stops.
   *Left possible*: turn the block end for end so that F faces the other way over
   the other corner, and the selection is on the other corner. That scene is the
   mirror image of the first, so `[determinism.equivariance]` requires it of every
   covariant rule.
2. **Both there.** Usually nothing made separates them (the rods' caps lie parallel
   to the line through both). No offer; the step is a datum, or any feature.
3. **Cross hole.** After the end cut, each corner left is tied only with one that
   was cut away, and the end cut's face is between: one offer each. With all four
   there, a pair may need a plane that the part lacks: a datum.
4. **More than one on a side.** The set is a conjunction: two planes narrow four to
   one. Where no made planes do, no offer, and the person makes one. A side that
   leaves two is `Ambiguous` and says "2 places lie beyond F".
5. **Edge, face.** The same atom over the whole entity: all of it on the side. A
   plane that it straddles does not tell it, and is never offered.
6. **Copies.** The side's plane is a name in the same scope as the place's name, so
   the same mark (`OfPart`, `Member`) covers both: a statement made in the part or
   the member goes with every copy; one made in the host about one copy, with a
   plane of that copy, stays on that copy. A host's datum is the host's.
7. **Nothing tells it from its twin.** The person sees every place of the name lit
   as one thing, with the count, and "nothing in this document lies between these".
8. **The refusal.** Today: "is tie-marked: N equally-admissible candidates … refine
   the reference until one candidate remains", which names no step. Instead: "this
   corner's name fits 2 places: this one, and one that ⟨cut⟩ removed. Say which:
   ⟨offers⟩", or "…nothing you have made lies between them: place a datum".
9. **Uses.** One reference type, so a dimension, an assertion, a fillet, a sketch's
   seat and a paint key all take it; paint's side is decided at paint's read (N1).

## Alternatives, and why each lost
- **"The one that cut C left".** The behaviour Ev just refused: moving the block
  moves the selection in silence.
- **A candidate's number, or a rank by distance.** Storage order (PR 3523); a rank
  reads the siblings and swaps in silence when two distances cross (SELECT §2).
- **The click's point, or a datum the viewer drops at the click.** A value nobody
  wrote, in a frame, with an orientation that the viewer picked (PR 11426).
- **Sugar that inserts a split and re-sites the reference.** The reference leaves
  the part's read (premise 1), the whole body is cut to learn one sign
  (`[intrinsic.meaning]`, `[operations.local]`), the split can refuse for geometry
  far from the corner, and a cut-away twin is in neither half.
- **A relation to a neighbour.** A symmetry swaps tied things in clusters, so the
  neighbours are tied too; where one does tell, N2's qualifiers already read it.
- **Every SELECT atom, not only the side.** The general form; the stored type can be
  SELECT's own. Kind atoms never tell twins, so I would offer only sides (unsure).
  Better words alone, with a `Rebind` offer, fail: no name exists to rebind to.

## Tensions with rulings, stated
- **PR 286, "no live query in a recipe"**: a side is decided at every evaluation, so
  it is one, narrowly. So is a split's ON verdict, which N2 already names as the way
  out. It can never change *which name*, only which place of one name. Any stored
  statement must be re-read, since the frozen answer (the candidate) is storage
  order. I would keep SELECT's sentence and say this in N2.
- **PR 11176, a part stores only picks**: what is stored is two picks and one word.
- **GS-Q6, position from the body's own planar face**: holds for faces. A datum is
  not the body's; admitting it is the one extension I ask for, since otherwise
  cases 2 and 7 need a change of the part or a half.
- Easy to reverse: an optional field. It rests on as-made places having geometry,
  as the jump's fix does. Not proposed: a consumer taking a tie whole.

## Closing
- **Answer**: a tied reference says its place by a kept set of sides, each a pick of
  a planar face or datum plane with *beyond* or *behind*; it resolves where exactly
  one as-made place lies there, and the refusal offers every made side that does it.
- **Argument**: a tied place has no identity but its relation to something else, and
  only a thing the author made may supply it; a side is the existing decided
  selector atom, a sign that never ranks, so every change is loud except a
  mirror-image move that equivariance forces.
- **Confidence**: likely on the form; sure that survivor, number, rank and click
  point are wrong; unsure on admitting datums and atoms other than a side.
- **Framing**: not rejected, corrected: a split does not change the part; the gap is
  that a reference in the part's own read cannot say its side.
- **Ratified text changed** (names README, N2 "Verdicts and ties"; Ev's sign-off):
  - replace "It ends where … instead." with: "It ends where the reference itself
    says which place it means, by a side of something that the author made. The
    current means: the reference keeps a set of sides, each a planar face of its
    read, or a datum's plane, and *beyond* or *behind*; it denotes the one place, of
    those the name fits as they were made, that lies on all of them, and refuses
    where none or several do. A read of one half of a split says that half's side.
    A side is decided at each evaluation and can change which place a name means,
    never which name."
  - replace "A tie is repaired in the recipe, by a feature … already does." with:
    "A tie is repaired by a side on the reference, by a feature that tells the
    candidates apart, or by a `Rebind` to a name that already does."
  - N5 table, `Ambiguous`, repair: "a side, `Rebind`, or a discriminator". The
    refusal offers each side that holds the place alone.
  - SELECT §2, GS-Q4, add: "A reference that keeps a side is the exception: a
    mixture of exactly one is its answer (names README, N2)."
