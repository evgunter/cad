# What a profile stores for a face's loop, and who answers for its pieces

Terms. **Face loop**: a profile's loop that is a boundary loop of the face it is drawn on. **Outline**: that face's outer loop. **Drawn loop**: one written in the profile's own steps. **Piece**: one segment of a loop. **Lattice**: the typed step vocabulary of `crates/profile`. **Line** of an edge: its name with "which piece of it" removed (names README N2).

## Recommendation

**A face loop is not a program: it is a read of a body, and the profile's list of loops says which each entry is.** The three questions are then one, "what is given by the text and what by the body":

1. **The text says that the loop is there; the body says what is in it.** With no body, every reader gets "this step's pieces are the body's". That is an exact answer, not a refusal, and no edit door needs more. A reader that needs the pieces themselves reads the evaluated profile.
2. **Each piece is named by the loop's step id and the edge it came from**, cited by its line, with its stretch only where two pieces of the loop lie on one line. A corner is named by the two pieces it lies between.
3. **The hole's edge is a read held in the loop entry itself**, not in `DrawnOn`. It says *which loop*, so it holds while all that is left of the edge lies in one hole, even in several stretches.
4. **Each piece hands the lattice its edge's own carrier** (an arc its centre, an ellipse its axes), and a smooth joint is declared by `.tangent()` before it. Nothing the body states is derived again. The lattice checks the declaration.

Sure on 1 and on the seat in 3; likely on 2, 4 and on the several-stretches half of 3.

## Premise corrections

- **"Everything is decided from the text" is already untrue, and rightly.** `ProfileProgram::structure`'s own contract is one-sided: a piece absent from it is absent at every value, and one present may still go undrawn. `ProfilePartition::denotes` holds a block's piece at *any* member, "which no value-free reading can bound", and evaluation says `Vanished`. A face loop is the same reading with an edge where a block has an index. No new doctrine is needed.
- **The question looks hard because `LoopProgram` means two things**: a loop in the vocabulary, and an entry of a profile's list. `Each` already strains it (`NestedBlock` exists to refuse a state that the type admits). A `Boundary` variant would add an arm meaning "not applicable" to `carrier_radius`, `step_radii`, `chain_steps`, `shape`, `resolve`, `Path` nodes and the viewer's `HeldStep`. The planned text loops (profile README V4), whose pieces only the font knows, will be the third such entry.
- **`structure()` has no caller outside tests** (searched). `partition()` is what the doors read. Delete `structure()`; do not define it for face loops.
- **The spec's piece name, "the stable name of the edge it came from", breaks a rule Ev approved.** Read as the edge's table row, an outline side shortened by an upstream cut gets a new name, so its wall's selection breaks. Ev ruled that "a shortened edge can keep its selection", and in a drawn loop a fillet renames neither leg.
- **The ruled keyway example collides with "a divided edge refuses" only if the hole's edge is read as an edge.** It is read to say which hole. The hole is not divided.
- **Plan question 6 (click order) is closed by reading**: `profile/src/validate.rs` finds the outer loop by containment, and the profile README says "Roles come from containment". The click needs no placement rule. (likely)

## The answers as a final state

**The form.**
```rust
enum ProfileLoop<S: Slot> {            // an entry of ProfileProgram::loops
    Drawn(LoopProgram<S>),             // the vocabulary; no Each inside it any more
    Each { index: S, body: LoopProgram<S> },
    Face(FaceLoop<S::Read>),           // one step id
}
enum FaceLoop<R> { Outline, Hole { edge: R } }   // `edge`: an Edge selection variable
```
A nested block, a block of face loops, a face loop in a `Path`, and a radius or slot of a face loop are then unspellable. `NestedBlock` goes.

**What each reader answers.**

| Reader | For a face loop |
|---|---|
| `walk`, `shape` | cover the drawn loops only. The entry is "a face's loop", which cannot fail to close, so `door_fault` asks nothing of its order |
| `partition` | records the step as *the body's*. `denotes` holds any piece, wall or corner spelled as an edge piece of that step, and no `Leg` or `Piece(k)` of it |
| `pieces(env)` (no body) | refuses the whole profile, typed, with the existing `Unevaluated`: which loop is outer is unknown too. The evaluated `ProfileValue::pieces` answers. Python's `Doc.pieces` says so |
| `SetProgram` (`reshaped`, `took`) | step kept: nothing taken, for the text took nothing. Step dropped: `Took::Step`, reported at the edit, as for any step |
| `stranded_steps`, `redrawn`, `profile_of_step` | unchanged: they read the step id. This is why the step id is in the name |
| `coincide`'s `pieces_listed` / `bounds` | a corner says its two pieces, so whether it bounds a run is read off the names. For drawn loops, replay the one loop asked about, not the profile: today one unresolvable loop loses the answer for all |
| `pose2` `straight`, loft strut ends | take a `DrawnPiece`, which stays drawn pieces only, so the question cannot be put. *Consequence:* a revolve about a side of the outline, or a listed strut at its corner, cannot be written yet. File it |
| step handles | the handle binds to the step's id. Asking it for a role refuses; a piece is asked for by edge |
| viewer | one row for the loop ("this face's outline"), its pieces drawn from the evaluation, no handles on them |
| loft `in_order` | refuses a face loop of more than one vertex, naming `wrap`: it counts from "each loop's written start", and nobody wrote one |

