# Round 2, designer A

**Where I stand.** 1: I hold (an address for the entry). 2: I move to `ends_at`, and every copy of a rounded ring is then alike. 3: I move to the mark, everywhere.

## 1. How a closing target reads an unnamed entry: hold, by address (likely)

| Case | Address of the `start` step | The variable `start` holds, with a VR2 sentence |
|---|---|---|
| Start slot re-pointed to another point | Still closes, on the new point | Opens (loud). The close must be re-pointed in the same edit |
| A coordinate of the start edited | Still closes | Still closes |
| Entry point named and shared | Closes, whether the target reads the address or the name | Closes |
| Loop copied | The address is remapped with the loop's other piece reads. Missed, it reads the old loop's entry: loud | An unnamed point is copied with both its readers. A named one is shared, so both loops start there |
| Step inserted after `start` | Nothing changes | Nothing changes |
| `start` step replaced under a new id | Unresolved, loud | Closes if the new step reads the same variable |

- **The deciding argument.** "Back to where I began" is a statement about the entry, not about the value that it holds today. The address keeps it through a re-point, and the variable does not.
- **VR2's sentence covers too little.** It excuses a *closing* step. An arc centred on the start point, or a later loop that reads it, would still need the point named. The address makes the entry readable by any later step, which is what Ev's recorded note asks for.
- **The other's objections, answered.**
  - *"An alias of a slot; VR4 and VR8 have no such thing."* Ruled Q15 (PR 6346) has it: `Centre` of a verb that holds its centre as a `Point2` expands to that point. `Vertex { first piece }` is an alias of the entry too.
  - *"Two mechanisms, since a ring still needs the family."* There is one, the same point by identity. The address expands to whatever `start` holds, which in a ring is `P[0]`. So a ring closes by `P[(k + 1) mod N]`, and a leg after a run may close by the address.
- **What I grant.** The variable form adds no new kind of read, and it is coherent. My argument on named start points was answered by the VR2 sentence; the re-point and the non-closing readers were not. The other report calls the entry address coherent as well, if Ev weighs re-pointing higher.

## 2. The seam fillet: changed, to `Line::ends_at(entry, …)` (likely)

- **What moved me.** My rule needed a second clause for `along` alone ("closes where both point and direction are the entry's"), because `along`'s point is not where the step ends. With `ends_at` the rule is one sentence: a leg closes when it *ends* at its entry.
- **It also fixes the pieces.** `along` always draws run in and arc; `ends_at` always draws run in, arc and run out. So a step's pieces follow from its written form, and my caveat that a ring's piece list must admit a `RunOut` goes.
- **The ratified ban had a reason, and it lapses.** PATHS §2a item 4 (longer text) barred `Start` there as "a second closing spelling beside the seam fillet", adding "if one appears, it is an addition here". If `along(Start)` retires, `ends_at` is the only one.
- **It can say more.** A last side that arrives at the entry at a corner becomes one step.
- **`along` through the entry's pose is then ordinary.** It ends at the tangent point and closes nothing.
- **Rounded ring: every copy is alike.** The close is a leg after the run:

```text
start(P[0]).angle(D[0]).fillet(Ahead, r, along(P[1], D[1]))
  each k in 0..N−1 { .tangent().fillet(Ahead, r, along(P[(k+2) mod N], D[(k+2) mod N])) }
  .tangent().line_to(entry, arriving tangent)
```

  - The geometry is unchanged: the longer §3 row already checks a `line_to` from an `along` tangent point against the arrival line. The last straight is named by `line_to`, with no member.
  - The other report says the line "can be declared `arrives_tangent`". It must be: an undeclared seam with no turn refuses (`SeamTurnWithinTolerance`).
- **The sharp ring** still closes in its last copy. That copy draws the same pieces as the others.

## 3. The tangent seam: changed, to a mark (sure for legs, likely for direction slots)

