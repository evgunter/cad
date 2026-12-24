# What a selection means — designer B, round 2

## Where I stand

**I hold the direction and change three details.** A name says what made a cell and which copy it is in, at every operation, gathers included. PR 10510 is the right first unit of that, not a rival to it.

What moved me, each from the code or the PR and not from A's agreement:

1. **A met name keeps its minting node for now** (I said drop it; A drops it too). The node is not what tells two curves of one pair apart, so dropping it is a separate change needing its own evidence (point 6).
2. **Several cells from one selection comes out of this decision** (point 3). What goes in instead is narrower: an edge shortened and still in one piece keeps its selection, as a trimmed face does.
3. **A's "pieces read off the finished body" is the end state for faces**, and today's nested qualifiers are an interim (point 5).

**Why gathers must go bare, against the PR's "wrapper only where bodies are gathered".** DESIGN `[operations.operators]` says a feature-tree list is sugar for the left-nested tree. So every boss in a feature tree is a union of its own in the run. Under the PR alone, each inserted boss still renames everything after it. The convenience would hold for holes and fail for bosses.

**A mistake A and I shared.** Both of us assumed that with copies marked, equal names mean one cell. Two cases on main break that, and neither report had them:

- **A draft.** `VerbatimEdge::Drafted` (`names/role.rs`) passes every name on although the draft moves its walls. So `B` and `draft(B)` hold one name on two different surfaces.
- **A member read alone.** REFERENCES DM3: "A member read alone answers with its source's names, unqualified". So `cut(cut(p, xs[0]), xs[1])` would carry two hole walls with one name.

Both have a plain answer (point 1), but the uniqueness claim needs the experiment in point 8 before it is built on.

## 1. Telling bodies apart without the read

**Rule.** Equal names in one body are one made thing in one copy. The gather's emitter says what they are, read off the finished body: one cell if they glue, pieces if they lie apart on the one surface. Anything else is a kernel defect that `NameTable::insert` refuses.

Write `P(n)` for name `n` under the mark of placement `P`.

| Case | Names | One thing or two, and who says |
|---|---|---|
| union of two placements of `B` | `P1(n)`, `P2(n)` | two; the placements. If the poses coincide they glue to `Merged{P1(n), P2(n)}`, as today |
| `B` minus a turned copy `P(B)` | `f` and `P(f)`; seams `Seam{f, P(g)}` and `Seam{P(f), g}` | two; the mark. This is the tie that PR 5423 fixed with the read |
| `cut(plate,a)` and `cut(plate,b)`, united or intersected in place | top face `f` arrives twice as `f` | one face `f`, holding area of both arrivals; the gather's area rule (N2, "named for the operand faces whose area it holds") |
| the same, where `a` had divided `f` | `[f, piece 1]`, `[f, piece 2]` and `f` | **not settled.** The union should answer `f`; the intersect should answer the two pieces. Today's rule would write `Merged{[f, piece 1], f}`, which reads as grown though nothing grew. It needs "a set holding a face and its own piece" resolved by the finished body (A's unsure point) |
| one tool `T` in two cuts | wall `w` both times | one where the second cut removes nothing. If material was added between, the new stretch is `w` again: it joins the old or is a piece of it |
| two instances of one part | `I1(n)`, `I2(n)` | two; the instance |
| a part's ids colliding with this document's | `I(n)` against `n` | two. Everything inside an instance mark is in the part's ids, so `Doc::spelled_at` stops guessing (it answers `None` "where nothing says" today) and the PR's "first operation to read a placed part wraps once" guard is not needed |
| a family less a member | `Member{k, n}` for each key that stays | as today; DM4 already keeps keys |

Two rules this needs that are not on main:

- **A member's names always carry `Member`**, also when it is read alone (changes DM3's "the index is said once").
- **A cell whose surface a draft moved is made by the draft**, citing the face it moved. A selection of the old face then refuses after an inserted draft tilts it. I think that is right, since the picked surface is gone, but it reverses what main gained today.

## 2. The copy mark

