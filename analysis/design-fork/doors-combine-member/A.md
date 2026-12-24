# Combining one member of a family: what happens to what reads the family

## Recommendation

**An operation takes the place of exactly the bodies it reads, in the lists that show them, and nowhere else.** A *list* here is a `⊔` (`Node::Assemble`: several bodies kept as separate pieces) or the product slot. A copy is a body of its own, so a copy of what was read does not change.

Two parts follow:

1. **Copies: no new rule is needed.** Ev's answers on PR 6353 already decide them, and the code already behaves so. Delete the guard that stops a member read when a copy exists. (sure)
2. **Lists: a list that shows a family whole goes on showing "every member but this one", beside the result.** The document needs one new form for that, a family spliced into a list less named members, written here `[result, …P but 0]`. (likely; the alternative is each remaining member written out, which I rank second)

Part 2 is the only question for Ev. Part 1 can be stated in the same PR as what follows from 6353.

## Premise check: the problem is in lists, not in copies

I ran a probe against main (`zz_probe.rs`, `probe.log` and `probe2.log`, beside this file). `P` is a pattern of three boxes, and `B` another box.

| Document | Act | Today |
|---|---|---|
| `Q[k]` is a copy of each member `F[k]` | `Q[0] ∪ B` through the door | Right: draws `Q` less member 0, and the result |
| the same | `F[0] ∪ B` through the door | Right by 6353: `Q` keeps all three, and the result is a new body in `F`'s space |
| the product shows `P`, by a `⊔` or directly | `P[0] ∪ B` through the door | **Wrong**: all of `P` still drawn and in the product; the result drawn over member 0, outside the product |
| a `⊔` in the product shows `P` | `P ∪ B`, the family **whole** | **Wrong in the same way** |
| the same | fillet one edge of `P[0]` | **Wrong in the same way** |
| the product shows `P[1]`, `P[2]`, written out | Add `B` to the product | **Wrong**: member 0 comes back |

- **The brief's and the row's account of copies is out of date.** The row predates two rulings being built: a pick on a copy seats that copy (PR 6353), and no feature gesture re-points a placement's source (PR 6353). A person who clicks one member of a copied pattern has `Q` seated, not `F`, and nothing copies `Q`. A placement also never copies a family "whole": a one-body seat refuses a family, so the copy is itself a family, `{k: place(F[k])}`.
- **Reading the family whole is no safe fallback.** The brief says that the tool reads the family whole because the copy would otherwise go on drawing the member. In a `⊔` the whole read leaves the family drawn as well, because `assemble_seats` matches single entries only (`Spell::One`) and skips a spliced family (`…P`) and a `⊔` written over one family (`Bodies::Family`).
- **So the flaw is one level down.** `Takeover` identifies what was taken by a variable. A family is one variable and several bodies, so it can say neither "member 0" nor "all of these". `world::Covers` (`Only` / `AllBut`) already says it for the picture. The document has no equivalent, and the gestures do not ask.

## The final state

**The rule in the code.** A takeover is described by the bodies its operands read, as `Covers` per node, from the reading that the picture already uses (`world::takes`). For every list entry:
- an entry none of whose bodies were read stays as written;
- an entry all of whose bodies were read goes;
- a spliced family some of whose members were read stays, less those members;
- the result stands where the first operand's entry stood, once, as now.

A product slot that reads a family directly becomes a `⊔` of the two entries, as a split's and a pattern's gesture already write one. Every gesture uses this one path: combine, blend and shell now, and split, mirror and pattern once their seats read members (`work/doors/the-split-mirror-and-pattern-seats-read-a-picked-members-whole-family.md`).

