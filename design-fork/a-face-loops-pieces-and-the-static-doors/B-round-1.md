# Designer B: what a profile stores for a face's loop, and what answers for its pieces without the body

## Recommendation (likely)

**One principle answers all three questions: a face's loop is *read*, not *drawn*, so everything about its
pieces is the body's to state and the profile states none of it again.** The author wrote one thing, the loop.
The text therefore knows one step with one minted id, and nothing about its pieces. Concretely:

1. **The static doors answer for what is written, and their types say "read" for the rest.** Value-free
   readers hold a face loop as one step whose pieces *evaluation lists*, as they already hold a block
   (`LoopProgram::Each`). They never refuse it and never invent a piece for it. A piece is called by **the
   loop's step id and the edge's own stable name** in the face's body table; a vertex likewise by the body
   vertex's name.
2. **A hole's edge is one `Edge` selection read, held in the loop that reads it**, at a seat of its own. It
   does not go in `DrawnOn` to be pointed at by place.
3. **Each piece is lowered as what the body holds for it: its own carrier and its end vertex. A joint the body
   reads tangent is declared (`.tangent()`), and nothing the body states is derived from a neighbour.** So an
   arc after a tangent joint is `.tangent().arc_to(Center { c, winding, p })`, not `arc_to(End { p })`.

## Premise check

- **"Everything a profile's names rest on is decided from the written steps alone" is already not quite true.**
  `ProfilePartition::denotes` says of a block's piece: "held at any member … which no value-free reading
  can bound: a member past the count resolves `Vanished` at evaluation". So the static answer is already an
  **upper bound on what evaluation can draw**. The question is not "refuse or fake", the plan's two answers,
  but how to extend that bound to a step whose pieces are keyed by an edge name instead of an index value.
- **The three questions are one.** Each asks who states a fact the body already holds. Each wrong answer is
  the profile stating it again: a faked piece, an index into a side list, a centre derived from a neighbour.
- **No static reader needs a piece list**: only whether a step is still here, whether a name could be drawn,
  and whether a piece is straight.
- Not a question: a face loop with no `on`, inside an `Each`, or on a frame that is no `PoseDef::FaceChart`
  is a door refusal, like `trace_fault`'s.

## 1. What each reader means for a read loop

