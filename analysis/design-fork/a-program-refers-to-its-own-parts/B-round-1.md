# Designer B report: what a stored profile holds for `Start`, `Next` and a same-copy piece

## Recommendation (likely)

**Store no `Start` and no `Next`. A reference to a part of the program is a read of a variable or of a piece at a key of `Count` expressions, and a leg closes its loop when the point it ends at is the same read as its entry's.**

It is one concept with three faces, and two of them need Ev:

1. **Same-copy piece (item 3): not a fork.** A piece read's member key becomes one `Count` slot per enclosing block index, as every family read already has (`BodyRead { read, at }`, VARIABLES VR4). "This copy" is the key `k`. (sure)
2. **`Next` (item 2): the entry points are a named `Point2` family `P` over `k`, and the target is the written read `P[(k + 1) mod N]`.** `Next` stays only as façade sugar that writes that read. (likely)
3. **`Start` (item 1): the closing target's point slot reads the variable that `start(p)` holds.** The document says "closes" in no other way. The kernel keeps its structural `Target::Start`, and lowering emits it when the two reads are identical. (likely; the alternative C below is defensible for the plain loop)

**Why:**
- Once every point argument is a `Point2` variable, "a target that reads the entry's own point" can already be written, so it has to mean something.
  - If it closes, the token is a second spelling of it.
  - If it does not, the document can hold a chain that ends bit-exactly on its entry and is open, and a ring cannot close without a magic token.
- `[repetition]` already rules the general form: "`Count` arithmetic is exact and includes `mod`, so a ring's neighbour relation is one statement", and "the document stores no preset". `Next` is a preset.

## Premise check

The statement's framing, "a part the program cannot name by a fixed address", is right, and it understates the gap. What I found in the tree:

- **One type means two things.** `DrawnPiece` and `ProfileEdgeRef::Piece` carry `member: MemberAt = Vec<(VarId, u32)>`, which is literal integers.
  - That is right for a *name*: the value that an evaluation produces and a selection stores.
  - It is wrong for a *read inside a definition*, which is evaluated once per member and must be able to say `k`.
  - `Pose2Def::Along { piece: DrawnPiece }` (`pose2.rs`) already uses the name as the read.
  - The open row `work/repeat/a-selection-cannot-name-a-repeated-piece-by-an-index-expression.md` is the same gap seen from a 3-D selection. It should be answered by the same type, though it need not be built now.
- **`Next` already means two things in ratified text.** PATHS §2 *Composition*: `P[(k + 1) mod N]` in the plain ring, `P[(k + 2) mod N]` in the rounded ring. At the last copy it also becomes `Start`.
- **`Start` changes what a step draws.** `Line::along(pose)`: "its point only fixes the line, and need not be on the path". With `Start` the same form draws on to the entry and closes (§2 fillet table, "with `Start`, the seam fillet"). §2a item 4 then has to forbid `ends_at(Start)` to avoid a second spelling.
- **So the rounded ring's last copy has other pieces than its siblings** (a run-out to the entry). That contradicts "a motif whose copies differ in structure is a function over the one chain". The token hides it.
- **Where `P` is written is unruled.** The ring row says "the ring's `P` is its own written start point reading `k`", but `start(P[0])` stands outside the braces, where a read of `k` refuses. The row defers this to SELFREF. This design supplies it.

## The recommended final state (A)

**Terms.**
- *Entry*: the `start(p)` step of a chain.
- *Key*: the list of `Count` slots on a read, one per index, outermost first.
- *Piece read*: `{ step, role, at: key }`, the form a definition stores.
- *Piece name*: `{ step, role, member }` with integers, what evaluating a piece read in a member gives.

**Rules.**
1. **A piece read carries a key.** `Centre`, `Vertex`, `Heading` and `Along` hold a piece read.
   - Outside any block the key is empty.
   - Inside `each k { … }`, a read of this copy's piece is keyed `k`.
   - A definition that reads `k` may only be read inside the braces. That is `[repetition]` *Containment* as it stands, so the stray-read refusal comes free.
   - "Only a later step may read a piece" compares (member, step) in drawn order. It is decided at the door when the key is the bare index, and at the evaluated count otherwise.
   - A key out of range is unresolved and typed, as `[repetition]` already says.
