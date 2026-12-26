# Round 2: what may depend on where such an edge stands

By reading and arithmetic; nothing was run. "Measured" is quoted from a tracker row.

## Recommendation

**1. Adopt Ev's second comment as a principle, on what the kernel picked and not on what the surfaces leave open** (sure of the principle, likely on the wording):

> No answer changes by more than ε with a place that the kernel picked. A place is *picked* where nothing written settles it and another would have served as well. A place that follows from what was written is no pick, however shallowly the surfaces cross there; an answer that reads it is only as fine as the written values fix it.

**2. Keep the round 1 storage** (likely, close to sure): a line between two planes is stated by its image in each chart, with no angle read. It is necessary and not sufficient. It makes every reader see one place, and does not make that place a fact about the part. PR 11426 should say both.

**3. Two breaches remain that storage cannot cure:**
- Member order picks the place (below). This is in ratified text, so it needs its own `[ev]` question.
- A length claim is read as if every place were fixed to ε.

**4. Store no mark for "nobody chose it", and refuse no reader for the angle alone.**

## Does the design hold the principle already?

It holds it in five places, never as one rule:
- `[intrinsic.contingent]`: nothing is decided on build order, listing order, frame or rounding.
- `[tolerance.measure]`: a volume claim holds only where no move of the boundary by less than ε takes it past its bound. Otherwise "the model does not determine the answer".
- A loop's turn is read only where no movement of its points by less than ε could reverse it.
- `[topology.conventions]`: where a crease goes smooth "has no place for a vertex", because the band does not fix it.
- **The conventional vertex** (`editor-core/src/names/README.md`, N2): a closed edge's vertex is the kernel's convention, "and nothing may depend on it". No name cites it, no selector hands it out, and a pick there means the edge. This is Ev's sentence, already built for one case.

**Ratified text contradicts it in one place.** `[operations.operators]` says member order is not precedence, but that it does decide "which description a glued face keeps". `[topo.one-record.kept]` says the same: the first listed record that holds. Two records within ε of each other cross a shallow third face at places ε/sin θ apart, so listing order picks where that edge stands. **Measured** in `work/borders/near-coplanar-tops-under-a-shallow-wall-refuse-their-names-in-some-orders.md`: one union's corner stands at x = 0.5 in 21 member orders and at 0.5 + 28.6ε in 3, and the name tables differ in silence. The row places the cause in the fold. That the kept record contributes is my inference.

**Where the principle stops:**
- It does not make two documents agree. A part written another way may have its edge elsewhere, and names already differ by route.
- It does not reopen decided topology. That two faces are two is `[verdicts.closeness]`'s.
- The kernel may still pick, where no answer turns on the pick.

## Three kinds of place, not two

| | Example | Fixed to | Legitimate to read? |
|---|---|---|---|
| Written | a line drawn tangent into an arc; the witness's x = 1, the wall's face | about ε, at any angle | yes |
| Computed from what was written, badly conditioned | two slabs' tops crossing at a 3e-10 slope | ε/sin θ, 3.3 m there | yes, stated no finer than that |
| Picked | a conventional vertex; an edge moved by member order | nothing | no |

- **Angle does not separate the first two.** A tangent joint on a 1 m radius has a strip of about 45 µm, and a dimension to it is good.
- **Rounding turns the second into the third at f64.** A rounding of 7e-15 m in z at that slope moves the crossing by about 2e-5 m, which is 20,000ε. The computing frame then picks the place.
- **"Barely part" has no threshold.** The strip is ε/sin θ wide at every angle, already 2 µm at 1e-3 rad.

**Can the kernel tell them apart?** The body cannot, and should not: a mark would say where the body came from, which `[edges]` bars, and an import could not carry it. **The document can, with no mark.** Move the written values by less than ε and see whether the place moves by more. The tangent joint and x = 1 move by about ε, and the bare crossing moves by a metre. The rates exist today (`editor-core/src/stackup.rs`, ERROR-DESIGN E4), and so does replay over a box (`drive.rs`).

## The inventory

The edge's place is also the extent of both its faces, so face readers belong here. The orchestrator's replies list only edges.

**The answer does not change by more than about 2ε:**

| Reader | Today | Owed |
|---|---|---|
| Volume, area and moments of the body; inside or outside | sum over both faces | nothing |
| Clearance of whole bodies (`topo/src/clearance.rs`) | all faces of each side | nothing |
| Mesh (`mesh/src/chords.rs`) | the stored carrier, shared by both faces | nothing |
| **Fillet and chamfer, as a solid** (`sweep/src/blend/arms.rs`, `plane_plane_blend`) | ball centre from a point on the carrier and the two normals | nothing |
| Offset or replacement of one face (`replace_face.rs` `derive_edge`, `offset_derive.rs` `section_near`) | the new pair's own section; the old edge only seeds which one | must stay so |

The fillet row corrects the orchestrator's second reply. Sliding the edge by w along the strip changes the ball's distance to each plane by at most w·sin θ, about 2ε. So the filleted solid is the same. Only the new edges' places move.

**The answer changes:**