Terms: a **drawn step** has pieces fixed by its verb (N1's role table). A **read loop** is the new form, one
step, pieces known with the body. **Face piece** is its locator, `{ step, edge name }`.

| Reader | Answer |
|---|---|
| `walk`, `shape`, `loop_shape` | The kernel-loop entry is an enum: step shapes, or `Read`. A read loop is closed by its form, has no step shapes and no transition to fault. |
| `structure` | Per loop: the piece list, or `Read(step)`. |
| `partition`, `denotes` | The partition holds the read steps beside `blocks`. It `denotes` any face piece, run or corner whose pieces all spell one read step, and no drawn-piece locator at that step. Unbounded as a block's member is; an edge not on the loop is `Vanished` at evaluation. |
| `ProfilePartition::straight` | Three answers, not `Option<bool>`: straight, arc, **read at evaluation**. `pose2`'s `line_fault` passes the third on, and evaluation refuses an arc typed. (So a revolve about a straight edge of the face is writable.) |
| `reshaped`, `Reshaped::took` | A kept read loop loses nothing to a reshape: no edit of the *other* loops can change the face's edges. `stranded_steps` reports a dropped one as `Took::Step`, with no body. That is why the name holds the step id, though the edge alone tells pieces apart. |
| `pieces`, `pieces_listed` | They need the body. Inside an evaluation they answer; outside they refuse typed as trace steps do (`TraceStepFault::Unevaluated`). |
| `coincide` (`lies_on`'s `bounds`) | Reads `pieces_listed` at the nominal with no evaluation, so it answers `false` for the **whole** profile. That is already so for any profile reading a trace; see "Off the question". |
| step handles, viewer | One row, "outline of this face" or "hole through *e*", with no slots. Its pieces are listed from the evaluated `ProfilePieces`. |
| `WrittenAt`, `eval/anchor.rs` | The lowering hands the walk each kernel step's source edge; the anchor pairs a canonical segment with it instead of indexing the verb's role list. |

**Ratified text this changes.** `names/README.md` N1: "One namer: the walk's schedule. A walk of the written
steps, with no values, decides the pieces" gains a second case: for a read loop the namer is the face's loop
on the body (one kernel step per edge, so namer and replay still agree by construction). "The locator" gains
the face piece. I could not trace who wrote the sentence (`git log -S` shows only merges here).

### What a person sees

- **The bore changes radius.** Nothing stored changes. The loop is read again, the circle is lowered at the
  new radius off the edge's carrier, and the elbow follows. Every wall name is unchanged.
- **A corner of the face is filleted upstream.** The outline gains an arc with a tangent joint at each end.
  Its wall is named by the blend's own rim edge, and walls from untouched edges keep their names. The two
  edges beside the corner are *shortened*, and a blend names what is left anew (N4, `BandCut`). Their walls
  keep a downstream selection **only if the sweep's table takes over the face body's shortened-edge record
  for the edges it read** (N4), which I recommend. Otherwise the selection resolves `Vanished` with the new
  wall offered: the gap of `work/refs/a-blends-band-is-renamed-when-its-edge-is-shortened-upstream.md`.
- **A keyway is cut through the bore.** `Outer` is untouched. For `Through(rim)`, see §2.
- **A loop is added or removed while a fillet names a wall off the face's loop.** Adding or removing *another*
  loop: the `SetProgram` keeps the read step, `Reshaped::took` takes nothing, the fillet stands. Removing the
  face loop: the edit reports the fillet's selection stranded at once, and for good, as for any dropped step.

### Alternatives, and why each loses

- **The static doors refuse it typed.** Then any `SetProgram` on a profile holding a face loop and a named
  kept step is refused (`reshaped` maps a `partition` refusal to `EditError`), and `pose2` goes blind for the
  whole profile: a refusal that breaks unrelated edits.
- **One stand-in piece or run, checked at evaluation.** The partition holds a piece nobody can name, says the
  loop is one wall, and `straight` gives a definite wrong answer, in a type `Reshaped::took` compares.
- **Keep the last evaluation's piece list in the document**, or **hand the static doors an evaluation.** The
  first is a derived value kept in step by hand, stale after any upstream edit. Both break `Reshaped`'s
  contract: "no value is read, so the same values written by any door report the same".

## 2. What is stored for a hole, and where

**Recommended:** `LoopProgram::Boundary(Outer | Through(read))`, the read an `Edge` selection at a seat named
for its loop. The face is the chart's and is stored nowhere else.

- *Why not `DrawnOn` by place, as `OnTrace { face: u32 }` does.* A traced face is stated apart because several
  steps read one face. Exactly one loop reads a hole's edge. By place, an index out of range and a listed
  edge no loop reads are both representable, and kept right by a door check; in the loop neither exists. It
  costs `LoopProgram` a read parameter beside its slot parameter.
- *Also lost: the face loops listed in `DrawnOn`.* A face loop in a free profile or a block becomes
  unwritable, but their place among the written loops is fixed, and a loft pairs holes in written order.

**A fork inside it, for Ev: what `Through(e)` reads when `e` is divided.** It names a *loop*, by an edge.
- (a) **N5 as it stands:** `e` must denote one edge. A keyway that leaves the rim in one stretch follows; one
  that leaves two stretches (two keyways; or today, a cut inside one arc of a two-arc rim, until PR 7454)
  refuses and offers the parts. One rule for every selection.
- (b) **The loop that holds everything left of `e`:** resolves when every remaining stretch lies on one hole
  of the face, however many there are; refuses when none is left or they lie on different loops. Nothing can
  land silently on a part, since the loop holds all the parts. It needs the table to list every stretch,
  where `NameTable::denotes` answers only for one.
- I lean **(b)**, *unsure*: the hole is not divided when its rim is, so (a)'s refusal is about the proxy and
  not what the author picked. It reads PR 10510's "a divided one refuses" as being about a selection of the
  edge itself. (a) is the reversible start, since (b) resolves strictly more. The probe's first check 1 says
  how often (a) bites.

## 3. A piece after a tangent joint

**Recommended: `.tangent()` then the self-aiming leg carrying the edge's own carrier**: `line_to(p)`,
`arc_to(Center { c, winding, p })`, `ellipse_to(Stretched { .. })`; the close by `StartArriving`. One rule for
all three carriers: `ellipse_to` has no bearing-taking form, and the spec already picks `line_to(p)`.

- **What it makes true.** Each lowered piece lies on the edge's carrier as read at the lane, and depends on no
  neighbour (NS3's locality, in geometry). A wall swept from it is on the body's own carrier *by identity* at
  the symbolic lane, which the spec's "its walls lie on the pipe's own carriers" and the union of elbow and
  pipe need. With `End { p }` the centre is derived, equals the carrier's only to rounding, and is unchecked.
- **D1 and invariant 2.** The lattice's rule is that what declares a joint "also constructs or checks it".
  `Center` after `.tangent()` is the *checked* arm (`DepartureOffDirection`, and `p` against the circle);
  `End` is the *constructed* arm. Either is one decision inside the lattice, so D1's "never both" holds in
  both. Across layers the tangency is decided in `topo` (U1) and then *checked* in the lattice; a check can
  only refuse, so no two verdicts can differ. `End` avoids that second read, and pays with an unstated,
  unchecked claim about the carrier, the fact that matters downstream.
- **What it leaves possible that should not be:** a certified body whose lowered joint fails the lattice's
  margin, a refusal on a legal loop. *unsure* that it cannot happen at `Sym<Interval>` over a box of width:
  **probe `.tangent().arc_to(Center)` on U1's stadium and filleted box at all three lanes before building.**
  If it escalates, the recourse is in the lattice's check (an identity zero, as PR 9656 gave the touch).
- **Reversible:** yes. The lowering is not persisted, and the names do not depend on it.
- Also lost: a `ProfileLoop` table built directly. Its tangent joints are decided from its numbers, the
  re-decision U1 exists to prevent.
- A run of face pieces on one carrier (today's two-arc rim) is one wall, as for drawn pieces; its name spells
  them as a set, in name order (NS1), since no authored order exists.

## For the orchestrator

- **Confidence.** The static doors as an upper bound with a typed `Read` arm: *likely* (the block precedent
  is exact for `denotes`; `straight`, `structure` and `walk` need arms it did not). Step id in the name,
  vertex by the body vertex's name: *likely*. The read in the loop: *likely*. `Center` over `End`: *likely*.
- **Needs Ev:** the N1 "One namer" amendment and the new locator (a persisted name form on a ratified page);
  the fork (a)/(b). `[variables.kinds]` needs no change.
- **Not checked:** how a blend names the edges it shortens and whether the sweep can carry that record (read
  from the README, not the code); whether `LoopProgram` can take a read parameter without disturbing SELFREF's
  document reads on the same hop. Nothing was built or run.
- **SELFREF:** `pose2::DrawnPiece` and the 2-D pose reads of a drawn piece will meet the face piece; it needs
  the same variant, or those reads refuse a face piece typed.
- **U1's `Cusp`:** passing the refusal up is right for U2; lowering it by `.cusp()` is a later choice.
- **Off the question, to file (COINCIDE), by reading:** `coincide`'s `lies_on` calls `pieces_listed` with no
  traces, so for a profile that reads a trace it answers in silence that no vertex bounds any run. Face loops
  widen that to every profile holding one. It should read the evaluated profile's `ProfilePieces`.
- **Spec correction:** U2's lowering list ("`arc_to(End { p })`") and the plan's "What U2's lowering writes"
  change under §3.
