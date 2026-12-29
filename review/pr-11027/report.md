# Review of PR 11027 at 372d5cc1fb (diff from main at 1011cec8d3)

**Verdict: APPROVE-WITH-FIXES.** Fix M1 and M2 before merge. Taking one member out, the way back in the product's own list, the grid and the `placed` fix all hold.
Probes: `mod review_10573` at the end of `crates/viewer/tests/lists_keep_their_entries.rs`, on `doors/one-member-of-a-listed-family-review`. All were driven through the session's operations, and not in the window.

## MAJOR

**M1. A click on one member adds the whole pattern where the product's list has no entry of it** (demonstrated, `a1`, `b1` to `b4`). The README says that such a click "takes out or adds that one".
- Never in the product: click member 1, "Add to the product". All three come in: 24,000 mm³ and not 8,000.
- Taken out one at a time with nothing else in the list, so the entry goes: add member 1, and all three come.
- Members written out, `[xs[2], beside]`: take member 2 out and add it again, and members 0 and 1 come with it. So a take and an add of one member are not each other's reverse.
- **Nothing tells the person.** The button says only "Add to the product", as it does for the pattern in the graph. With an entry left, the same click brings one member, and the button names it.
- In 960 random steps, 55 adds of one member moved others too; every one that I printed (16) had this cause. `absent` answers `None` where no entry reads the family, and `Door::Add` takes it whole.

**M2. In a group, a pattern that is used up cannot be added back** (demonstrated, `h1`). The body says that this gap is closed.
- A group lists `[…xs, d]` and the product holds its copy. Take each member out by hand, or unite each with a body and delete the unions. The list is `[…xs less all, d]` and the boxes are out.
- "Add", on a member or on the pattern, is greyed: "Place's source reads an unnamed variable, which is a list of bodies, where it takes a body. Recourse: write a binder, `{k in …}`".
- No "Take out" is offered on the pattern either, since nothing of it is held. Of the pattern's buttons, none helps; what I know is left is an undo, or editing the list.
- Cause, by inspection: `absent` asks `listed_in_product`, which reads `lists_in` and so `reads_shown`, and that passes over an entry which shows no body.
- The lane's group row has a list of one family alone. That list goes with its last member, so the row never meets this.

## MINOR

**m1. A member taken out by hand, then a lower count, and the product is gone** (demonstrated, `a2`). Take member 2 out of three and set the count to 2: "the body the slot reads: … failed". The refusal is loud and is the ruled reading of a key out of range. But here no feature is broken, and the person only removed a box that would no longer exist.
- With only member 2 out, "Add" on the pattern says that it is in the product already.
- With all three out, "Add" on the pattern is live and lands, and **the product is still broken**, since key 2 stays.
- `put_back` could drop keys that name no member, and an add of the pattern could offer that.

**m2. A name held on one member stops another from being taken out of a group** (demonstrated, `a6`). A shell of the group's copy is open at a face of member 2. Taking member **1** out is refused: "an unnamed variable picks the pattern …: re-pick or delete what reads that first". `piece_picked` still asks about the family, which was right when the press took all of it.

**m3. The graph's button does not say that it takes the pattern** (demonstrated, `a1`). In the world it says "Take out of the product", beside "Take the pattern of …[1] out of the product" for a member. In a group the same press names the pattern. So a person who looks at one button cannot tell; the member's button is clear.

**m4. Three faults that I planted survive.** I ran the rows most likely to meet each, and not every row.
- `body_picked` answering a split's member and not its half.
- `without_member` dropping a read that names several members.
- A member's button leaving out "in each" copy where the group is placed more than once.

Four others turn a row red: a list that shows nothing kept, `placed` taking every body, `holds` always true for the pattern, and an add of the pattern that ignores features.

## NOTE

- **N1.** A member that the product shows only through a list inside its list (`[[…xs], beside]` in the world) is said not to be in the product. "Add" then puts the whole pattern in twice (3 loud; `a5`). By inspection main does the same. I know of no press that writes such a list.
- **N2.** In a group that also holds another version of the patterned body, a member taken by hand came back when the button was "Replace Shell with the pattern …" (`g1`, once in 84 presses). The words do not say so.

## Your questions

1. **Can a person tell before pressing?** For a member going out, yes. For a member coming in, only where the list has an entry of its pattern (M1). For the pattern in the graph, not in the world (m3). Undo, redo, save and reopen kept the document at every random step. A raised count is right; a lowered one is m1.
2. **`y1` and `z5`: fixed.** Three unions deleted in both orders: the pattern comes back at 24,000 mm³ and one member at 8,000. `z5` is refused in both spellings. The random check of both spellings: five differ in about 230, and all five are refused in both. The grid is right: the button names `[1, 1]`, and a combine deleted there comes back. So are two shells, deleted in both orders after a member was taken by hand. A pattern in its own space is moved into the world by the door, and its members then go out and in alone. **A group: M2.**
3. **A pattern emptied by hand should lose its entry, I think.** Someone who takes out each box, one by one, has said "none of this pattern"; at a count of 4 a box then appears in the product that they never put there (`a2`: 1,000 mm³ becomes 9,000). It also depends on something unrelated: with no other body in the list, the entry goes and the new box stays out. Your ruling rests on a feature that took the member's place, and by hand nothing did. I would keep the entry while a feature still reads one of its members, which leaves the lane's mixed row as it is, and drop it otherwise. If the entry goes, M1 must be fixed first, or the next add brings all.
4. **Adding a member that a feature still reads is not said before the press.** The button reads "Add …[1] to the product", as for any other. After it, the at-rest badge says 1 loud, for a union, a chamfer and a cut (`a4`). For a member used as a cut's tool, the badge had 1 loud already and does not change. The member is not in the default picture then, so a person has to show it first. I would add a word to the button, and not hold the PR for it.
5. **Two entries that show the same family:** a take removes the member from each, and what is shown twice goes from both (`a5`). A member that a result stands for reads as out of the product, and taking it is refused. A list inside a list: N1.

## Suites, in my own target directory

The viewer with `app`, fast set, on lavapipe: 2733 passed, none failed, my probes included. That build had my seven planted faults in it, switched off. **Not run:** Clippy, the gates, the slow set as a whole, and ε 1e-6. When I looked, the hosted run on this head was still going and an earlier one was cancelled, so there was no hosted verdict to rest on.

## Style

Exercised: Q1 to Q5, Q7. The first two matter most.

1. **Q1, sure.** "Is it in the product" now has two answers, `world::product_holds` and `group::holds_in_product`, and every asker has to ask both: the pane, `door`, and a test. `absent` makes the same split a third time by hand, and `taken_out` a fourth. M2 sits in the difference between them.
2. **Q1, sure.** `reads_shown` drops an entry that shows nothing, and `of_the_product` keeps it. One is asked "what is listed" and the other "what does the list say", under names that do not tell which.
3. **Q3, sure.** Two new rows are built so that they pass over the hard case: the group of one family (M2), and adds made only where an entry is left (M1).
4. **Q5, sure.** The README paragraph promises more than the code does: "takes out or adds that one".
5. **Q7, likely.** `Group::said` rebuilds from keys which members a joining family has, though `Member::shows` answers that. It then chooses between naming those in and "but" those out by which list is shorter, so one act reads in two ways.
6. **Q7, likely.** `without_member` keeps two flags through a loop with three exits, and empties its result at the end where neither held. It is hard to see from the code when a list goes and when it stays, which is what question 3 is about.
7. **Q2, unsure.** `door` and the press each call `absent` before `Door::of`. Nothing holds the button and the press to one order but that both were written so.