- **What moved me.** The joints inside a loop. `arc_onto(p, d)` then `.angle(d)`, both reading one `d`, is refused today and offered `.tangent()`. My rule would have declared the same joint at the seam merely by reading `d`: two rules for one question.
- **Ratified text says so.** The longer §3 table calls it "the ONE arrival declaration, because every zero-turn joint is a declared tangent joint (Ev, in-chat, 2026-09-02)". My argument that reading the entry's direction already says it is answered.
- **Final form.** The mark mirrors `.tangent()`. Where a leg's data fix its arrival, the kernel checks the mark. Where the leg has a direction slot (`arc_onto`, the `Via` arrival, and now `ends_at`), the slot holds a written direction *or* the mark, which supplies the entry's. So direction and mark are never both written.
- So closing reads points only, and no rule compares directions.

## A `Point2` family read at `P[0]` outside the braces

- **Ratified text admits it** (sure). `[repetition]`: a binder yields names, "each a family of its kind"; "a read at a full key is one member anywhere". VR3: "every kind has families". VR4: a read carries one `Count` per index. `P[0]` reads no `k`, so the stray-read refusal does not apply. "No pose is constructed from an index" is about placements: `each k { circle(c(k), r) }` already has coordinates that read `k`.
- **Code: half** (read, not run).
  - *Yielding is there.* `Doc::yield_rule` asks only that a yield is live, is no index, and reaches the binder's index. It asks no kind.
  - *Reading at a key is not.* Only `BodyRead` carries keys. No scalar or pose read does, and `VarEnv` holds one value for each variable.
  - *One gap to close with it.* `Doc::read_fault` refuses a family read whole only for a `Body`, and `Reach::of_read` answers nothing for a yield. So a bare `P` outside the braces would pass both. The door must refuse it.
- **So the ring unit needs a prerequisite:** a keyed read of a `Point2` and a `Direction2`. It is not only a lowering rule, as its row says.
- **A tension in the text, not of our making.** `[repetition]` says "a binder with no yield is refused", yet a block's index usually yields nothing. `chains_of` lets it pass, because the profile does not reach the index. A rounded ring has two indices: `P`'s over `0..N`, and the run's over `0..N−1`, which yields nothing. One sentence should say that a block is a use of its index.

## Wrong in the other report

- "The `Next` text came with PR 8561." It is in PR 7263's body already, which Ev approved as a plan.
- Its rounded ring leaves unsaid that `P`'s index is not the run's.

## Recommendation to put to Ev

**Rule.** *A profile refers to its own parts by ordinary reads, each with one count for every index around the part. A leg that ends at its own loop's entry closes the loop, and that is decided by what it reads, never by comparing coordinates.*

1. **May "back to the start" be a read of the entry, with closing following from it?**
   - The entry is named by its `start` step, and later steps may read its point and its direction. A leg closes when its end is that point: read by this address, or through the same variable at the same key.
   - There is no stored `Start` target. The surfaces may still show and accept the word.
   - *Closest alternative:* the closing leg reads the variable that `start` holds, with an exception to the one-reader rule. It loses because re-pointing the start would open the loop.
2. **May `Next` go, and a ring write its next point as `P[(k + 1) mod N]`?**
   - `P` is a named family of points. `Next` cannot be a read of an earlier part, since the next copy is not drawn yet, and today it means `k + 1` in one ring and `k + 2` in the other.
   - The cost: a wrong modulus refuses when the count is evaluated, and not at the edit.
3. **May the seam fillet be `ends_at` the entry, with `along` never closing?**
   - Then a fillet's pieces depend only on its written form, and a rounded ring's copies are all alike, closed by a leg after the run.

**Unchanged:** a tangent seam is still declared by a mark on the arriving leg. The mark fills the direction where the leg has a slot for one, and is checked where it has none.

**Follows without asking:** a read of a piece inside a block carries a key, `[k]` for this copy. A name keeps fixed integers.