- **What carries it:** the node that makes the copy (`Place`, `InstantiatePart`, `Mirror`). Node ids are minted once and never reused. Not the output variable: the read is what ties a name to the run today.
- **Re-pointing the placement's source** (`bracket = F`): the mark is unchanged. The names inside it change only where `F` changed the cells, so a takeover writes no rebinds.
- **Inserting before the placement** changes the names inside only as that operation changes cells. Inserting after changes nothing.
- **Copy of a cut body, against a cut of a copy.** The plate face is `P(f)` in both, so its selection holds. The hole wall is `P(w)` in the first and `w` in the second, so its selection refuses on that reorder. That is right: in the first each copy has its own hole, in the second one tool cut one copy.
- **Costs I found.**
  - A selection sited on the placement's own output states the copy twice, in its body read and in the mark.
  - `[assemblies.split]`'s "name-resolution identity" becomes identity up to the instance mark.
  - Deleting and re-making a placement kills every name on the copy.
- **What does not change.** A mate's `on` side selects the source (`bracket.top`), which is unmarked, so it serves every placement as today.

## 3. Several cells from one selection

**The other side, as well as I can put it.**

- `Node::Fillet`'s doc says "The selection freezes (ruled, #217)": a click is a commitment, "an upstream edit that adds edges does not extend it", and `Rebind` "cannot grow it". Two pieces where one was picked is a growth in count.
- `[identity]` reserves it: "cleverer re-binding exists only as ratified opt-in policy". Following pieces is re-binding at a predicate flip, by a fixed rule and not a guess, but it is that.
- Ev was told on PR 10510 that "an edge that is cut shorter counts: a fillet on it fails", and accepted the proposal on that footing.
- A's own example: remove the hole that ate half an edge, and the fillet reaches a stretch the author never saw.

**The reader for which it goes most wrong** is one whose result depends on the count or extent: a fillet (a piece too short for the radius now fails inside the blend, a worse message than "your edge was divided"), and a `Measure` of a face's area inside an assertion. Carrier readers (a sketch's or mate's plane) are the mildest.

**It is a separate decision and can come later.** Nothing stored differs between refusing and following: the selection holds the parent's name either way. Loosening a refusal later breaks no document.

**What belongs in this decision instead.** The PR's rule gives a shortened edge a new name, so a fillet fails whenever a neighbour is filleted or cut first: 5 of the probe's 12 pairs. That is the common order of work, and it treats an edge unlike a face ("trimmed, one piece: holds"). I recommend: a selected edge holds while exactly one cell lies on its line, and refuses with all pieces offered when there are several.

**A contradiction in the tree bears on it (found, not run).** Names README N2 says a lone piece takes `Ends` ("This covers a lone piece too"). `emit_topo.rs` (`Lone::Whole`) names a lone piece of a parent edge at a boolean "the parent whole". If the code is as it reads, a boolean already does what I recommend and the blend emitters do not.

## 4. Grown

- **Refusing is right for readers of the cell.** Paint would colour the boss's face; a shell would open more than was picked; a fillet cannot stop midway along a merged edge.
- **A is right that a carrier reader should hold.** A mate's or sketch's plane reads the surface, and the merged cell lies on the picked surface.
- **Where it goes.** It is the same question as point 3 from the other side (does a seat read the cell or the surface), so it goes with that later decision. Until then grown refuses for every reader, as today.

## 5. Pieces

- **Needed for the direction:** only that a piece carried on keeps its name bare. The work item on the PR measured this (17 of 28 names hold in both orders with the wrapper left on pieces, 21 without).
- **A change of its own:** face pieces told apart by a flat set of dividers read off the finished body. Today `Borders` is "the walls that divide it here", per operation, so a piece of a piece nests in operation order and a swap of two dividing cuts renames it. Edges are already flat (`Ends` on the line).
- **What needs it.** None of the eight rows of the first table. The divided-plate row in point 1 does, so it comes before gathers of two derivations of one body can be called finished.

## 6. Meets without the operation

