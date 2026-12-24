# What a selection means: report

## Recommendation (direction: sure; details: likely, except where marked)

**A selection says which made thing the author pointed at. It denotes whatever is left of that thing in the body being read.**

- **A face is named by the operation that made its surface**, and the role it has there ("the wall that step 4 of profile P drew, made by Extrude 1").
- **An edge or vertex is named by what drew it, or by what meets there.** A sweep draws edges from its profile's corners. Every other edge is "where face F meets face G".
- **An operation that only carries, trims or divides something adds nothing to its name.** So names do not record the route by which an entity reached this body.
- **A selection stores names, and no edit rewrites it.** It is resolved in the body it reads:

| What is left of the selected thing | The selection |
|---|---|
| one cell, whole or trimmed | holds, and nothing is said |
| several cells, all parts of it | denotes all of them; the edit's report may note the new count |
| a cell that holds it **and something not selected** (a boss set flush joined the face) | refuses as **grown** and offers the larger cell. A reader of the carrier alone (a sketch's or mate's plane) still holds |
| nothing | refuses and says why |

**Why.** A name today records how the entity got here, which does not matter to what it is. N0 and `[intrinsic.contingent]` already forbid that, so the present scheme breaks its own rule.

**Ev's question about commuting.** Nobody has to know whether two operations commute, because the name never claims it.
- If they commute, the solid is the same and so are the names.
- If they do not, the solid differs. The name then denotes what is left of the same thing in the new solid, or says there is nothing.

## Premise check

1. **The fault is one segment.** `RoleSeg::From { read, of }` wraps every carried name in the variable it was read through. Cuts, unions, intersects, blends and shells all emit it. Inserting an operation puts a new variable into that nesting, so every later name changes. Adding to a list does not, which is why the first three rows of the table hold.
2. **The ratified text already asks for more than it gets.**
   - NS3's check reads "a feature added elsewhere renames nothing that survives". `From` fails it.
   - DM4 ("Why not a chain of pairs") rejects names that record "how deep its body joined". A run of cuts records exactly that.
   - So this is less a new principle than finishing N0.
3. **`From` does one real job: telling copies apart.** Two placements of one body have identical tables, and a body minus a turned copy of itself tied its crossings until the read was added (PR 5423). The copy should be named by what *made* the copy, not by every variable read since.
4. **Machinery exists only to undo the wrapping:** `carried_back` in `continuation.rs`, `names/successor.rs`, and the rebinds in `take_over.rs`. `appearance.rs` documents that a colour does not follow its face through a boolean.
5. **The repair rounds are a second fault.** A failed selection stops its operation, so later selections are never looked at. A name listing its makers can be checked against the body's ancestors at the edit door, for the whole document at once.

I did not re-run the brief's tables. Points 1–4 are read from the code and design pages.

## Final states that differ in kind

- **A. Today:** a name is a derivation path.
- **B. A, with the edit writing the rebinds:** an insertion rewrites later selections, as a takeover does now.
- **C. A stored question,** asked again at each evaluation ("edges between the top and a cylinder", "nearest to here"). This drops the stored answer.
- **D. No run of operations:** cuts and bosses go in one unordered list, so there are no intermediate bodies to name in. This drops the author's order.
- **E. Names by maker (recommended).** This drops two assumptions: that a name records its passage, and that a name denotes exactly one cell.

| Edit | A | B | C | D | E |
|---|---|---|---|---|---|
| hole's radius | holds | holds | usually holds | holds | holds |
| tool added, dropped or swapped in a list; boss added to a list | holds | holds | usually holds | holds | holds |
| hole inserted as its own cut | breaks | rewritten | usually holds | becomes a list entry, holds | holds |
| fillet of another edge inserted | breaks | rewritten | may pick up new edges | still needs an order, so breaks | holds |
| two cuts swapped | breaks | rewritten | usually holds | no such edit | holds |
| union with a boss inserted | breaks | rewritten | may pick up new faces | becomes a list entry, holds | holds; *grown* if flush with the selected face |
| hole in a part, assembly moved to the new version | breaks | the part cannot reach its readers; the update edit must rewrite | usually holds | holds for cuts only | holds |
| hole cuts the selected edge in two | breaks | breaks, no single successor | both, or neither | breaks | both pieces |
| face trimmed, one piece | holds | holds | holds | holds | holds |
| operation removed | later names break unless spliced | rewritten | may land elsewhere, silently | holds | names it made are gone, all others hold |
| swap where order matters (fillet, then a cut across it) | breaks | must guess a successor | re-asked, may differ | cannot be written | what is left of the same thing; a selection now ahead of its maker is refused at the edit |
| selection held by another document | breaks on any insertion | needs both versions evaluated | must be re-asked there | as its own rows | same as inside the document |

