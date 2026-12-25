# Report: what a piece's name must say so that a division is heard

## Recommendation

**Where something that a piece's name cites is shared with another piece of the same parent, the name must also say where this piece's stretch of it ends.** Where nothing is shared, the name stays as it is today.

*Reason.* A piece is named for what it holds or lies along ("the part of the top along walls `p` and `q`"). That is a reference only while no other piece also lies along `p`. Once one does, "along `p`" describes a part of each. Today the names notice this only when the whole descriptions are *equal* (a tie). When they merely *overlap*, one piece keeps the old description and a selection of the whole moves to it in silence. Both reported shapes are this, and by reading the code I find three more.

The rule already exists in two places, and this makes it one rule:
- a face that holds a member face which another finished face also holds takes a qualifier (N2, PR 6381);
- a seam (the edge where two faces meet) in several edges states each edge's ends.

It is missing for the **walls** a face piece cites, the **parent edges** a split's piece cites, **seams whose sides overlap without being equal**, and **sets of flush edges**.

Confidence: `sure` that overlap is the flaw. `likely` on this rule over its closest rival (always state the ends, alternative 1).

## Corrections to the premise

1. **It is a class, not two shapes.** By reading; none of these three was run:
   - **An edge along several flush member edges.** Unite blocks `a` and `b` side by side. Their front top edges form one edge, named `Merged{a.e, b.e}`. Add a post `c` to the same list so that it cuts the edge within `b`'s part. One piece runs along `a.e` and part of `b.e`, and is still `Merged{a.e, b.e}`, bare. The other is `b.e` with `Ends`. A selection of the whole takes the first. In `emit_union::group_member_edges`, `in_sets` turns the lone *member edge* into a piece but leaves the lone *set* `Lone::Whole`. `emit_topo::name_boolean_edges` does the same for `joined_sets`. This may be the most ordinary shape of all, and N2 as written permits it.
   - **A split's `Keeps`.** One of several pieces in a half keeps edges {left, top, right, hole's rim}. The hole is slid until it cuts off the corner between the right edge and the cutting plane. The large piece still keeps all four, and the corner keeps {right, hole's rim}. Silent.
   - **A face piece along a partly merged wall.** One piece cites `Merged{a, b}`, the other `b`. This is the seam shape, seen from the top face.
2. **Shape 2 is not about an earlier *cut*.** The same notch drawn into the plate's own profile gives the same two pieces and the same silence, and there no other operation exists to cite. So a fix that cites earlier operations' walls does not reach it (alternative 2).
3. **The finished body cannot distinguish "the land was divided" from "a second land has appeared along the same wall".** So this rule refuses in both cases. Today both refuse only where the two descriptions happen to be equal.
4. **N1's sentence is right and should stay.** What is wrong is N2, which does not deliver it.

## The rule in detail

- **Shared** is read among the finished faces that hold a common member face, and off the finished body, so member order does not enter. Two cited things are shared if they are the same, **or if their constituent sets have a member in common**. `Merged{a, b}` and `b` are shared.
- **A stretch** is a maximal run of the piece's boundary along the cited thing. Its **ends** are the names of the two vertices where it stops, as edge pieces state them today. A piece with several stretches of a shared wall states each.
- A wall that touches one piece in several stretches and no other piece is *not* shared. A notch that reaches the wall without dividing the piece renames nothing.
- **Seams** are grouped when they share one side and their other sides share a constituent. In a group of two or more edges, each states its ends. A **set of flush edges** does so when another edge lies along one of its members.
- What still coincides is a tie, as now.

This is the seam row's own suggestion ("group the seams of one line whose sides share a member face"), made general.

### Worked examples

| | before | after, today | after, under the rule |
|---|---|---|---|
| Land cut off by an L slot (walls `p`: y=2, `q`: x=4), then the notch | `T{p, q}` | `T{p}`, `T{p, q}`: the selection takes x 2..4 | `T{p from the x=0 rim to the notch}`, `T{p from the notch to q, q}`: refuses, both offered |
| Seam along a wall that tools 1 and 2 made, then the hole | `{T, Merged{1,2}}` | the same name on y 0..2.8, and `{T, 2}` | each with its ends: refuses |
| The same land, plate outline chamfered *before* the slot | `T{p, q}` | `T{p, q}` | `T{p, q}`: holds, `p` has one piece along it |

### Why it is right as a final state

- **A name that stood for the whole cannot stand for a part while the rest still lies along something it cites.** The rest makes that thing shared, so the bare form is no row.
- **It follows from `[loud-failure]` and `[intrinsic.no-guess]`**, and it is `[simple.uniform]`: one sentence for faces, seams and sets in place of three habits.
- **A trimmed face keeps its selection.** Ev's own words on 10510 are that a face trimmed differently "doesn't seem like it needs to be loud".
- **The refusal becomes repairable.** Two pieces along one straight wall tie today and cannot be picked apart. With ends they are two names, each offerable. It should also tell apart some of the pairs in `two-pieces-one-curved-face-divides-tie-though-a-members-own-wall-tells-them-apart`, where the ends lie on different neighbours (`likely`; not where the shared rim is closed).

### What it leaves

- **A false alarm where a wall is legitimately shared.** Two crossing slots in one tool list leave four quadrants, and each wall borders two. Their names state ends, so chamfering the outline *before* those slots renames them. This is loud, with offers, and it does not happen when the slots are two cuts.
- **A false alarm when a second piece arrives along a wall that one piece had alone.** The first is renamed though untouched (point 3 above).
- **A gap I could not close.** The rest may touch *no* wall that the old name cites. It then lies only along a wall that this same edit exposed. My constructions needed two changes at once (a notch and a tool's far wall), though one parameter can drive both. I am `unsure` whether a single ordinary edit reaches it. So claim the property in the sentence above, not "every division is heard".
- **The walls the names already miss.** N2's *Not yet* list (order-dependent and missing walls, PR 11085) is untouched. A missing wall can still hide a division.
- **Reversal is easy** in either direction. Nothing is released, and moving to "always state the ends" later only adds to names.

## Ratified text to change

1. **N2, opening** (new, principle first): *"A piece's name says what it holds or lies along, and that names it only while no other piece answers to any part of it. Where another does, the name says which stretch is this piece's. Today a stretch is said by the names of its two end vertices."*
2. **N2, the Faces table**: `Borders` and `Keeps` cite a wall or edge alone if no other piece of the parent lies along it, and otherwise with the ends of each stretch. "Shared" includes a common constituent.
3. **N2, "Within several that run flush"**: a set states its ends where another edge lies along one of its members.
4. **N3, "a seam's side is the parent"**: keep it, and replace its *Not yet* (on 10961's branch) with the grouping rule.
5. **NS3**, "never how many there are": keep it, and add that whether a cited thing is the piece's *alone* is part of its relation to its siblings. Its check ("a feature added elsewhere renames nothing that survives") needs the exception named: a second piece along the same wall.
6. **N1**: no change. Until the build lands, put a *Not yet* beside it linking one row for the class.

*Provenance.*
- NS3's wording I did not trace.
- **PR 4134** is the ruling that points the other way. It gave every *edge* piece its ends, a lone one included, precisely so that a new sibling renames nothing. The text was agent-written, and Ev answered "ok sounds good" after asking about a different point.
- I would leave 4134 as it is for edges and not extend it to faces, for the reason under alternative 1. Tell Ev so explicitly. It also answers the open `design: true` row `borders-and-keeps-spell-a-lone-piece-bare` (P3) with "yes, bare".

## Alternatives

1. **Always state the ends, on every wall that a piece cites.** The closest rival, and defensible.
   - *For:* it is the same as edges under 4134, a second piece arriving renames nothing, and it does not ask what siblings do.
   - *Against:* every upstream trim at an end renames the face. Chamfer a plate's outline before the slot that divides its top, and every selection of either half of the top breaks. That contradicts "a face trimmed" in N1 and Ev's remark on 10510, on what I expect is a far more common edit than a second piece arriving. An edge can bear this because its two ends *are* its extent; a face's are not.
   - *What would change my mind:* the count described under "The run that would decide" going the other way.
2. **One flat set of walls per made face, across all operations**, so that the notch's walls are cited when notch and slot together divide the top.
   - *For:* it removes the nesting of qualifiers, which spells the order of cuts.
   - *Against:* it misses the notch drawn in the profile, it still compares whole sets and so still misses overlaps, and a later cut that swallows a cited wall would rename the piece.
3. **Name a piece by its whole boundary.** It hears every division, and every trim too. It contradicts N1.
4. **Treat overlapping names as a tie**, with no ends. Loud, but the four quadrants of two crossing slots could then never be selected.
5. **Have the selection ask**, by storing what it saw (extent, number of siblings) or by comparing with the last good evaluation.
   - The first states in the document a second time what the name should say, and every other holder of a name (paint, mates, Python) would need it too.
   - The second makes what a document means depend on its editing history.
6. **Name the merged wall's pieces by the whole merged set**, which cures shape 1 alone. It would have a face cite an operand it holds no area of, against PR 6381.
7. **Nothing.** Coherent only if N1's sentence is withdrawn. A fillet would silently round part of an edge, which `[loud-failure]` forbids.

## For the orchestrator

- **PR 10961 need not wait for this.** Main has both reported shapes for a value edit, and the fix is in naming, not in what passes names on. But its table ("divided … refuses") and *Known gaps* are not true as written. They should name the class and link one P1 row.
- **Rows.** `a-seam-along-a-merged-wall…` exists. I found no row for the divided face, the flush set or `Keeps`. I filed nothing (read only). I suggest one P1 row in BORDERS for the class, absorbing the seam row, with the five shapes as its red tests.
- **For the build:**
  - `name_held_faces` runs before the edge and vertex passes, and ends need vertex names. The vertex emitters appear to cite faces by their unqualified parent names, so naming faces last should be possible. I read this in part and did not prove there is no cycle.
  - The offers read one cited line at a time. They must read the whole group of overlapping seams or sets, or a refusal offers only one of the pieces.
  - `Qualifier::Borders` and `Keeps` need a cited item with optional ends. Make "shared, with no ends" impossible to build at the one place that mints them.
  - Corners held as several vertices also use `Borders` and `Keeps`. I did not work out whether they have the same flaw.
- **The run that would decide.** Two things, on one build:
  1. *The flush-set claim.* Unite `a = [0,4]×[0,4]×[0,1]` and `b = [4,8]×[0,4]×[0,1]`, select the edge y=0, z=1, then add `c = [5,6]×[-1,1]×[0,2]` to the list. I expect the selection to resolve to x 0..5 in silence.
  2. *This rule against alternative 1.* Run the 10961 reviewers' edit oracle under each and count selections refused though the face was only trimmed, and those refused though it was untouched.
- **Not checked:** I ran no code. The two reported shapes are taken from the row and from `R1-second.md`; their explanation I confirmed by reading `name_held_faces`, `held_walls`, `name_edge_pieces` and `name_split_faces`. How common each edit is, is judgement.

| Claim | Confidence |
|---|---|
| Overlapping, not equal, descriptions are the cause of both shapes | sure |
| The flush set carries over in silence | likely (code read; run 1 decides) |
| `Keeps` and the partly merged wall do too | likely |
| The rule refuses in all five shapes | likely |
| Better than always stating ends | likely |
| No single ordinary edit reaches the remaining gap | unsure |
