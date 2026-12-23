# Report: what the door tells a person about two placed bodies that only happen to line up

## Recommendation

**Drop the sentence. A coincidence between two placed copies names a mate exactly when one copy's bundle can still carry that mate. The evidence is the document (the bundles and the cells), never the residual.** (likely)

One rule covers every edit a finding names: **a finding names an edit only where the door, reading the document with that edit made, proves the row.** Otherwise the finding offers what it offers today: the assertion where one says the row, or the general construction.

For a row between copies P and Q, in order:

1. **A mate**, where P (or Q) can take the row's pose equation in place of values it now writes, or of a mate the new one entails. The finding names the copy, the two poses, and the values and mate it replaces.
2. **One shared variable**, where the residual is `c·(v − w)`. This is today's `OneVariable`, unchanged.
3. **Today's remaining recourses**: the assertion, or one construction of the same variables.

**Why.**
- Ev has already approved this distinction in `[placement.placement]`, as amended by PR 6086: "a relation the placement can still carry is a mate … and one the mates already fix is claimed, never mated twice". The door does not apply it yet.
- A bundle's mates and values together set all six freedoms. "Can still carry" therefore means "a written value stands where this mate could".
- That is a fact of the recipe, decided by the existing subgroup algebra (`mate::solve::admits`). A residual cannot show it.

## Premise check

- **The sentence was never ratified** (sure).
  - PR 4322's body, its diff and Ev's one comment do not contain it. That diff to `carriers-compare-in-canonical-form` has no recourse paragraph.
  - Agent commit 5d6c8f2783 wrote it into the tracker row, 49 minutes after the merge, under the heading "what Ev ruled".
  - It came from the stage 4 spec's own recommendation (14d90e6508: §4 "Recourse", and item 3 near the end). 4322's body never put that to Ev.
  - The brief, the row, PR 9714 and `the-door-names-its-residual` all repeat the misattribution. Dropping the sentence retires no decision of Ev's.
- **What Ev did say:**
  - PR 5555: "flush by number is something that should be reported; the proper way to specify this would be a mate that additionally indicates that it is flush there".
  - PR 6086, on a part already pinned by two dowels: "define the distance that the hole/pin are from the edge using the same variable". Assertions are allowed everywhere, "even when sharing variables could also work".
  - Together these give the order mate, variable, assertion.
- **The row's objection to its option B fails once the mate must be admitted** (sure).
  - B was said to misfire on the tops of `blocks_on_one_floor`. Each block's rest already fixes the tilts and height of its top, so no mate is admitted there.
  - B then stays silent and `OneVariable` answers. No yielding rule is needed.
- **What the problem is evidence of.** The one mate edit the door names today is chosen without asking whether it can be made, and it lives in the wrong place.
  - `checks.rs::axes_words` picks "mate X's axis onto Y" inside the rendering code, by a rule of its own ("the copy no axis mate reaches").
  - Meanwhile `Recourse` separately says "one construction".
  - So one finding carries two recourses from two sources. `[one-way.places]` wants the edit carried as data and the words rendered from it.

## A defect this exposes (sure from the code; not run)

The axis edit can name a mate the edit door refuses.
- `axes_words` requires only that no axis mate reaches the copy. A collar *resting on a face* by a plane mate, coaxial by its slides, passes that test.
- An axis mate added beside the rest is `Overconstrained`: 4 + 3 equations, and both fix the tilts.
- The true edit replaces the rest with a **pivot** mate (an axis with a point on it).
- It also never checks that the target pose does not itself read the copy to be mated.
- The existing tests cover only collars placed by values alone, where the edit is right.

This belongs in COINCIDE. I filed nothing. The recommendation fixes it.

## The design

**Data.** `Recourse` gains one variant, sketched as `Mate { copy, on, to, kind, sense, replaces }`.
- It is minted only by the check below, as `Quieting` is minted only by the rule that reads it back.
- `Axes` keeps what is unproven. Its edit moves out of `axes_words` into this variant.
- The viewer can offer it as an act that opens the placement editor pre-filled.

**Finding the candidate.** A row between two cells whose outermost copies differ equates two poses: two planes, or two axes. For each copy:

| The copy's bundle now holds | Row is two planes | Row is two axes |
|---|---|---|
| values only | plane mate | axis mate |
| a plane mate | **flag** mate, if in each part the row's face and the seated face share an edge | **pivot** mate |
| an axis mate | **pivot** mate, if the face crosses the axis | none: already fixed |
| a flag, pivot or frame mate | none here; a frame mate at a corner is a later extension | none |

A *flag* is a plane, a line in it, and the side of the line its face lies on. Flag and pivot are the kinds Ev approved on 5555. The table is today's means; the rule is "the least kind that entails both the mate it replaces and the row".

**Checking it.** On the document with that edit:
1. `admits` accepts the bundle.
2. The `to` pose does not read this placement.
3. The door's first rung proves the row.
4. The new mate still states what the replaced one stated.

