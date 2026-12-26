# Report: how a profile's stored program refers to its own entry, the next copy, and a piece of the current copy

## Recommendation

**It is one question with one rule, and three consequences.**

> **A profile refers to a part of itself as anything refers to anything: by a variable, or by a read of a named thing, with one `Count` key for each index around it. A step that ends at its own loop's entry closes the loop, and "at the entry" is decided by what the step reads, never by coordinates.**

1. **`Start` is an ordinary read, and closing follows from it.** (likely)
   - The document stores no `Start` target. A target holds a `Point2`, as every point argument does.
   - The entry gets an address of its own, the id of the loop's `start(p)` step. `Vertex` and `Heading` may read it as they read a piece.
   - The loop closes when the target is the same point as the entry *by identity*.
2. **`Next` is not a reference to a part, and it goes.** (likely)
   - It is stored as what the ratified text says it means, `P[(k + 1) mod N]`: an indexed read of a family of written points.
   - At the last copy that is `P[0]`, the same variable at the same key as the entry reads. So rule 1 closes the ring, and there is no second mechanism.
3. **A piece of the copy being drawn is a read with a key.** (sure)
   - The locator in a *definition* holds a step, a role, and one `Count` read for each block around the step. Inside `each k`, this copy's arc is `Centre { (s, Arc)[k] }`.
   - A *name* keeps fixed integers, because it says which copy an entity came out as.

Items 1 and 2 need Ev: they change ratified text, and item 2 departs from the letter of Ev's recorded note on `Next`. Item 3 is `[repetition]` applied ("a read at a full key is one member"). It can go in the same diff as a stated consequence.

## Premise corrections

- **`Next` cannot be "read like any other earlier part".** The next copy is not drawn yet, so a read of its entry breaks §1b's "only a later step may read a piece". It is also circular: the next copy starts where this one ends, and this one would end where the next one starts. `Next` means something only because the points `P` are written independently of the drawing. (sure)
- **`Next` already names two different things in ratified §2.** In the sharp ring it is `P[(k + 1) mod N]`. In the rounded ring it is `P[(k + 2) mod N]`, over `0..N−1`. There it is not the following copy's entry either, since that copy starts at a tangent point. No single definition of the token covers both; the indexed read covers each as written. (sure)
- **Nothing in the ring's steps says where `P[k]` is.** `start(P[0]); each k { …, line_to(Next) }` has lost the old `from P[k]`. A stored token would have to derive `P` and the offset from somewhere. The read states both.
- **`Start` bundles three things:**
  - a position, which is the variable that `start(p)` holds;
  - a direction, which is the written director or, after a plain-point entry, a read;
  - the act of closing.

  The first two are already values in this scheme, so only the third needed deciding.
- **"The locator is a list of fixed member numbers" is right for names and wrong for reads.** `DrawnPiece` in `pose2.rs` borrowed `MemberAt` from the name type. A body read (`BodyRead { read, at }`) already holds index expressions.

## The design as a final state

### Same point, by identity

Two reads are the same point when they expand to one variable at one key. This is VR8's rule ("two slots reading one variable are equal, two typed `5 mm` are distinct"). It also extends ruled Q15 of PR 6346, where `Centre` of a verb that holds its centre as a `Point2` expands to that point. Here:

| Read | Expands to |
|---|---|
| `Vertex { entry of step s }` | the point that `start` holds |
| `Vertex { first piece }` | the same, since that piece starts at the entry |
| `Heading { entry of step s }` | the written director; or `Heading { first piece }` where a self-aiming leg left the entry |
| `P[e]` | the family `P` at the integer `e` evaluates to |

- Keys are integers, so comparing them is exact at every scalar.
- A slide by a length that happens to be 0 is a different read, and never closes a loop.
- PR 7263 gave Ev this same reason for the ring: it "closes by reading one value twice and compares nothing".

### Why the entry needs an address of its own

