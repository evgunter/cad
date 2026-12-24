# Which walls divide a face: read them from the members, not from the fold
## Recommendation
**The kernel says which lost regions divide a face by reading regions, as it already says which member faces a face holds.
The naming stops rebuilding that from the fold's edge history.** Nothing then needs to know where a point on a joined edge
touches, because nothing asks a joined edge. (likely; that a join record alone is not enough: sure, measured below)
Terms:
- *Parent*: the member faces, on one carrier, that a group of finished faces holds area of. *Pieces*: those finished
  faces.
- *Lost region*: the part of the parent that no piece holds.
- *Obstacle* (N2, unchanged): a part of the lost region connected through its closure. It *divides* when it borders two or
  more pieces along an edge.
- *Judgement*: the boolean of two members alone, which a union of three or more already runs for every pair whose boxes
  meet, before folding (DM4).
- *Fold record*: what each step discarded, as edge and vertex keys (`BooleanNaming::discards`), chased through splits and
  joins by `names/borders.rs` (`Obstacles`).
The final state:
1. **The lost region comes from the judgements.** Member face `f` loses, to each other member `b`, the fragments of `f`
   that the judgement of the two discarded. The parent's lost region is the union of these over all `b`. (A point of `f`
   off the finitely many section curves is lost to the union exactly when some one member covers it, from inside or by an
   opposite face.) Two operands are one pair, and their one step is the judgement.
2. **One kernel door reads how two regions on one carrier meet**: not at all, at points, along edges (which), or in area.
   It is `boolean/overlap.rs`'s door, which today answers only "in area or not", made to answer the whole question:
   - in area: what a face holds (`Holdings`, as now);
   - at all: two lost fragments are one obstacle;
   - along an edge: an obstacle borders a piece, on that stretch.
3. **`topo` publishes the dividers beside `Holdings`**: for each piece, the edges along which it borders a dividing
   obstacle. The namer cites the faces across those edges. `Obstacles` goes whole: `seams`, `whole`, `touches`, `meets`,
   `bounds`, `split_from`, `joined_from`, `up_lineage`.
4. **What the door cannot read refuses typed**, as `Held::Refused` does: a reading in band, a spline carrier, a dropped
   face the kernel could not divide (`BooleanNaming::uncut`, which no reader reads today).

## The premise is too narrow
The statement asks how naming learns what a point *on a joined edge* touches. The rows say every remaining order-dependent
table "comes from one fact the record lacks". That is true of the shapes they measured and not of the class.

**A counterexample whose missing link is on no joined edge (sure; I ran all 120 orders on 0ac14118f; the fixture is not in
the tree).** All tops at `z = 1`:
- `a` = `[0,1]×[0,1]×[0,1]`, `c` = `[1,2]×[0,1]×[0,1]`: they touch at `x = 1`.
- `d`, a U around them, `z` in `[0,1]`, plan `(-1,0) (0,0) (0,3) (2,3) (2,0) (3,0) (3,4) (-1,4)`: it joins the two tops
  into one parent.
- `m` = `[0.5,1.5]×[-0.5,1.5]×[-0.5,1.5]`: it covers the contact of `a` and `c`.
- `t` = `[0.9,1.1]×[2.5,4.5]×[0.5,1.5]`: it cuts `d`'s far arm.

      y=4  +------ d ---|t|--- d ------+      finished top: a left piece {a,d}
      y=3  |  +---------|t|---------+  |      and a right piece {c,d}
           |  |                     |  |
      y=1  |  | a  +---- m ----+  c |  |      m's lost region is [0.5,1.5]×[0,1],
      y=0  +--+----+-----------+----+--+      one rectangle bordering both
          -1  0   0.5         1.5   2  3      (sketch)

| orders | left cites | right cites |
|---|---|---|
| 40 of 120: `a` and `c` both before `m` | `m:x=0.50`, `t:x=0.90` | `m:x=1.50`, `t:x=1.10` |
| the other 80 | `t:x=0.90` | `t:x=1.10` |

The 40 are right under N2. In the 80, a step discards `a`'s half of the rectangle and another step `c`'s half. The halves
meet along `x = 1`, inside `m`, where no accumulation ever has an edge: `m` covered it first. So no record on edges of the
fold, however exact about joins, can link them.

**The part of the code this points at** is `Obstacles`. It reconstructs a fact about regions (do these two touch) from the
history of edges ("descends from", "was joined into"), and each channel was added for a shape that the last missed.
Descent does not mean "lies along": a join breaks it, so does a split older than the seam
(`a-direct-operands-own-split-lineage-climbs-to-a-live-sibling-seam`), and a contact covered before it formed has no edge
at all.

## Principle and ratified text
- **N0, NS1** (`names/README.md`): a name reads "the verdicts that decided it, which for a union are the pairwise,
  order-free ones (REFERENCES DM4) and never a fold step's". `Borders` is the reader that still reads the fold. The clause
  follows from DESIGN `[intrinsic.contingent]` ("the order things were built").
- **`[intrinsic.meaning]`**: decide on the property meant, not a proxy. Meant: the regions touch. Proxy: their edges share
  an ancestor.
- **`[one-way]`**: holding, bordering and touching become one door's one answer.
- **N2's closure clause stays.** Ev agreed to it in Ev's own words on PR 5153 ("the recommendation for 1 makes sense"). On
  the same PR's other question Ev asked whether it pointed at "a much deeper issue with how we represent" edges lying on
  planes, and declined a further record as a stopgap. This is the same shape of question.
