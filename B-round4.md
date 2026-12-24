# Designer B, round 4: names, after Ev's doubt

Read-only; nothing run. `likely` unless marked.

## Recommendation

**Keep the proposal, take paint out of it, and restate it, because the PR body described it as something it is not.** Under the proposal nothing in the document is re-pointed, by anyone, at any time. A selection is a body read plus a name; neither changes. Ev's stance is untouched, and it is today's design that has machines rewriting selections. I hold my round-2 answer: the reasons survive the question, and the question exposed one error in the body (paint).

If Ev still says no, the fallback is at the end: wrapped names stored as "the operand's table under this read, plus changed rows".

## 1. The stance, and who mutates what

**Where it is ratified, and what each protects:**
- DESIGN `[identity]`: "resolution is trivial where provable and a loud typed failure … where not; cleverer re-binding exists only as ratified opt-in policy". This guards against the kernel guessing which entity a stale name meant.
- DESIGN `[operations]`, Selections: deleting a variable leaves readers "unresolved, typed, never silently re-pointed".
- REFERENCES DM6: "A read changes only by an edit that names its new variable."
- Names README N5: "Nothing rebinds automatically"; the only repair is `Rebind`, "a recorded edit". The `Rebind` doc calls it "the ratified EMPTY policy menu".
- DM7: an edit reports the names it strands.

So the stance has two parts. A read moves only by an edit that names it. A name that stops resolving fails loudly and is repaired only by a recorded edit.

**What is mutated**, for a fillet after cut 60 whose selection is (read of cut 60's result, name of a plate edge):

| Edit | Today (wrapped) | Proposal |
|---|---|---|
| Insert a cut before cut 5 | Cut 5's read is re-pointed by the edit. The fillet's name gains a layer in the table but not in the selection, so it fails; the person re-selects, or one `Rebind` per reference is owed. | Cut 5's read is re-pointed by the edit. Nothing else changes. |
| Delete cut 5 by the gesture | The gesture re-points cut 6's read and writes a rewrite of every name the cut carried, "at any depth" (`continuation.rs`, `carried_back`). | The gesture re-points cut 6's read. No name is rewritten. |
| Swap cuts 5 and 6 | Two reads re-pointed; every later name is stale; I found no repair. | Two reads re-pointed. |
| Paint on a plate face | Key is (read, name), `AppearanceKey = SitedRef<VarId>`. It shows on that read's body only. | The same. See below. |

**Where each erodes the stance:**
- **Today's design does.** The delete gesture and the takeover write `Rebind`s that no person chose, one per reference. They are recorded, but they are the machine repairing names. `take_over.rs` says so: "the takeover writes the repair as the person would".
- **The proposal does not re-point.** It does widen when a name keeps resolving: after an insertion, the same name is found in a table whose history differs. That is the honest cost, and section 2 weighs it.

**Correction to the PR body: paint does not follow under the proposal.** Paint is keyed by read and name. Paint put on the plate (read `plate`, face `top`) would not appear on cut 1's result, because the key's read is `plate`. What the proposal does change is narrower: paint put on the final body survives an insertion upstream, exactly as a selection does. "Paint would follow a face through a cut" would need a new rule that resolves a key at a later read. That is automatic following, it is what Ev is wary of, and I would not propose it. (`sure` on the key; I read the type and the module doc, not every resolver.)

## 2. Can a reference come to denote something unmeant, with nobody told?

Not a different entity. Possibly a changed one, as today.

- **Cut in two by the inserted operation:** both pieces take a `Fragment` qualifier (N2), the bare name is gone, and the reference fails with the pieces offered. Loud.
- **Merged:** the merged face covers its constituents (N3); a reference to one fails with the merged face offered. Loud.
- **Replaced** (the inserted cut removes the face and its tool leaves one in its place): the tool's face is named `From { tool read, … }` and minted by the new cut, so the old name is gone. Loud.
- **Trimmed, even to a sliver:** the name still resolves. This is silent. It is also silent today, whenever a value edit or a changed tool trims the face without changing the chain of reads. The wrapper never guarded against it; it fails on recipe depth, which is unrelated to whether the face changed.
- **Collision** (my round-2 worry: one tool read used by two cuts): withdrawn. A `StableName` holds its minting node, so the two cuts' carried names differ. (`likely`; from N1's definition, emitters unread.)

So the new silent case is one: a face that an *inserted* operation trims keeps its references. If Ev wants that told, the insert edit can report the references downstream whose entity the new operation changed, as DM7 reports strands. It is a report, not a mutation, and it needs an evaluation, which DM7's reports do not use today. I would offer it, not bundle it.

## 3. The best explicit step, with names wrapped

**What it would be.** Every structural edit to a run (insert, delete, move) is a gesture that writes, in one recorded action: the node edit, the re-point of the next reader, and one `Rebind` per reference downstream whose name embeds the changed link. The rewrite is syntactic (add, drop or swap one `From` layer at a known depth), so it needs no evaluation. The person sees one action and, in the history, its list of rebinds.

**Is it convenient?** For a person using gestures, yes: the outcome matches the proposal.

**What it cannot do:**
- **It is the automatic mutation Ev names.** Hundreds of selections are rewritten by an edit that touched none of them.
- **A raw edit breaks everything downstream.** The kernel is API-first; a script that inserts a node through the plain doors strands every later reference unless it calls the gesture.
- **Names held outside the document are not reached.** `take_over.rs` already records this gap for appearance keys and instance records (`a-takeover-leaves-payload-names-and-appearance-read-in-the-copy-stale`).
- **Every new kind of structural edit owes its own rewrite.** Reorder has none today.
- **The selection's text depends on recipe depth**, so two documents that differ by one early hole differ in every later selection.

The orchestrator's count of what today's code asks of the person would sharpen this; I have not seen it.

## 4. What to put to Ev

One sentence: **"Nothing is re-pointed. A face that a cut leaves alone has the same name before and after the cut, so a selection of it never needed repair; today the cut renames it, and the delete action then rewrites your selections to undo that."**

Supporting it:
- `[identity]` already says "survivors keep theirs, reparenting is not a re-birth" of kernel birth records. The proposal makes the document's name agree.
- N1: "What only passes an entity on adds no segment."
- Paint is out: it stays keyed by read and does not follow.

**If names stay wrapped**, question 1 still requires that naming a cut cost what the cut changed:
- A result's table is stored as "the operand's table, read through this cut" plus the rows the cut made, divided, merged or removed. No kept row is written.
- Resolving `From { read, of }` strips one layer and asks the operand's table, unless a changed row overrides it. That costs the chain's depth per lookup.
- N4's "eager, total" becomes total by construction for kept rows; its totality check runs on changed rows only. That re-words N4.
- Whoever lists a whole table (the pick index, a diff) pays for the whole table then, not at every cut.

This meets question 1. It leaves insert and reorder breaking downstream references until a gesture is written for each.

## Unchecked

- The emitters (fragments stacking on a passed-through name; the minting-node claim).
- Whether any existing insert gesture already writes rebinds.
- The appearance resolvers beyond the key type.