**The form in the document.** A spliced entry holds the family and the keys left out, each a full key of `Count`s as in `xs[i, j]`; `…xs` is the case with none. Every reader of a body list takes it (`⊔`, `∪`, `∩`, a subtract's tools), since they share one type, `Bodies`.
- A key outside the family's range leaves the reader unresolved and typed, as `xs[i]` does.
- A key named twice is refused at the door.
- Names do not change: the remaining members are still read through `P`, and are named `Member { (k), of }` under it as before.
- The keys are the members' own indices, never positions among those left. A read of a piece must look a member up by key; `pick_of` in `eval/wire.rs` counts positions today.

**The seat.** `Port::at_seat` loses its `is_seen` condition, and `world::is_seen` goes if nothing else needs it. A click on a family at a list seat still means the whole family until the panel's member row picks one, as the README has it.

### Worked example

`P` is three boxes in the world and the product shows `P`. The person unions `P[0]` with `B`.

- **The product** becomes `⊔[r, …P but 0]`, where `r = P[0] ∪ B`. The picture draws `r` once and members 1 and 2 where they stood.
- **A copy `Y` of that `⊔`** (a sub-assembly placed elsewhere) follows it, because `Y` copies the list and the list changed. That is today's behaviour for any body in a list.
- **A copy `Q` of the pattern `P` itself** keeps all three members. It never read the list, and it is another body.
- **A pick** (one piece of a copy, named by the copy and the piece's variable):
  - A pick of member 1 through `Y` still names member 1.
  - A pick of member 0 through `Y` would lose its piece, so the combine is refused and names it (`StrandedPick`), as for any body today. Whether it could instead be re-seated stays with `work/doors/a-takeover-could-re-seat-a-pick-its-result-keeps.md`.
  - The row's own case: `X` is a family, a pick copies a piece of `X[k]`, and the person combines `X[k]`. The pick's copy is a body of its own, so it stays, as `Q` does. (likely: by reading, not probed)
- **The count goes from 3 to 5**: members 3 and 4 join the product. The person said the product has the pattern, and then changed one member of it.

## Why this form, and not the members written out

Written out, the product would be `⊔[r, P[1], P[2]]`. It needs no new form, and the product's group button already writes it (`group::Member::entries`). It loses on four consequences:

1. **It freezes the count.** The list says 1 and 2 because the count was 3 on the day of the press. At count 5 the new members are drawn outside the product. At count 2 the read of `P[2]` fails the product. The combine said nothing about either (`[intent.stored]`: the document records what was meant, and derives the rest). (sure)
2. **It breaks picks of the other members.** A pick names its piece by the variable the `⊔` read. A `⊔` that reads `P` twice has two pieces of that name, and `pick_fault` and `Pieces::piece` answer none. So a pick of member 1 would strand because member 0 was combined, and "every other member stays" would be false for its readers. (sure, by reading)
3. **A delete cannot restore it.** The README says that adding a feature and deleting it leaves the document as it was. Fillet `P[0]` and delete the fillet: `[P[0], …P but 0]` folds back to `…P`, because the two entries say so. `[P[0], P[1], P[2]]` does not say whether the author wrote the family or three members. This needs the fold added to `continuation::splice`. (sure)
4. **It is the harder one to reverse.** `…P but 0` can be expanded to the members at any time, and the members cannot be turned back into the statement.

The case for writing out: one spelling fewer in the kernel, and a list that shows exactly what it holds. If Ev prefers it, the rule above stands unchanged, and points 1 to 3 become known limits to write beside it.

**Principles.** `[one-way]` asks for a new kind only where no existing one fits. This adds no kind: it completes the splice, which can say "all" and cannot say "all but". `[intent.stored]` is the reason for it.

## The other coherent states, and why each lost

- **Leave the readers alone** (the door today). The product holds member 0's material twice, once outside it, and the result never enters the product.
- **Always read a listed family whole.** Coherent once the takeover handles splices, but a person could then never combine one member of a pattern that is in the product, which is the request.
- **Re-point the copy to a `⊔` of the others and the result** (the row's first option). It rewrites a placement's source from a feature gesture, which Ev refused on 6353, and it turns a family into one body, so every indexed read of the copy breaks.
- **Refuse at the door.** Honest, but its recourse would be to write the list by hand, which is what the gesture is for.
- **A family whose member 0 is another body** (a per-index exception in the binder). Every reader of `P` would then change, copies included, and the result would read the family that contains it.
- **A shifted binder** (`{j in 0..N−1: P[j + 1]}`) in today's vocabulary. A binder yields definitions, so each member would need an identity placement, which is the projection that `work/chrome/the-projection-tool-writes-a-member-read-a-pick-already-seats.md` is retiring.

## Ratified text

- **DESIGN `[repetition]`, "Reading a family", list seat.** Add that a family may be spliced less named members. This is the design change, and it needs Ev.
- **DESIGN `[repetition]`, "An irregular family is its members written out; there is no list literal".** It reads as if it decided this against me, and it does not. It comes from PR 4341, whose body explains it as a family such as the die's pips, "written out member by member, each a placement": members standing where no index says. Agent text; Ev approved the PR as a whole ("yes this sounds good"). I would say "irregular in where its members stand".
- **REFERENCES DM4**, "A list is a `Bodies`": the same addition. **DM6**: a member handed back beside its own exclusion folds into the family.
- **Viewer README**, *The boolean tool takes a list of picks*: the *Not yet* goes. *Where a new body lands*: state the rule in the recommendation beside "A feature on a copy is about that copy", with the split's bullet as an instance of it.
- PR 6353's rulings are kept, and extended to members.

## For the orchestrator

- **Suggested question for Ev:** "When one member of a pattern in the product is combined, may the product say 'the pattern, less member 0' beside the result?" Yes: build the form. No: write the remaining members out.
- **Defects found; both belong to this work** (nothing filed, since I do not push):
  - `Takeover` misses spliced families for whole-family combines and blends, not only for member reads. The row should say so, since it is wrong in the GUI today and not by the API alone.
  - `world::product_reads` answers variables without indices, and `write_product` rebuilds the list from them, so adding or removing any body widens `P[1]` to all of `P`. It has to carry entries. This is needed under either form.
- `add_blend` asks for the takeover of the whole family even for a member's edge. Where the product slot reads `P` directly, the slot would then read the fillet alone, and members 1 and 2 would leave the product. (likely; by reading, since my probe's slot read a `⊔`)
- `group::Member::entries` should write the new form too, so that combine-then-add and add-then-combine give one document.
- **Not checked:** two unrelated `⊔`s that each hold a different operand. Today the first operand's lists get the result and the others only lose their entries. I kept that.
- **Assumed:** a member is matched by its index's value at the press, not by its variable, since the person picks what is drawn.

## Confidence

The rule: sure. That copies need nothing: sure (probed). The less-named-members form over writing out: likely.

## Summary

1. An operation takes the place of exactly the bodies it reads, in the `⊔`s and the product that show them; copies are bodies of their own and never change.
2. The copy half is already decided (PR 6353) and already works; delete the `is_seen` guard.
3. The real defect is in lists: a spliced family is never taken over, even when the whole family is combined or one member is filleted.
4. Add one form, a family spliced less named members (`…P but 0`), so the product reads "the result, and every other member"; it survives a count change, a pick and a delete.
5. Second choice: write the remaining members out, which needs no new form but freezes the count, breaks picks of the other members, and cannot be undone by a delete.