All four read the recipe alone, so no replay is needed. The mate can therefore also be named where the replay reads nothing, such as a contact between two instanced parts, which today offers only the assertion. (likely)

**Which copy.** If only one passes, that one. If both pass, the one whose edit replaces no mate, else the one declared later. This generalises the axis edit's present choice.

**Radius.** A cylinder pair needs one axis and one radius. The mate answers the axis component only, and the finding still names the radius as left, as now. Check 3 applies to the component.

## Worked example: `blocks_on_one_floor`

Two unit cubes A and B, each rested on one floor, abutting and unioned.

| Row | Today | Proposed |
|---|---|---|
| bases | proven by the two rests | same |
| tops, `|h₀ − h₁|` | one variable | same: the rests already fix it, so no mate is admitted |
| sides at y = 0 | "one construction of the same variables" | "mate B's base along its y = 0 edge to A's base along its y = 0 edge, in place of B's rest, its y slide and its spin", or assert |
| sides at y = 1 | same | the same kind of edit at the other edge |
| abutting walls at x = 1 | same | a flag mate along that edge; its flip is the author's fence case from 5555 |

- B stays on the floor: its base is one plane with A's, and A's rests on the floor.
- After taking the y = 0 edit, the y = 1 row admits no further flag. It correctly falls to the cubes' widths or an assertion.
- The findings are alternatives at the current document, re-derived after each edit.
- The y slides are the constant `0`, which is not a symbol. **No residual could reveal that this freedom is there to take**, which is the case against option A.

**Contrast, Ev's dowel case.** The plate is held by two pins and lands flush by stack-up. No mate is admitted, so the finding offers a variable edit where the door can find one, else the assertion.

## What exists today

- `Flag` and `Pivot` are ratified but unbuilt: `work/msolve/flag-and-pivot-pose-kinds.md` (P1, open).
- **Buildable now:** the plane and axis mates on a copy placed by values alone, the check itself, and the correction to the axis edit.
- **Blocked on that row:** every seated case, including this example's sides. Until then the check finds no candidate and today's words stand, which is right: a finding should not name a mate nobody can write.

## Alternatives as final states

- **A. Read the residual's symbols** (two bundles' coordinates and nothing else).
  - Misses values written as the constant `0`, and rows with no residual.
  - Fails when a profile coordinate also appears, which is the usual case.
  - Needs a second map from symbols to bundle coordinates, and would still have to ask the bundle whether the mate fits. Lost.
- **B as written: name the mate wherever two copies meet.** Names refused edits, as the axis edit does now. Lost to the same idea with the check.
- **C. Retire, and name no mate beyond today's axis edit.**
  - Coherent, and the smallest. Its rule would be: "one construction or the assertion; choosing the mate is the person's".
  - It loses because `[intent.checked]` promises the edit, 5555 says what that edit is for a flush pair, and the recipe already determines it.
  - C still has to fix the axis edit. It is the fallback if Ev finds the check too much machinery, and moving from C to this later costs nothing.
- **Variable before mate.** Where a slide is typed equal to a height, both edits prove the row. I put the mate first because `[placement.placement]` says a relation the placement can carry is a mate. Easy to reverse. (likely)

## Ratified text

- **Delete** the poses sentence from the stage 4 spec (both places) and close the row. No sign-off is needed, since it was never ratified; say so in the PR with the provenance above.
- **Add to `[intent.checked]`** (this binds future work, so it needs Ev):
  > A finding names an edit only where the document with that edit made would establish the coincidence; where it finds none, it says what an assertion can claim. Between two placed copies the edit is a mate while a placement can still carry the relation ([placement.placement]).
- `[placement.placement]` stays as it is.

**What to ask Ev.** One question: may a finding name only edits the door has checked, with the mate first between placed copies? The rest follows from 5555 and 6086. I would not ask Ev to "retire a ratified clause".

## Is the neighbouring row the same question?

**No: one rule, two searches.** (likely)
- Both rows need the rule "name an edit only if it proves the row", so ratify it once, here.
- This row's candidates are few and come from the bundles. The neighbour (`an-unproven-finding-names-the-variable-edit-that-would-construct-it`) searches the residual for a variable to redefine as a formula, which is open-ended and still needs its own weighing.
- They meet only in the order above and in the viewer's one-click offer, which should take any checked edit as data.

## Confidence and what I did not check

- **Sure:** the provenance; that admission separates tops from sides; that the axis edit does not check admission; that flag and pivot are unbuilt.
- **Likely:** the overall recommendation; the mate-first order; that the first rung proves plane rows after a values-only copy is mated (the fixture's bases are proven that way).
- **Unsure:** how the first rung will prove a wall through a flag's edge. DESIGN promises it and the MSOLVE row owes it. If it needs more than the recipe, check 3 does too, for flags only.
- I built and ran nothing. The example's proposed column is derived from the code and the algebra, not observed.
- While tracing PR 4322's diff, I saw parts of fork log rows 88, 92 and 93, which the brief put off limits. None concerns this question. I read no other lane's work.
- My worktree and private directory are removed.