2. **A point or direction that varies by copy is a named family read at a key**: `P[0]`, `P[(k + 1) mod N]`. This needs no new mechanism once `Point2` reads carry `at`.
3. **Closure.** A leg whose end point is the same read as its loop's entry point (same variable, keys equal as exact integers) closes the loop.
   - No coordinate is compared. A second point that merely evaluates equal, or is provably equal, does not close.
   - This keeps DESIGN's "a proof may only quiet a finding".
   - A point slot that is not where a leg ends never closes (a `Via` q, a centre, `Line::along`'s point).
4. **The seam fillet is `fillet(from, r, Line::ends_at(entry point, direction))`**: `ends_at`'s ordinary meaning with rule 3. `Line::along` keeps one meaning.
5. **`Start`'s direction is a `Direction2` like any other**: the entry director's own variable, or `Heading { first piece }` where a self-aiming leg left the entry. The longer §1b already defines it so.
6. **`Start.arrives_tangent()` is a declaration on the closing leg**, not a second target token (`StartArriving`).
7. **VR2 gains one sentence**: a loop's closing step reads its own entry's point and direction, and is no second reader. It parallels the sentence on a placement's mate sides. The entry point stays identifiable as "the start of loop 2", which is what the one-reader rule protects.
8. **Surfaces.** Python's `Start`, `Next` and `ring(...)` are sugar that write these reads. The editor shows "start" where a target reads its loop's entry. Display is recognised from the program, as `[repetition]` says of presets.

**Worked example: a plain ring.**

```text
{k in 0..N: P = point(R·cos(scalar(k)·turn/N), R·sin(…))}   # a named Point2 family
start(P[0]); each k { …steps…, line_to(P[(k + 1) mod N]) }
```

- Copy `N−1` targets `P[0]`. The entry reads `P[0]`, so the leg lowers to the kernel's `Target::Start`.
- The intermediate joins are one read at one key.
- At `N = 0`, `P[0]` leaves the range and the ring refuses, as ruled.

**Worked example: the rounded ring.**

Its close becomes a written step after the run:

```text
… each k in 0..N−1 { .tangent().fillet(Ahead, r, Line::along(Pt[(k+2) mod N], D[(k+2) mod N])) }
.tangent().line_to(<entry>)
```

- The line can be declared `arrives_tangent`. Every copy then draws the same pieces. (likely; I did not check it against PR 11378's stored `Line`.)

**What it leaves possible that should not be.**
- **A ring written with the wrong modulus** closes early or never. That refuses at the evaluated count, naming the member, and not at the value-free run check.
  - PR 8561's guarantee ("grammar cannot depend on the count") holds for everything but which copy closes.
  - The ruled text already excepts that: "but for a last copy that targets `Start`".
- **Re-pointing the `start` slot to another variable** leaves the close reading the old one. That is a loud refusal: the chain does not close, or the variable is gone. The editor's gesture should move both in one edit.

**Reversible?** Yes. A token can be reintroduced as a stored abbreviation of the read. The reverse direction is the migration that is owed now.

## Alternatives and why each lost

- **B. Keep `Start` and `Next` as stored tokens, defined as reads.** This is today's text.
  - It keeps two spellings of "ends at the entry".
  - It keeps a `Next` whose offset depends on the ring, and a `Line::along` whose drawing depends on its argument.
  - Ev's 2026-12-08 note rejects it.
- **C. `Start` as a stored read by locator**, with rule 3 seeing through it. Two forms:
  - *A new definition `Entry { step: the start step, at }`.* The close follows the entry when its slot is re-pointed, and VR2 is untouched. But it is an alias of a slot, not a read of geometry. VR4 and VR8 have no such thing. A ring's copies have no `start` step, so `Next` still needs the family and there are two mechanisms.
  - *`Vertex { first piece }`.* It needs nothing new, but it strands whenever the first drawing step is replaced.
  - **If Ev weighs the re-pointing hazard above the VR2 sentence, C-`Entry` for the plain loop plus A for everything else is coherent.** I lean A, for one mechanism.
- **D. An explicit `close` step or flag.** PATHS says "There is no `close()`". It either repeats the entry's point or leaves the last target unwritten, and a ring's last copy would again differ from its siblings.
- **E. An implicit same-copy rule for item 3**: an empty member inside a block means "my copy". One locator would then mean different pieces by where its reader stands. DM3 and VR4 chose written keys.

## Ratified text this changes

- **PATHS-DESIGN §2 *Closure***: the heading and the body ("the `Start` token", `Line::along(Start)`, `Start.arrives_tangent()`, `StartArrivesTangent`).
- **§2 *The state***: "values the program names (`Start`, `Next` in a run, …)".
- **§2 *Composition***: the ring and rounded-ring bullets.
- **The fillet table's `Line::along` row.**
- **§2a item 4's last sentence**: "`Start` is no end for it".
- **§1b's `Start` sentence.**
- **`crates/editor-core/VARIABLES.md` VR2**: the added sentence.
- **`names/README.md`, "The locator"**: the read against the name.
- **`[repetition]` and `[variables.poses]`**: unchanged. The design follows from them.

**Provenance.**
- **The `Next` text** came with PR 8561. Its comments show Ev probing the run check, and nothing in Ev's words on `Next` itself.
- **The `Start` token** is from PR 124, restated by 8631. `git log -S` finds only the restatement commits (`fcfb5cf5d7`, `c4344dd2e2`).
- **Ev's words on the token** I could not find. The 2026-12-08 note is relayed in the SELFREF row, and is not in 8631's five comments or one review comment.
- **Ev's own words that bear on this**:
  - PR 6289: "strange for it to not go all the way and actually name parts of the path as variables";
  - PR 6346: a "family of different representations with a shared api".

## For the orchestrator

- **One question or several:** one PR, two asks.
  - Closure by identity, with the VR2 sentence.
  - `Next` as a written key, with the rounded ring's close as its own step.
  - Item 3 is a build-level type change that the units being cut should adopt: `Pose2Def` holds a piece read with `at: Vec<S>`. `MemberAt` stays for names.
- **Not checked:**
  - **Yielding a `Point2` family.** Whether the index that a profile block takes whole can yield one that is read at `P[0]` outside the braces. `LoopProgram::Each` takes a document-level `index(N)`, and `IndexSeat::Binder { yields }` exists. I did not trace a pose-kind yield.
  - **Bit-equality of the heading.** Whether `Heading { first piece }` is bit-equal to a written entry bearing for an arc first piece. Rule 5 sidesteps it by reading the director's variable where one is written.
  - **The branches in flight.** I read main only, and neither `selfref/point2-argument` nor PR 11378.
- **Affected rows:**
  - `a-ring-closes-each-k-from-its-start-point`: its "the kernel receives the `Start` target" test survives. Its "`Next` is only legal in a ring" refusal disappears.
  - U3 and U4 of SELFREF: the piece read.
  - `a-selection-cannot-name-a-repeated-piece-by-an-index-expression`: this answers its question with "a read that carries a key".
- **Defects off the question:** none filed. The tree is read-only for me. Worth a row: `Pose2Def::Along` stores a piece name where a read is meant, so a revolve axis along a piece inside a block can only name a literal member.