- **Text to change**, in N2 under *Faces*: say that a face's dividers, like its holdings, are read from the members and
  the finished body and never from the fold. NS1 needs no change. NS1's sentence is agent-worded (PR 9926, 2026-12-23) but
  restates DM4; this checkout is shallow, so I could not trace either to an earlier ruling.

## Why it is right as a final state
- **Order dependence has no way in.** Every input (members, judgements, finished body) is the same in every order. Today
  order-freedom is a property that each lineage channel has to earn.
- **The three pinned shapes come out right by inspection** (likely, not built):
  - *near half*: the diamond's fragment has its corner `(0.75,1)` on `m`'s fragment `[0,1]×[1,1.5]`: one obstacle, cited;
  - *far half*: the corner `(1.6,1)` is `0.6` from it: two, not cited;
  - *divider beside*: `t`'s `[1.5,1.7]×[0,1]` is `0.5` from it: `t` alone.
- **It answers other open rows** rather than leaving them for further channels: the split-lineage row named above;
  `a-discard-border-inside-a-merged-face-or-joined-edge-reads-as-no-border`; the face half of
  `no-reader-reads-a-fallbacks-uncut-faces` (it refuses); both rows in the statement. (likely)
- **What it leaves possible that should not be**: a typed refusal where two lost fragments nearly touch inside a third
  member, on a body that is itself fine. It is the same refusal in every order, and N0's NS4 admits it (`Escalated`). Most
  such pairs are two members' walls, which their own judgement already refuses.
- **Reversible**: the kernel publishes edges per piece, however it finds them.

## The alternatives
- **A. Record the interval in the kernel** (the row's option 1): an edge's side carries, stretch by stretch, "outside the
  parent" or "lost region *i*"; a join concatenates, a split cuts. It is the best form of the asked-for fix, exact, and
  almost free of new geometry. It gets the three pinned shapes right (likely) and leaves the counterexample above wrong,
  since no edge exists there to record on (inferred, not built). It also makes a fourth thing to carry through every
  split, join, merge and graft. If Ev prefers a small step this is the one, with the counterexample left as a known P1.
- **B. Read a parameter in the emitter** (option 2). A's coverage, with the joined point reconstructed in `editor-core`
  after the kernel deleted it. Loses to A: the fact is rebuilt where it is not owned.
- **C. Keep the fold's discards, but as regions, and link them with the same door.** Gives the right tables (likely), since
  the union of the steps' lost regions is the true one. It loses because the fragments, and so which readings can refuse in
  band, still follow member order. Choose it if the judgements turn out unable to supply the fragments.
- **D. Read the lost region off the finished body alone**, as a split's tool plane is read (`names/plane_pieces.rs`).
  Appealing, but a plane is unbounded, so there the lost region is everything else; a member face has its own boundary, and
  part of a piece's edge lies on it with nothing lost beyond. It needs the member faces, then an arrangement and a nesting
  of loops on every carrier kind. The judgements have already cut those regions.
- **E. Change the rule: cite every wall a piece meets, or stop counting point contact.** The first renames a piece when a
  boss is added inside it, against NS3. The second reverses PR 5153 and still fails *divider beside*, where the false link
  is along an edge.
- **F. Accept it** (option 3). A silently wrong name against N2 and NS1. Not coherent.

## What the orchestrator needs in order to act
- **Feasibility, apart from the ranking.** `overlap` refuses spline carriers. Today a spline wall cut in pieces names
  through lineage; under this it would refuse until the door reads a trim on its chart. A refusal on a legal body is a
  defect by NS4, so that reading is part of the work, not a follow-up.
- **Reads happen only where a parent has two or more pieces**, so the ordinary union pays nothing. For those, the cost is
  pairs of fragments on one parent.
- **The judgements must keep their operand clones** (the fragments live there); `keep_clone` in `boolean/ops.rs` already
  does this for a fold step. Today a judgement's body is read for verdicts and rows alone.
- **A discard row may be a line, not a face** (`boolean/slit.rs`: a face divided along an edge touching it). The door must
  take that as a region of no area.
- **`DiscardRow` does not go entirely**: `KilledSplits` in `emit_topo.rs` reads `boundary_chains` to name edges. Its
  `bordered` rows lose their one production reader outside `topo`.
- **An operand corner held as several vertices** (`Obstacles::split_corner`) uses the same record. I would read it one
  dimension down: the corner's faces cut a small circle round it into arcs, held or lost, and a lost arc between two
  copies divides them. The corner itself must not count as a connection, or every gap would be one obstacle. (unsure; it
  needs its own check)
- **Fixtures to pin in every order**: the two 5-member shapes in the stepped plate row, the three pinned ones with their
  exceptions removed, and the counterexample (120 orders, 244 s in a debug build: the slow set).

**Defects and corrections to file or fix:**
- *File*: the counterexample, as a P1 on BORDERS: a covered contact between two members splits an obstacle by member
  order.
- *Correct*: the stepped-plate row's "every order-dependent table left here comes from one fact" should say "of these shapes".

**Not checked**: that every judgement publishes its fragments on every path (the containment fallback especially);
subtract and intersect beyond reading how `nary.rs` judges their pairs; any prototype of the recommendation.

## Summary
1. Read the dividers of a face in the kernel, from the members' pairwise judgements, beside `Holdings`; delete the
   fold-lineage reader.
2. One door answers how two regions on one carrier meet (points, edges, area); joined edges then need no record.
3. The question as asked is too narrow: a new 5-member union is wrong in 80 of 120 orders, and the missing link is on no
   joined edge.
4. The best smaller answer, an interval record on joined edges, fixes the pinned shapes and not that one.
5. No rule changes: N2's obstacle and NS1 stand; N2 gains one sentence. Spline carriers must be read by the door as part
   of the work.