- **Two curves of one pair** (a plane cutting a cylinder in two lines; a plane and a torus in two circles): the node does not tell these apart today either, since one operation makes both. Open ones differ by `Ends`; closed ones tie.
- **A seam re-made by a later operation:** with the node, a selection of the first never lands on the second. Without it, it does; arguably the same edge.
- **Without the node, "the line F meets G" spans both curves.** Any reading that takes pieces of a line together then needs a per-curve discriminator first (A's point 4).
- **Not needed now.** Node ids do not move on insert or swap, so every table row holds with the node kept. What it costs is that moving a tool between two cuts renames the hole's rim. Keep it, and ask later with the curve discriminator designed.

## 7. What reads the operand off the name

Read: `mate/member.rs`, `coincide.rs` (`construction`, `carried_read`), `checks/at_rest.rs` (`keyed_by`), `eval::Pieces`, `refactor.rs` (split and flatten), `doc.rs` (`spelled_at`, `PassedOn`), the viewer's uses. Not read line by line: `resolve/mod.rs` (11 uses), `emit_union.rs` (22).

| Reader | Asks today | Asks instead |
|---|---|---|
| mate member walk | at a union or `⊔`, the `From` says which member; go on there | the name's copy marks are the placers. Between marks every route is in one space, so any member holding the name gives one answer |
| coincidence door's walk to a construction (N6) | peels `From` by `From`, collecting maps | the bare name is the construction (node and role); the marks are the maps, outermost first |
| `at_rest::keyed_by`; flatten's `member` | translates a `⊔`'s name to the member's | nothing: they are the same name |
| at-rest census arrivals; `Pieces`; `VarDef::Pick` | the piece is keyed by the read in the name | `Pieces` already holds each piece's read; keep it there and out of the name |
| `spelled_at`, `passed_on` | infers whose ids a name is in | reads the instance mark |
| split / inline / flatten | add or remove `From { part_copy }` | add or remove the instance mark |
| diagnosis (`attribute`'s chain, ladder rung 1) | the nodes the name mentions | the document's own graph between maker and site, as the PR's diff already says; with gathers, every route |
| `successors`, `take_over` rebinds, `carried_back` | where a carried name went | nothing for carried names |
| viewer (`group.rs`, `session/product.rs`, `app.rs`) | which member or list entry a face belongs to | the marks for copies, `Pieces` for a `⊔`. `app.rs` builds a `From` by hand in two places, and those go |
| memo key (`eval/mod.rs`), `persist/check.rs` | hash and check the read | hash and check the mark |
| selector patterns (`OpGroup::From`) | "carried from read r" | "made by node", "in copy" |

## 8. The order of building

**PR 10510 is a step whose work stays.** Its proposed follow-ups are the detour.

1. **PR 10510 as written:** cut, fillet, chamfer and shell pass names on. Right by itself. Thrown away later: only the "wrap a part's names once at the first reader" guard.
2. **The copy mark,** with `From` still at gathers: `Place`, `InstantiatePart`, `Mirror`; members always `Member`; a split's made cells say their half; a draft's moved cells are the draft's. Right by itself: it makes `spelled_at` structural, and equal names then mean one made thing.
3. **The experiment, before unit 4.** The probe's `passed_on` strips wrappers in JSON. Extend it to strip every `From` and add a mark at each copy-maker, run it over the corpus of `tests/names_verbatim_edge_evaluator.rs`, and count equal names on distinct cells in one table. Zero outside the cases of point 1 is the evidence that unit 4 is sound. I did not run it.
4. **Gathers pass names on:** union, intersect, assemble, a cut's tools; the readers of point 7.
5. **Later, each its own question:** flat face pieces; meets without the node; several cells and carrier readers.

**Not to build:** member ids minted when a body is listed, and an "add to this body" operation (the PR's two closing steps). The first keeps a wrapper that a boss as its own union still adds; the second is a second way to write a union.

Recorded names in tests are re-baselined at units 1, 2 and 4. That is cost, not a reason.

## 9. What is asked of Ev

1. **Should a name say only what made a cell and which copy it is in, at every operation, so that inserting any operation, a boss included, renames nothing it does not touch?** Recommended: yes.
   - On yes: units 1 to 4, with the experiment before 4.
   - On no: unit 1 alone; a boss inserted into a run goes on breaking what follows.
2. **Should an edge that is shortened and stays in one piece keep its selection, as a trimmed face does?** Recommended: yes. On no, a fillet fails whenever a neighbouring edge is filleted or cut before it.
3. *Not now:* whether a selection may follow an edge or face into several pieces, and whether a reader of the surface alone holds on a merged face. Both can be added later without changing anything stored.

## What I did not check

- **Nothing run.** The `Lone::Whole` reading, the draft and member-alone collisions, and every row of point 1 are from reading code and pages.
- **Unread emitters.** `emit_union.rs` and the blend emitters were not read through. The divided-plate row is the one I trust least.
- **Still assumed.** A table that shares its operand's rows costs what changed.
- **A's limit stands and is separate.** Re-running a script with an early insertion re-mints later ids (`mint.rs`), so another document's selections still break.
- **Actions.** Read only: I fetched the two branches into the read checkout's `FETCH_HEAD`, wrote one scratch copy of the probe file, and stopped my own stalled history search from round 1.