- An unnamed variable has one reader (VR2). Without an address, every loop would need a named start point in order to close.
- `Vertex { first piece }` is the wrong stored form. A leg inserted before that piece, or its deletion, would stop the loop closing. The `start` step is in every chain, and its id survives such edits.
- The entry is a place and not a piece, so it is no `PieceRole` and never appears in an edge's name. The argument types say so:
  - `Vertex` and `Heading` take *a piece or an entry*;
  - `Centre` and `Along` take *a piece* only.

### Closing

- **A leg closes where its end point is its own loop's entry.** Elsewhere (a `Center` c, another loop, another profile on the same frame) the same read is only a point.
- **`Line::along(point, dir)` closes where both are the entry's.** That is the seam fillet. With the entry's point and some other direction it is only a line through that point, which is what `along`'s point means everywhere.
- **The tangent mark is not part of the reference.** `Start.arrives_tangent()` declares the seam joint. It stays as a mark on the arriving leg, for legs whose own data fix how they arrive.
- **Where a target carries a direction** (`arc_onto`, the `Via` arrival), reading the entry's own direction says it. So `Point(p, dir)`, `Start(dir)` and `StartArrivesTangent` become one form, a point and a direction. This still obeys "a smooth joint is said, never inferred": the author wrote *the entry's direction*, and a direction that merely equals it is still refused. `along(Start)` already works this way. (likely)
- **The kernel keeps `Target::Start`.** It is the lowered form, in a crate that has no variables. Lowering writes it where identity holds, so the kernel never receives a point near the entry.

### Worked cases

```text
start(p) … line_to(Vertex{entry})       closes; the surfaces may go on writing Start
start(p) … line_to(p)      p named      closes. Today it lands on the entry and is refused as unclosed
start((0,0)) … line_to((0,0))           two written points: does not close, as today

P[i] a family of written points, i in 0..N
start(P[0]); each k in 0..N { …, line_to(P[(k+1) mod N]) }      closes at k = N−1
start(P[0].point).angle(P[0].dir).fillet(Ahead, r, along(P[1]))
  each k in 0..N−1 { .tangent().fillet(Ahead, r, along(P[(k+2) mod N])) }

each k { …; s: arc_to(…); …; arc_to(Center{ c: Centre{(s, Leg)[k]}, … }) }    concentric in each copy
```

`N = 0` still refuses, through the read of `P[0]`, with no rule of its own.

### Why the key `[k]` is written, not implied

- A definition holding `[k]` *reads k*. `[repetition]`'s containment, per-member evaluation and the stray-read refusal then apply with nothing added.
- A bare read meaning "this copy" would vary by copy while mentioning no index, so each of those would need a second mechanism.
- An editor pick inside the braces writes the key.
- A locator with the wrong number of keys refuses at the door.

### What is checked where

- **At the door, with no count:**
  - the number of keys;
  - for a read outside the block, or at the key `k` itself, that the read step comes earlier;
  - that the chain's last step reads the entry, or the entry's family at a key that reads `k`.
- **At evaluation, for any other key:** the copy must be in range and already drawn. The ring must close at its last copy, and at no earlier one. A refusal names the index and the two members. This follows ratified §2: "Whatever reads values is judged at the count it evaluates to."

## What it leaves possible that a token would not

- **A wrong modulus can be written**, such as `P[(k + 1) mod M]`. It is loud: the loop closes early or not at all, and refuses at evaluation. A `Next` token would exclude it at the door. Written with the block's own `N`, no change of count can break it.
- **A profile's grammar now depends on its variables' definitions**, not on its payload alone. Redefining a named point can close or open a loop, so that edit has to re-check the profiles that read it. The ruled order check already follows definitions the same way.
- **The piece list must admit the seam fillet's `RunOut` on a ring's step**, since only the closing copy draws it. That holds under every option.

## Alternatives, and why each lost

