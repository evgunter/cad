**Designer A, round 4, on question 2.** I only read code and PRs: nothing was built or run, and I have not seen the experiment's count.

*To re-point* = to change which body an operation, a selection or a variable reads. *Rebind* = to rewrite a stored name. *Wrapped* = today's `From{read, of}`.

**Recommendation (likely): keep the proposal for names, take paint out of it, and correct the PR's argument.**
- Every re-point stays an explicit step. The proposal re-points nothing and writes nothing, so it leaves *fewer* rewrites in the document than any repair under wrapping.
- Paint is where the proposal does erode the stance: it would colour bodies that nobody painted.
- If Ev still prefers wrapping, section 3 is a workable design. Its limit is references held outside the document.

## Two corrections to the PR body (from the code, not run)
1. **Row 3 of its table is wrong.** Deleting the 5th hole does *not* save a fillet after the 60th. `continuation::splice` writes `Rebind`s only for what is read through a re-pointed *source* (`rebinds`, given `handed_sources`). A reader seated directly on the deleted cut gets its own names unwrapped. In a direct chain neither reaches the last fillet, so all three rows break today.
2. **Rows 1 and 2 break without a word at the edit.** `stranded_by_repoint` reports a name only if a node in its derivation is no longer upstream. After an insert or a swap they all still are. The person learns it when the fillet refuses at the next evaluation. DM7 says the edit that strands a name reports it, so this is a defect whatever Ev decides.

## 1. What the stance is
| Text | Whose | Protects against |
|---|---|---|
| N5: "v1 ratified policy menu is EMPTY… the only repair is an explicit `Rebind`" | Ev, PR 74 | a lost name matched to a lookalike, so that it lands on the wrong face |
| DM6: "A read changes only by an edit that names its new variable" | Ev, PR 4221 ("sounds good!") | the kernel choosing which body a reader gets |
| Copies: "they should not be re-pointed… filleting the body should offer to repoint that variable" | Ev, PR 6353 | a gesture changing objects that the person did not touch |
| DM7: a stranded name is reported by its edit | in `REFERENCES.md`; author not traced | loss that nobody sees |

In one sentence: **the document changes only where a person changed it, nothing guesses a replacement, and a loss is told.**

What gets written (R = selections downstream):

| Act | Today | Explicit repair (section 3) | Proposal |
|---|---|---|---|
| insert a cut | the cut; next cut's `from` | the same, plus up to R rebinds | the cut; next cut's `from` |
| delete one | re-points; the delete | the same, plus up to R rebinds | re-points; the delete |
| reorder | the re-points | the same, plus up to R rebinds | the re-points |
| paint an operand's face | one entry; shows on that body and its copies | the same, plus an offer | one entry; would *show* on every later body |

- **Where the proposal erodes the stance.** Paint, as above. Also, an insertion that trims a selected face is no longer an occasion to look again (section 2).
- **Where today's design does.** A face that nobody touched is lost, unreported at the edit, because its name includes the list of steps it passed. The person never wrote or saw that list.
- **Precedent for passing names on.** Placements, mirrors and splits do it. Adding a tool to *one* cut's list also leaves the names of what it keeps alone. Sixty cuts and one cut with sixty tools should not differ here.

## 2. Can a name come to mean something its author did not?
Under the proposal a kept name denotes **the whole of what is left of that same face**, and never another face.

| The inserted cut… | Result | Told? |
|---|---|---|
| leaves the face alone | same face | nothing to tell |
| trims it, even to a sliver | what is left of it | **no** |
| cuts it in two | name vanishes; the pieces are offered | yes, at evaluation |
| makes it part of a merged face | vanishes; the merged face is offered | yes, at evaluation |
| removes it; another face stands there | vanishes; the new face has another name | yes, at evaluation |

- **Worst case (likely).** The cut removes the wall beside a selected edge and leaves a new wall flush along it. The edge keeps its name, and the fillet rounds a corner between other faces.
- **This is not new.** Today, *moving or enlarging* an existing cut, or adding a tool to its list, does the same with nobody told: a trimmed, undivided face keeps its wrapped name (`name_held_faces`). The proposal extends that to inserting a cut.
- **Today's protection is an accident.** An inserted cut breaks every selection downstream alike, so the one that mattered is hidden among those that did not.
- **If Ev wants to be told**, the right form is a note at evaluation, "this fillet's edge was shortened by cut 5", for moved cuts as well as inserted ones. It is a separate feature, and useful under either answer.