| Reader | Today | Owed |
|---|---|---|
| Distance and gap to an edge's vertex or a line edge (`editor-core/src/eval/measure.rs`) | a bare number from the stored cells | the number; a claim on it, read as below |
| Clearance seated on one named face (`Claim::Clearance`) | that face's own extent | the same |
| Selection by `PlaneDistance` (`names/geompred.rs`, `interrogate.rs` `entity_point`) | the carrier's *origin* | see the finding below |
| Axis or flag read off an edge (`pose.rs` `PoseDef::Axis`, `Flag`) | builds on the stored line | builds; a lint where the place is badly conditioned |
| Face loop as a profile (`work/faceloop`) | specified to take the face's outline | the same |
| Names: `Crossing`, `Borders`, `Ends` | follow which face a later cut meets | legitimate where written; wrong today where member order decides |
| Viewer pick (`viewer/src/pickindex.rs`, 6 px radius) | hands back a name, no length | nothing |
| STEP export (`step-export/src/writer.rs`) | writes the stored carrier | nothing; both faces share it |
| `boolean/edge_join.rs` `joinable`, planar arm | same pair, so one line, carriers unread | compare the stated lines |
| `offset_restate.rs`, `describe_at_rest` | re-mint the pair near a point | keep the stated images while they hold |

I did not trace shell with an open face, draft's neighbours, mates, or per-face appearance. Each takes a face's extent, so each belongs in the second table until read.

**A finding beside the question:** `PlaneDistance` measures a straight edge at its line's stored origin, and a planar face at its plane's. Its own comment says the point "need not lie on the entity". An origin is a storage pick at *every* angle, so a selection can turn on it with no shallow edge involved. No row that I found names this. It breaches the principle more often than the strip does.

## What each door and reader owes

- **A door that carries an edge over** (merge, split, transform, graft) states the line that it already had, and never re-derives it from the pair.
- **A door that computes a crossing** states the computed line. Stating it must not hide that rounding moved it, so the figure of about 2ε/sin θ that C2 already describes stays readable from the pair.
- **An operator over many members** picks a glued face's record by a rule that reads the records and not their order. One candidate is the outermost record along the outward normal that holds. Unsure of the rule, likely that one is needed.
- **A claim on a length** is read as a volume's is: it holds where no move of the written values by less than ε takes it past its bound, fails where every such move does, and is undetermined between. *Not yet.* Moving the *boundary* instead would wrongly refuse the tangent joint.
- **A kernel reader** takes the place from the statement, and the crossing from the surfaces when it needs the crossing.

## Design text

- `[intrinsic]`, a new clause after `[intrinsic.contingent]`: the block quoted in 1, plus: "The place of a closed edge's vertex is one such pick, and nothing reads it. *Not yet:* the order of an operator's members still picks a glued face's record, and so where its shallow edges stand."
- `[edges]`: keep the PR's paragraph. Replace "and a reader takes the edge's place from that statement" with "so every reader of the body sees one place. That does not make the place finer than what was written fixes it."
- `[operations.operators]`: the sentence on which description a glued face keeps, once its own question is answered.
- `[tolerance.measure]`: one sentence extending the volume claim's rule to a length read off a cell.

**Ratified text challenged: yes**, the `[operations.operators]` sentence and `[topo.one-record.kept]`. I did not establish who ratified that sentence: `git log -S` finds the present wording in ea39c4180f, a prose pass, and "which description" in 679b4abbf7, titled `[ev] D′`. Check before asking.

## What moved me, and what did not

- **Moved: sufficiency.** My first report said two valid bodies may have this edge a unit apart, and stopped. The member-order row shows that one *document* can, which `[intrinsic.contingent]` already forbids. That fact stands without Ev's comment.
- **Moved: the word "choice".** The PR says that the hand-over "is a choice" that "the construction left". For the witness that is wrong, since x = 1 is the wall's written face. The orchestrator's second reply says so, and I agree with it.
- **Not moved: the storage.** My first argument, that a reader working from the pair lands a metre away, is untouched by Ev's comments. So is the other designer's, that only the faces' trim can say where they hand over.
- **The other designer's rigid-motion argument is strengthened.** Rounding moves a shallow crossing past ε, so a form that re-derives the crossing lets the frame pick the place.

**Rivals considered:**
- *Mark the edge as free*, as the conventional vertex is. It fails on the witness and the tangent joint, whose places are written.
- *Refuse such bodies.* It refuses every line tangent to an arc.
- *Put every such edge at the planes' crossing.* That is the unstable place.
- *Refuse measures below some angle.* There is no threshold to choose, and it refuses good dimensions.

## For the orchestrator

- I would put two questions in PR 11426: the principle, then the storage as its first application. Member order and length claims are rows of their own, and neither blocks the build.
- `PlaneDistance`'s origin wants a row now.
- The body's sentence that "a fillet or a dimension on the edge follows it there" is half wrong: the filleted solid does not.

**Missing context:** whether any body reaches `edge_join`'s planar arm with two lines; how often real unions hit the member-order case beyond that row's shapes; and what the four untraced readers do. Nothing in the clone was changed.