**Why the others lost**

- **A** gives one solid two sets of names depending on how it was written. Its case is that it is built, exact, and never lands wrong. E keeps the last two.
- **B** is the best way to keep path names.
  - It changes the author's selections automatically, which Ev is wary of.
  - It needs an evaluation inside an edit, and it cannot reach other documents.
  - It repairs, after each edit, damage that the name format causes.
- **C** can land on something the author did not mean, with nothing said. SELECT-DESIGN already rules it out as the stored form. It stays right as a way to *make* a selection.
- **D** is right wherever the author already means a set, and lists exist for that. Fillets and shells do depend on order, so it cannot be the whole document.

**Other systems (from memory, not checked)**
- FreeCAD's newer naming is a derivation path like A, with the same weakness to inserted features.
- FeatureScript's history queries ("created by feature X") resemble E, and their weak point is telling siblings apart. Its geometric queries fail as C does.
- Tags given by the author are robust, but nobody tags every edge. E uses the ids minted for authored steps as tags the author never has to write.

## The recommended design

**1. Two forms of name, plus a copy mark.**
- *Made*: `(operation, role)`. Examples: an extrude's wall or cap, the blend face of edge E by Fillet 9, a shell's inner twin of F, a split's section face with its side. A role may cite the thing it was made from.
- *Met*: the set of things that meet there. This replaces `Seam`, `SectionEdge`, `TrimEdge`, `EndArc`, `Mitre` and similar roles. Vertices keep today's senses.
- *Copy*: only an operation that makes a second one of something adds a mark: a placement, an instance, a mirror, a family member (`Copy { by, at, of }`).

**2. A cell is a set of these, usually one.**
- A face glued from F and G is `{F, G}`, and a flush edge or a band rounding several edges works the same way.
- A Met edge cites the face whose area lies along it, not the whole merged face. So gluing something at F's far side renames nothing here. This changes N3's sentence on a seam's side.

**3. Telling pieces apart, only when the author picked one of several.**
- The selection then adds which side of which divider it is on: "the part of E before Hole 5".
- It stores the walls that piece touches, and the walls that only its siblings touched.
- If that piece is divided again, all its parts are denoted. If the siblings disappear, it holds. If the divider no longer divides, it refuses.
- Pieces that nothing distinguishes stay a tie, as today.
- **This is the least certain part (likely, not sure).** Two operands may each bring a different piece of one face with no recorded divider. The rule must then be read off the finished body, not off one operation's discards.

**4. Two selected things that only look alike.** If "F meets G" matches edges on *different* curves (a plane cutting a cylinder in two lines), the pick stores which one. A stored name that later matches several curves is ambiguous, never "all of them". Only pieces of one curve are taken together.

**Worked example.** Block by Extrude 1. The fillet selects edge E, drawn by profile corner `s2`.
- *Today*, with Hole 5 cut ahead of it, E's name goes from `From{b1, E}` to `From{b2, From{b1, E}}` and the fillet fails, though E is untouched.
- *Under E* it is `Extrude 1 / corner s2` in both.
- If Hole 5 crosses E, the fillet rounds both stretches. A colour on the blend face "Fillet 9 of E" covers both blends.
- If the hole is instead moved ahead of the extrude's other cuts, nothing is renamed.

**What E leaves possible that some may not want**
- A selection made when only one end of E survived denotes both ends if the hole that ate the rest is later removed. The author pointed at E, so I think this is right, but they never saw the second stretch. The edit's report should say "Fillet 9 now rounds two edges".
- An operation can round or open more cells than before, though never outside the thing selected.

**Reversibility.** Adding a stricter rule later (refuse when the count changes) is easy. Going back to paths is not, but I see no reason to.