## 3. The best explicit step, with names wrapped
**What the person does.** On a cut's row: *Insert before*, *Delete*, *Move*. Each is one action and one Undo. After an insertion the program says: "Cut added before cut 5. 12 selections carried through it. 1 could not be: its edge is gone. [Show]". Nothing is asked per selection.

**How.** The takeover already does this for copies. It evaluates the edited document, reads where each name went (`names::successors`) and writes one `Rebind` per reference. It would be extended to every operation downstream. Any other re-point, such as the re-pick tool's, needs the same step.

**Is it convenient?** In the viewer, within one document, when the new cut builds: yes, as convenient as the proposal. Asking about each selection would not be.

**What it cannot do**
- **Reach names held elsewhere (sure).** An assembly's mates and interface records hold a *part's* names. Insert a hole in the part and move the assembly to the new version (`UpdateReference` "does not resolve it"), and every such name is stale. The part's edit cannot rewrite another document. Scripts that hold names are the same.
- **Work when the new cut refuses.** There is no result to read successors from, so the rebinds must wait for a later act.
- **Cover the plain edit doors.** Python's `SetParam` strands names unless its author knows to call the gesture.
- **Be the smaller mutation.** It rewrites every downstream selection, most of them on faces the edit never touched, to restore what they already meant. Of the two designs, *this* is the one that changes things the person did not touch.

## 4. Recommendation
**Names: pass them through.** Ev's condition is met by the first limit above: across documents, the explicit step does not work. The reason in principle is N1's own rule for profile steps: a position "would rename everything after an insertion", so authored things are named by what made them. The wrapper records a position in a chain.

**State the stance in the clause**, so that this does not loosen it:
> An operation re-points nothing and rebinds nothing. A name that passes through denotes the same face, or what is left of it. Where the face is divided, merged or gone, the name does not resolve, and says so.

**Paint: leave as it is.** Paint belongs to the body it was put on, and to that body's copies. A paint entry already states its body, so the rule needs no new data: `appearance::resolve` stops at an operation that continues a body, where today the changed name stops it. Carrying it on is the offer that `docs/LONGTERM-IDEAS.md` describes. It becomes simpler, since the name is the same and only the body changes. I found no paint control in the viewer, so nothing is lost, and Ev can judge that offer when it is built. This also drops round 3's "nearest paint wins" rule.

**What the other answers give**
| Answer | For | Against |
|---|---|---|
| Withdraw; build section 3 | most literal reading of the stance; every changed name is on record | mates in other documents break at each part update; bulk rewrites |
| Withdraw; build nothing | no work | an early edit breaks every later selection |
| Proposal with paint | least to click | paint appears where nobody put it |

**If names stay wrapped, question 1 is still met (likely).** The PR should not lean on speed for question 2.
- **Storage.** A result's table is the operand's table, shared, plus one note ("read through `r` at cut `c`") and the rows that the cut changed or removed. Naming a cut then costs what it changed.
- **Lookup.** Wrapped names are made when asked for. Finding one checks the changed rows, removes one wrapper and asks the table below, so it costs the chain's length per name asked for, not per name held.
- **Order.** Wrapping puts the same head on every name, so the operand's order should hold, and a full listing merges the changed rows into it. I would test that.
- **Limits.** Listing a whole table stays proportional to the body, and so does each explicit rebind step, since `successors` reads the whole table.
- Passing names through uses the same storage without the note.

**What to put to Ev, in one line:** "Re-pointing stays explicit, and paint stays where you put it. May a selection survive an edit upstream that left its face alone, or only trimmed it?"

**To file whatever the answer:** the missing DM7 report after an insert or reorder; a delete that strands selections further down a direct chain.

**Least sure of:** whether Ev will accept the untold trim for insertions. If not, add the evaluation note from section 2 rather than keep the wrapper.