Doors refuse from the document alone: a face loop on a profile whose frame is not a face's chart, and a hole edge selected on another body than the chart's face. Evaluation refuses: the edge is lost, or lies in two holes; it lies on the outline (recourse: `Outline`, which settles plan question 7); a spline or spiric carrier; the joint read's own refusals.

**Names.** `ProfileEdgeRef::Edge { step, edge }` and `ProfileVertexRef::Between { step, from, to }`, `from` and `to` in the face's own walk (its material on the left, seen against its outward normal), so ordered and intrinsic.
- *Shared line:* where two pieces of this loop lie along one edge's line (a merged edge that covers it counts), each states its stretch by its two ends. That is the rule PR 11176 proposes for all names, applied here. If Ev answers "always state it", so does this. If "no", this rule still stands alone.
- *Why two pieces for a corner, and not "where `to` starts" as today:* fillet the corner between `a` and `b`, and "where `b` starts" silently becomes the new tangent point. `Between(a, b)` stops resolving. A loop of one closed edge has `Between(e, e)`, and never cites a conventional vertex. In a loop of two edges the order tells the corners apart.
- *A run* is spelled along the walk from its own first piece, never broken at a start vertex, since the start is storage. The replay starts at the least-named edge, a spelling that nothing may read.

**The hole's read.** Resolve through the table's record of what became of the edge (`NameTable::denotes`, else `stretches_of`), and only where that record follows every stretch. All stretches on this face in one hole: that hole. Otherwise it refuses. `stretches_of` does not say today that a stretch went unfollowed; it must. Past a union no such record exists, so a shortened or divided rim refuses there, loudly (N4's *Not yet*).

**The lowering.** A closed circle is `circle`, a closed ellipse `ellipse`. Otherwise each edge is `line_to(p)`, `arc_to(Center { c, winding, p })` or `ellipse_to(Stretched { … })`, preceded by `.tangent()` where the joint is smooth, and `Start.arrives_tangent()` where the seam is. So a piece is written from its edge alone and a joint from the joint alone. Both rows exist in the lattice (`Center` is admitted from a `Directed` tip, and checked).
- *D1's "never both" holds:* the carrier and the joint are given and their agreement is checked, once, as for any self-aiming leg. The check can refuse. It can never turn a smooth joint into a corner.
- *A cusp is lowered as `.cusp()`.* `face_loop_joints` should answer a third kind and not refuse: whether a cusp may be an edge is the sweep's question (profile README).

## What a person sees

| Edit | Result |
|---|---|
| The bore changes radius | The loop follows. No name changes |
| A corner of the face is filleted upstream | One new wall, off the fillet's edge, tangent to both neighbours. The two shortened sides' walls keep their names; so does everything else. A selection of the vertical edge at the old corner refuses |
| The rim itself is filleted or chamfered | The outline follows. The old rim edge is gone, so walls off it refuse, and a hole named by it refuses until re-picked, as ruled |
| A keyway is cut through the bore | The hole is still found and the loop is keyed. An arc left in one piece keeps its wall's selection. An arc the slot divides gives two walls, and a selection of the old one refuses and offers both. Today the rim is two arcs, so which happens depends on where the slot falls. With PR 7454's one-segment circle the first keyway only shortens the rim, and a second divides it |
| A slot breaks the bore out through the outline | The outline takes the slot. The hole refuses: its edge is on the outline now |
| A loop is added, or another removed | Nothing is renamed; no index is in any name |
| The face loop is removed while a fillet names its wall | The edit reports the fillet's selection as stranded, there and then. Adding the loop again mints a new step, so the fillet stays broken until re-picked or undone, as for a drawn loop |

## Alternatives, and why each lost

**Static doors.**
- *Refuse as `Unevaluated`.* Coherent, but any reshape of a profile whose face-loop wall is named would refuse, though the edit cannot affect it. It answers "unknown" where the answer is known.
- *Hand the doors the last evaluation.* Then what an edit reports depends on whether and where the document was evaluated, which breaks replay (D9).
- *Store the edge list at the pick.* Exact statically, but it is the frozen selection Ev ruled against.

**Piece names.**
- *By place in the walk*: any upstream edit renumbers, silently.
- *By edge alone, no step*: re-adding the loop would restore its names, a real gain. It lost because a removal could then not be reported at the door.
- *By the wall across the edge*: survives as many edits, but one wall can meet the outline in several edges, and the piece comes from the edge.
- *By the edge's row, as the spec says*: above.
- *Always with its stretch*: any trim at an end renames the wall. This is PR 11176's rival, and is for Ev to decide there.

**The hole's seat.** *In `DrawnOn` beside the traced faces*: a trace is shared by steps, so a table fits it. A hole is read by one loop, so a table adds an index that can dangle and a read nothing uses. *A bare name without its body*: it cannot disagree with the face's body, but it leaves the selection door, its repair and `[variables]`' rule that a slot holds a variable. *Named by the bore's wall face*: also survives keyways, but the ruling says edge and the click gives one.

**The arc after a smooth joint.** *`arc_to(End { p })`, the spec's*: nothing to check at the departure, but it discards the body's centre and rebuilds it from the chord, badly conditioned as an arc nears a full turn. It has no ellipse form, so ellipse edges would need a second rule, and an arc would be written differently according to the joint before it. *A new door that takes carriers and joints and skips the steps*: it alone would also keep the stored radius (`Center` derives it as `|p − c|`). Second choice: it is a second way to make a loop, against "outside this crate a loop comes only through the lattice". Take it if the check below fails.

**Reversibility.** The two names and the stored form persist, so they are the costly part. The lowering and the readers can change freely.

## Ratified text

- **`[variables.kinds]`: unchanged.** "The hole through a named edge" stands.
- **Names README, N1**: gains the two locators and "a face loop's pieces are the body's". "One namer: the walk's schedule" becomes a statement about drawn loops. I could not trace either sentence to Ev's own words: the checkout is shallow and `git log -S` answers with grafts.
- **Names README, N5**: gains one sentence. A reference that says *which loop* asks where what is left of the edge lies, and not whether it is in one piece. **This is the point for Ev**: it is new beside PR 10510's "divided does not resolve", and it is what makes PR 7284's example true of a second keyway.
- **Profile README V4 and VQ1** ("a stored loop is a chain, or one complete form"): say this of drawn loops.
- Suggested principle: *what an operation makes from an edge cites the edge itself, and which stretch only where it makes another from the same edge.* It also answers `work/refs/a-blends-band-is-renamed-when-its-edge-is-shortened-upstream.md`, filed as a design question. Settle both with it.

## Confidence, and what to check first

- **Sure:** the one-sided static reading; the step id in the name; the read in the loop entry; that `End` has no ellipse form.
- **Likely:** citing by line; the hole over several stretches; `Center` at smooth joints.
- **Unsure, measure before building:** that `.tangent().arc_to(Center …)` decides over a box of width (`Sym<Interval>`) for a filleted corner. The departure is then an identity between the fillet's centre and the side's direction. The body reads tangency along the wall edge and the lattice at the arc's own arm, so a short wall beside a long arc can also part them, loudly. `End` followed by `line_to(p)` meets the same kind of check at the arc's far end, so it does not escape the question.

## For the orchestrator

- I ran no code. Everything here is by reading, and I did not look at the probe lane's work.
- **The profile's memo key must feel its pieces' edge names.** Upstream names can change while every resolved value stays the same. The naming key may cover this already; I did not trace it.
- **The first pass reads the nominal document's bodies only where `reads_a_trace()`.** A profile holding a face loop must read them too.
- **Offers:** a face that vanished is offered a merge or an undivided parent only. Walls of a divided side need "the walls off this edge's pieces", or the keyway row's offer is not true.
- **A defect off the question:** `BandCut(edge)` ("the surviving part of e") names what is left by the operation it passed through, against N1. `edge_line` cannot read through it, so beside a ruled band a shortened outline side would still be renamed. It should be the edge with its ends. No row says so among those a search for `BandCut` finds; file it on REFS.
- **To file besides:** a face loop's side as a revolve's line, and its corner as a strut's end.
- **U2's spec to correct:** the piece name, `End`, the read's seat, the `structure` arm, and a cusp being refused.
- **SELFREF** touches the same hop. Its 2-D reads name a `DrawnPiece`, so by the types above they cannot reach a face loop's piece either.