- **A. Leave `Start` and `Next` as tokens.** Coherent, with ring closure certain at the door. It contradicts Ev's recorded note. It also makes one point two things: `line_to(p)` with the entry's own `p` lands on the entry and does not close.
- **B. Only a read of the entry's address closes; `Next` stays as the ring's form.** This is the strongest alternative, because closing is visible in one place and the door knows it. It loses because `Next` keeps two meanings, the ring needs a second closing rule, and `line_to(p)` stays a trap. **If Ev finds closing by a shared variable too implicit, this is the fallback**, with `line_to(p)` refused by name. Moving from B to the recommendation later only admits more programs; the reverse breaks some.
- **C. `Next` as an address, "the entry of copy k + 1".** Circular, and read before it is drawn. Not coherent.
- **D. Address the entry as `Vertex { first piece }`, with no new form.** Smallest vocabulary, but edits at the front of the loop break it.
- **E. A lone `Entry` definition with no step id, meaning "this loop's".** It survives a loop being copied, but its value depends on who reads it, so a named one shared by two loops would mean two points.
- **F. For item 3, bare reads that mean the current copy.** See above. A bare read also cannot be made from outside the braces, so keys would still be needed.

## Principles

- `[one-way]`: one way to refer, and one closing rule.
- `[repetition]`: full-key reads, and "a ring's neighbour relation is one statement" with `mod`.
- `[variables]` with VR4 and VR8: a slot holds a read, and identity is by id.
- `[intent]`: the stored form is what the author means by "back to where I began".

No new principle is needed.

## Ratified text to change

- **PATHS §2 *Closure***: replace "Targeting `Start` closes the loop…" with the rule at the top. `Start` stays as how the surfaces spell a read of the entry.
- **PATHS §2 *The state* and *Composition***: drop `Next`, and write the two indexed reads into the ring examples.
- **PATHS §1b**: `Vertex` and `Heading` also read an entry; a locator carries a key for each block around its step.
- **PATHS §2a items 4 and 6, and §3**: they follow from the closing rule.
- **`names/README.md`**: no change to names. Add one sentence saying that a read's key is an expression and a name's is integers.

**Provenance.**
- `Next` and its formula are orchestrator text in PR 7263, which Ev approved as a plan ("(a) is good! this plan sounds good"). They were re-spelled in PRs 8631 and 8561.
- The `Start` sentence the brief quotes is a session's record, in PR 8790, of a conversation with Ev. I found no comment by Ev on 8561 or 8631 that says it, so quote it as recorded.
- I did not trace who wrote the *Closure* clause.

## For the orchestrator

- **U1 (in progress):** the point slot should be a *read* that can later carry keys, as `BodyRead` is, serialized bare when it has none. A bare `VarId` would have to be reshaped for the ring.
- **U3 and U4:**
  - Add the entry as a readable place, and build the locator with keys from the start. `Pose2Def::Along`, already landed, changes with them; a revolve's axis then reads hole 3 as `[3]`.
  - Drop ruled Q3's refusal of a read of the first piece's start once REPEAT's four-verb retirement lands. By §2 the seam fillet then moves no earlier piece. If U3 lands first, that refusal is still needed.
- **The ring unit's row** still describes `from P[k]`, `to Next` and a door rule for `Next`. Re-cut it. It also needs `Point2` and `Direction2` families that can be read at a key.
- **`work/repeat/a-selection-cannot-name-a-repeated-piece-by-an-index-expression.md`** has the same shape, and the keyed locator probably answers it. I did not weigh it.
- **Not checked:**
  - that a binder can yield a `Point2` family in code today (VR3 says every kind has families);
  - U1's branch, which is not on the remote;
  - anything by running it.
- **Not settled by any text:** a ring whose copies meet smoothly at `P[k]`, other than the rounded one. By the rule here, the mark on the arriving leg would be needed at the last copy, while each inner joint is declared by the next copy's `.tangent()`. The ring unit should refuse or settle it.
