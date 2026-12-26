# Designer B, round 2

**I change on 1 (to the entry's address), hold on 2 (`Line::ends_at`), and agree on 3.** A keyed `Point2` read is admitted by ratified text and is not built.

## 1. How a close reads an unnamed entry: changed, to the address

| Case | By the entry's address (`start` step id) | By the variable `start(p)` holds, plus a VR2 sentence |
|---|---|---|
| start slot re-pointed to another variable | the close follows | the close still reads the old variable: the loop opens, or the read strands. Loud, but two slots are kept in step by the door |
| point named and shared | closes; `line_to(p)` closes too, since both expand to `p` | closes, with one spelling |
| loop copied | the copy must re-map step ids inside its own reads | the copy must re-map variable ids |
| step inserted after `start` | unaffected | unaffected for the point; the direction strands (below) |

- **A copied loop is even.** A piece read inside the loop (`Centre { piece }`) already needs its step ids re-mapped on a copy, so the address adds no new duty.
- **What moved me: the direction.** For an entry left by a self-aiming leg, my round-1 rule 5 stored `Heading { first piece }`. That strands when the first drawing step is replaced or one is inserted before it. This is the defect I held against `Vertex { first piece }`, and I had not applied it to my own rule. `Heading { entry }` does not strand.
- **My objection was answered.** I had called the address "an alias of a slot, with no precedent in VR4 or VR8". The other report's answer is that the entry is a place the author wrote, a vertex, and `Vertex` reads it. That is a read of geometry, and it is literally "read like any other earlier part". Its ring closes by the same identity rule after expansion, so there is one closing rule and not two.
- **VR2 stays as written.** No ratified sentence is added to `VARIABLES.md`.
- **What I keep from round 1:** identity is by definition only. `Vertex { entry }` expands to the variable that `start` holds, as ruled Q15 expands `Centre`. Nothing arithmetic or provable closes a loop.

## 2. The seam fillet: hold, `Line::ends_at(entry, direction)`

- **The tree decides it.** PATHS §2's fillet table: `Line::along(pose)` ends at "the tangent point" and "its point only fixes the line, and need not be on the path". `Line::ends_at(p, dir)` ends at `p`. "Stops at the entry" is what `ends_at` already means.
- **The other report's rule gives `along` two drawings.** With any pose it stops at the tangent point; with the entry's point and direction it draws on to the entry and closes. The author who wants only the entry's line (fillet onto it, then another step before the close) cannot write that.
- **The closing rule is then one sentence**: a step whose drawn end point is its loop's entry closes. `along` never ends at its point, so it never closes.
- **§2a item 4's "`Start` is no end for it, because the seam fillet says that"** exists only to avoid a second spelling. It goes.
- **My argument was not answered**, and my own round-1 ring example was worse than it needed to be. The closing step outside the run is not required.

**The rounded ring's last copy does not differ:**

```text
start(Pt[0]).angle(D[0]).fillet(Ahead, r, Line::ends_at(Pt[1], D[1]))
each k in 0..N−1 { .tangent().fillet(Ahead, r, Line::ends_at(Pt[(k+2) mod N], D[(k+2) mod N])) }
```

- Every copy draws the same roles (run in, arc, run out to its `Pt`). The last ends at `Pt[0]`, the entry, and closes.
- The cost is a tangent vertex at each `Pt[k]`. The ruled text already has one at the entry. An author who wants none writes `along` in the run and one closing `.tangent().line_to(entry)` after it.
- **The other report is wrong on one point**: "the piece list must admit the seam fillet's `RunOut` on a ring's step, since only the closing copy draws it. That holds under every option." It holds only under `along`-closes.
  - It also conflicts with `names/README.md`, "One namer": "a walk of the written steps, with no values, decides the pieces". Which copy closes is known only from evaluated keys, so a piece that only the closing copy draws cannot be scheduled without values. (likely)

## 3. The tangent seam: agree

- **Where the leg's own data fix how it arrives**, a mark on the arriving leg declares the joint, and the junction check verifies it. The mark is on the leg and not the target, since the target is now only a point.
- **Where the target carries a direction** (`arc_onto`, `Via`'s arrival, `ends_at`), reading the entry's direction (`Heading { entry }`) both says it and constructs it. A direction that merely equals it is a corner or a refusal, as at any joint. This keeps §4's "what declares it also constructs or checks it".
- This was my rules 5 and 6 with the entry address in place of the variable. Nothing here separates us.

## The unchecked thing: a `Point2` family read at `P[0]` outside the braces

- **Ratified text admits it.**
  - VR3: "Every kind has families, keyed by index tuples. A binder yields one."
  - VR4: "A read of a family carries one `Count` per index."
  - `[repetition]`: "A read at a full key is one member anywhere."
  - `repetition.rs`'s module text: "an indexed read `xs[i, j]` reaches what its index expressions reach". So `P[0]` reads no index, and the stray-read refusal does not fire.
- **One ratified sentence needs a scope word.** `[repetition]`, "Where an index enters": "No pose is constructed from an index." Its paragraph is about placements, but a written `Point2` whose coordinates read `k` is a pose from an index. I did not find the commit that wrote it.
- **Code does not have it.**
  - The only read that carries a key is `BodyRead { read, at }` (`operand.rs`).
  - A pose read is `RoleRead { read, role }` (`pose.rs`), with no key.
  - `Expr` leaves hold no indexed read (VR5).
  - `Pose2Def` on main has no written point.
  - `P` must be a yield: the door refuses "a member read of a variable no binder yields" (`edit.rs`). `YieldsFault` has no arm on kind, so nothing I found forbids a `Point2` yield.
  - Not traced: whether the index that a profile block takes whole may have yields at all.
- **So the ring unit needs a new build item**: a keyed read of a 2-D pose, in the slot form U1 chooses. The other report's note to U1 is right: the point slot should be a read that can carry keys, not a bare `VarId`.

## Other corrections

- **Mine:** the `Next` text is PR 7263's (commit `f44ae95af7`), re-spelled by 8561 and 8631, as the other report says. I had said 8561.
- **Mine:** round-1 rule 7 (the VR2 sentence) and alternative C's verdict are withdrawn.
- **Theirs:** the table row "`Vertex { first piece }` expands to the same" holds only once the seam retrim is gone (one fillet verb). Until then ruled Q3 refuses that read. They say so under U3; the table should too.

## Recommendation, to put to Ev

> **A profile refers to a part of itself by a read: of a variable, or of a named place, with one `Count` key for each block around it. A step that ends at its own loop's entry closes the loop, and "at the entry" is decided by what the step reads, never by coordinates.**

1. **No stored `Start`.** The entry is a place with an address, the `start` step's id. `Vertex { entry }` is its point and `Heading { entry }` its direction: the written director, or the first piece's departure where a self-aiming leg left it. A target holds a `Point2` like any point argument.
2. **Closing.** A step whose drawn end point is, by identity, its loop's entry point closes. Identity is one variable at one integer key, after expanding reads that are defined as another variable. `line_to(p)` with the entry's own named `p` closes. Two written `(0, 0)` do not. The kernel keeps `Target::Start` as the lowered form.
3. **The seam fillet is `fillet(from, r, Line::ends_at(entry point, entry direction))`.** `Line::along` has one meaning and never closes.
4. **The tangent seam** is a mark on the arriving leg where that leg fixes its own arrival, and the read of the entry's direction where the target carries one.
5. **No stored `Next`.** A ring's points are a named `Point2` family (and `Direction2`, for the rounded ring) read at a written key: `P[(k + 1) mod N]`. The last copy reads what the entry reads, and rule 2 closes it. Every copy draws the same pieces.
6. **A piece read carries a key**, one `Count` slot per block around its step; this copy is `[k]`. A name keeps integers. Not a fork: `[repetition]` and VR4 applied.
7. **Sugar.** `Start`, `Next` and a ring helper stay on the Python surface and in the editor's display, writing and recognising these reads (`[repetition]`: "the document stores no preset").

**What Ev is asked:** rules 1 to 3 and 5. They change PATHS §2 (*The state*, *Closure*, *Composition*, the fillet table), §1b and §2a item 4. They also need "No pose is constructed from an index" scoped to placements.

**What it costs:**
- A ring written with the wrong modulus closes early or never. That refuses at the evaluated count and not at the door.
- Redefining a named point can open or close a loop, so that edit re-checks the profiles that read it.

**The fallback if closing by a shared variable is too implicit:** only `Vertex { entry }` closes, and `line_to(p)` on the entry's own `p` is refused by name. The ring then needs its own closing rule, which is why it is the fallback.

**Confidence:** likely on 1 to 5, sure on 6.