## What has to change for it to be consistent everywhere

- **Operations**
  - No emitter wraps. Cut, union, intersect, shell, blend, draft and split pass names through.
  - Place, instance, mirror and family add the copy mark. The section face states its side.
  - Dividers accumulate over the body, not per operation.
  - A table becomes its operand's table plus the changed rows. That is what `[operations.local]` needs, and rewrapping every row prevents it today.
- **Kernel**
  - Birth records stay the source.
  - They must answer "which operand faces' area lies along this edge" and "which pieces do these walls separate". The second extends the obstacle record that `borders.rs` reads.
- **Document**
  - `Select { body, names }` keeps its shape; its items become sets with an optional side.
  - Inserting an operation re-points body reads as now, and touches no names.
  - `Rebind` stays the explicit repair. It gains a form that replaces one *maker* everywhere, so one deleted feature is one repair.
- **Stored forms**
  - `From`, `Fragment(Ends/Borders/Keeps)` as path segments, and most meeting roles go.
  - All stored names and name goldens are re-baselined.
- **Readers**
  - The resolver returns *held / grown / tied / not made yet / gone*, and the diagnosis ladder shortens.
  - Seats accept several cells. One-pose seats accept them when all share a carrier.
  - `coincide.rs` and `checks/at_rest.rs` peel `From` to learn which operand a cell came through. They must ask the operand's table or the birth record instead. This is the least obvious dependency, so scope it first.
  - A colour can be keyed by name alone and follow its face through a boolean.
  - Selectors gain "made by this operation" directly. That settles `work/refs/a-name-pattern-cannot-say-descends-from-this-node.md`.
  - The name-carrying halves of `take_over.rs`, `continuation.rs` and `successor.rs` go. Split and inline still rewrite copy marks.
- **Ratified text**
  - names README: N1 (what passes an entity on), N2 (qualifiers), N3 (seam sides, "a merge retires its constituents"), NS2's four forms, NS4's one name per cell, and N5.
  - REFERENCES: DM3, DM4 ("records the read, not the depth"), DM6 and DM7.
  - DESIGN: `[operations]` "Selections" and `[repetition]` member names. `[identity]` keeps its principle.
  - `Node::Fillet`'s "selection freezes" (#217): its intent stands, since nothing outside what was selected is ever taken in. Its wording, that a selection never grows in number, does not.
- **Checks**
  - Build one solid from the same makers in every order that yields it, and require equal names.
  - Insert a feature elsewhere, and require no renames.

This is a wide change, though most of it removes things. I did not estimate its size.

## Questions this leaves for Ev

1. May a selection denote several cells when an edit divides what was selected? *Lean: yes.* On no, only the "cut in two" row changes, to a refusal offering both.
2. Should that be said? *Lean: a line in the edit's report, not a finding.*
3. When a cell has grown beyond what was selected, refuse or follow? *Lean: refuse, except where only the carrier is read.*

## Confidence

- **Sure:** `From` causes the insertion and swap breakages; it conflicts with NS3; something must still mark copies.
- **Likely:** Made/Met/Copy covers every operation; delta tables follow; the *grown* rule.
- **Unsure:** the exact rule for pieces, and what it costs to keep dividers across operations. I would prototype that first, on a slot, a crossing pocket, and a union of two separately trimmed halves.

## For the orchestrator

- **A limit E does not remove.** Ids come from a chain of all earlier edits (`mint.rs`). Editing a part in the app keeps its ids. *Re-running a script* with a hole inserted near its start re-mints every later id, so another document's selections on those still break. `work/refs/a-name-through-a-parts-assemble-moves-with-every-earlier-part-edit.md` is the same effect. E cures its `⊔` case only where the part's makers keep their ids. For an API-first kernel this needs its own fork.
- **Provenance is only partly checked.** Ev approved PR 5423 (seam sides carry their read) with "no real opinion on the order but this seems ok". I could not reach #217 (404), and my history searches for the `From` wording did not finish. Treat both as unverified.
- **Actions.** I built nothing, pushed nothing and edited no checkout. The permission check blocked one shell call that ended in a pointless `rm -f /dev/null` I had typed by mistake. It did not run, and I re-ran only the reads.
