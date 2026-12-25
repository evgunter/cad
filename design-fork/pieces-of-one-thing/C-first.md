# Report: a selection that carries over to one piece of what was divided

## Recommendation

**Fix the names, not the selection. When two pieces of one result lie along the same thing, each piece's name says which stretch of it the piece holds, by the stretch's two ends.** A name that cites a wall, a side or a member edge outright then claims that no other piece shares it. When an edit divides the thing, no piece can keep the undivided name, so the selection refuses.

- **Faces.** A `Borders` wall that two pieces of one face both meet is cited by each with the ends of its own stretch. A wall that one piece meets alone is cited as today.
- **Edges.** A seam, or an edge named for a `Merged` set, takes `Ends` whenever another edge of the finished body lies along part of the same line, *whatever that other edge is named*. Alone, it stays bare as today.
- **N1 stays as Ev approved it.** N2 and N3 change. No new resolver rule, and nothing new stored in a selection.

**Why.** Today a piece is told apart by a *set* (its walls, its side's constituents), and sets fail when one contains the other. The piece that keeps the whole set keeps the old name, and the other piece's smaller set is another name. So nothing ties, and nothing is said. Both reported shapes are this one fault.

Confidence: **sure** on the cause and on fixing the name. **Likely** on citing ends only where a wall is shared, against always (alternative 1).

## Corrections to the premise

1. **There are at least four shapes, not two.** I read these two in the code and did not run them:
   - **A `Merged` edge set.** Two flush member edges `m1`, `m2` make one edge, `Merged{m1, m2}`. A post in the same union then covers part of `m2`. One piece still lies along both and keeps the bare set name. The other is `m2` + `Ends`. In `emit_union::group_member_edges`, `Along::Set` is always `Lone::Whole`, while a member edge listed in a set is `Lone::Piece`. `emit_topo` does the same for `joined_sets`.
   - **A seam that runs partly along a member edge** (N2, "along member edges for part and a seam for the rest"). Divide it inside the member-edge part. One piece is then that member edge's piece, and the other is the only `Seam` left, bare, with the old name.

   A fix that groups seams with seams, as the filed row suggests, misses the second one. So the test has to be on the finished body's edges and not on their names.
2. **The face shape does not need an earlier *cut*.** An edit of the plate's own profile that draws the notch divides the land in the same way, because the slot sees the same input face (reasoned, not run). This rules out any answer that looks for earlier operations (alternative 3).
3. **It is not a resolver problem.** After the edit the table truthfully holds one row of that name. A person may also pick that very piece on purpose, and would store the same name. No rule at resolution can tell the two apart unless the name does.
4. **Faces already half-follow the rule.** `name_held_faces` groups pieces by shared *member faces* and not by equal names, which is why the wall in shape 1 refuses rightly. Seams are grouped by *equal* parent sets (`SeamKey` in both emitters). The edge half of this fix brings edges to the rule that faces have.

## The design

**Definition.** Two walls (or two seam sides) are *the same wall* when the faces hold a member face in common. So `Merged{T1, T2}` and `T2` are the same wall. This reads `HeldFace::holds`, which exists.

**Faces.** Let P be a piece of face F, with its divider walls as today.
- If no other piece of F meets a divider along wall W, P cites `W`.
- If one does, P cites `W` with each of its stretches along W, each stretch by its two end vertices.
- Suggested form: `Borders(set of WallCite)`, where a `WallCite` is a wall and a set of stretches, empty when the wall is P's alone. A stretch is best cited by the *name of the rim edge* there. Two pieces along one wall mean several edges on that seam, so those edges carry `Ends` already, and nothing is spelled twice.
- There is no cycle: edge names cite face *parents* and vertices, never a face's qualifier. Faces are only named after edges instead of before.
- It applies to a split's section faces too, which use `Borders`. It does not apply to an operand corner held as several vertices: a vertex has no stretch, and an edge cites it.

**Edges.** Let E be a seam or a set-named edge.
- A seam is *shared* when another edge of the body lies between two faces that are the same walls as E's two sides, respectively.
- A set is shared when another edge lies along one of its member edges.
- Shared: line + `Ends`. Otherwise bare.

### Worked examples

Shape 2. A is the slot's wall y = 2, and B its wall x = 4.

| | the piece | today | proposed |
|---|---|---|---|
| before | land 0..4 | `top/{A, B}` | `top/{A, B}` |
| notch in | 2..4 | `top/{A, B}` (**silent**) | `top/{A[notch … corner AB], B}` |
| notch in | 0..1 | `top/{A}` | `top/{A[plate's left … notch]}` |
| a hole bites the land's rim, not dividing it | land | `top/{A, B}` | `top/{A, B}`, holds |
| a second notch at 2.5..3 | 3..4 | `top/{A, B}` (**silent again**) | another end, so the name for 2..4 refuses |

Shape 1:

| | piece 0..2.8 | piece 3.2..4 |
|---|---|---|
| before (one edge, 0..4) | `Seam(top, Merged{T1, T2})` | |
| today | the same name (**silent**) | `Seam(top, T2)` |
| proposed | the same + `Ends` | `Seam(top, T2)` + `Ends` |

The old name is on neither, so it refuses.

### Why it catches the class

Suppose P is divided by something upstream of the operation that named it, and P1 keeps P's exact old name.
- Another part P2 must still touch the region that this operation removed. Otherwise F was already in two before it, and its pieces have other names.
- At least one obstacle that P2 touches divides F, or F would not be connected. So P2 cites a wall W, and W was one of P's walls.
- P1 has all of P's walls, so P1 and P2 share W, and P1 cites it by its ends.
- If P cited W bare, the names differ. If P cited W by ends, part of P's stretch now belongs to P2, so an end has changed.

The same argument holds for edges, with sides in place of walls.

It rests on two things. `Borders` has to cite the right walls, which PR 11085 and the *Not yet* rows under N2 are about. And the end vertices have to be told apart, which N2's sense and ties do. Where two ends share a name, that is a tie, and loud. **Likely**: I argued this and did not test it.

If the *operation's own* tools change by value, there is no canonical "same piece". The rule still refuses wherever two pieces share a wall. If one piece alone still meets all the walls named, the name holds, and I think that is right.

### Consequences

- **Some ties go away.** Two pieces along one straight wall have equal sets today, and tie. They now have different names, so each can be selected. An old selection still refuses, as `Vanished` and not `Ambiguous`. This likely settles the collar-and-groove poses of `two-pieces-one-curved-face-divides-tie-…` without reading neighbours that divide nothing. I am unsure of its other poses.
- **It can refuse when nothing was divided.** If a second piece arrives on a wall, or leaves it, the first piece's name changes. This happens between one piece and two, and never from two to three. One evaluation cannot tell that a neighbour *arrived* from that the piece was *divided*, so the choice is loud or silent for both (`[loud-failure]`).
- **A piece on a shared wall** is renamed when its stretch is trimmed upstream. Edge pieces do that already, and N4 on PR 10961 states it.
- **The message.** Extend `border_delta` to compare walls first and stretches second. When several current pieces lie along the walls that a gone name cites, say "it is divided", and offer those pieces. Today the rung declines when two are equally near.
- **Reversible.** It is a naming rule. Saved names of pieces on shared walls stop resolving, loudly.

## Ratified text to change

Provenance:
- N1's "where it is divided … the name does not resolve": Ev approved the rule on PR 10510, and said of edges "a shortened edge can keep its selection yes". **Keep it.**
- N2 per-face naming and `Borders`: agent text, PR 6381, Ev "looks good!".
- N3, a seam's side: agent text, PR 5279, Ev "that recommendation sounds good!".
- `Ends` on a lone piece: PR 4134, "ok sounds good". Ev's words there were about crossings.

So N2 and N3 are approved agent text and not Ev's own wording. The change still needs Ev, since it changes what they decide.

Proposed text:

> **N2, the principle.** Pieces are told apart by what each has, and one may have all that another has and more. So **a name that cites something outright says that no sibling shares it, and where one does, each says which stretch is its own.** An edit that divides a thing then leaves its name on no piece (N1).
>
> **N2, faces, the current means.** A wall that two pieces of the face meet is cited with the ends of each stretch that the piece has along it. Walls are the same where they hold a member face in common.
>
> **N2, edges, the current means.** A seam, or an edge along a set, is bare while no other edge of the body lies along part of its line, and otherwise states its ends. That is read off the faces and member edges beside it, and never off names.
>
> **N3, added to "A seam's side is the parent".** Where the merged face is divided, the seam's pieces can lie along different constituents. They are pieces of one seam still, and state their ends.

NS3 needs no change. It allows "the entity's own relation to its siblings", and "I alone meet this wall" is one.

## The alternatives, as final states

1. **Always cite every stretch by its ends, shared or not.** This is the closest rival, and what edge pieces do. Its merit is that no piece is renamed by a sibling's arrival. It loses because a hole that bites a slot's rim, or a fillet of the plate's rim before the slot, would rename a land that nothing divided. N1 says that a trimmed face holds, and that is the ordinary edit PR 10961 exists for. If Ev values "a sibling never renames" above "a trim never renames", this is the answer. The code is nearly the same, so moving to it later is easy.
2. **Only mark a wall "shared", without ends.** It catches the first division and misses the next (the second notch above). It also leaves the ties.
3. **Name the piece against the face as it was first made, before earlier cuts.** It gives a tidy nested name, but misses the profile edit. It also makes an operation speak of what others did, where N1 has each state "what it did to its own inputs".
4. **Name a piece by its whole outline, as a split's `Keeps` does.** Loud on division, but any trim renames, and names grow with the outline.
5. **Cite the qualified wall in a seam** (`Merged{…}/Borders{hole}`). It fixes shape 1 alone, and renames every seam of a face that is divided anywhere. N3 excludes it for that reason.
6. **Store what was selected** (outline, or number of pieces) in the selection and compare. This is a second record of one fact, it is absent from names written in a script, and it makes a selection depend on when it was made.
7. **Do nothing, and weaken N1.** The case: the name is a description, the piece still fits it, and Ev accepted that a trimmed face stays quiet. It loses because a user who picked the land has silently lost part of it. For edges, the README already says that choosing among stretches "is a choice". It would also make the outcome depend on which piece happens to keep the larger set.

## For the orchestrator

- **Is it one question for Ev?** Yes: "may a name's citation of a wall mean *mine alone*, with shared walls cited by their ends?" Show alternative 1 beside it.
- **PR 10961 need not wait for the build.** Main has both shapes for a value edit. It should say so plainly: a *Not yet* at N1 that links one row for the class (its N3 note covers the seam only), and a corrected *Known gaps*. Its table says "divided … refuses", which is not true today.
- **Rows.** File the face shape at P1, and the two shapes that I read, or widen the seam row to "an edge named bare while a sibling shares its line". I filed nothing.
- **Order.** The edge half stands alone. The face half should follow PR 11085, since it trusts the wall sets.
- **Rows this touches.**
  - `borders-and-keeps-spell-a-lone-piece-bare`: this answers it for `Borders`.
  - `a-union-seam-cut-to-one-piece-keeps-its-bare-name`: I would close it as right. A lone shortened seam should hold, by N1.
- **A follow-up, not part of this.** A split's `Keeps` is loud on division (reasoned), but renames a piece on any trim that adds an edge to it, against N1. The plane is a wall that all the pieces in a half share, so the new rule could replace `Keeps`. Weigh it separately.
- **The runs that would decide.** None is needed to choose the rule. To check it, build it and rerun both reviewers' edit oracles from PR 10961: the 11 seam flags and the 13 "face divided, one taken" flags should go to zero. Count the selections that newly refuse with nothing divided, under this rule and under alternative 1. That count is the one number that could move me to alternative 1. Add rows for the two shapes that I only read.
- **Not checked.**
  - I ran nothing.
  - The brief says that the face shape's evidence is in `probes/`, but I found no `d7_a_land_divided_upstream` in any file there. I relied on the table in `R1-second.md`.
  - I did not trace whether the pair boolean can reach the `Merged`-set shape. The union can, by its code.
