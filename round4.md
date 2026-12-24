# Round 4: Ev's answer

On PR 10510 (its body is what Ev read: `gh api repos/evgunter/cad/pulls/10510 --jq .body`), Ev wrote, 2026-12-24:

> 1. yes, absolutely!
> 2. hm, i thought that the idea for these was to have the repointing be an explicit step? i think so far there's been a pretty strong stance against automatically mutating things like this, and i don't want to erode that unless it really doesn't work conveniently otherwise.

Question 1 is settled. This round is about question 2 alone: whether an
operation that continues a body passes that body's names on.

Read `docs/prompts/designer.md` again, section 2 above all: a question of
Ev's probes the reasons and is not a lean. You are not told the other
designer's reply, and neither of you is told mine.

Work out:

1. What is the stance, exactly? Find where it is ratified (DM6 "No edit
   infers a re-point", N5's empty policy menu, DM7, others) and what each
   was protecting against. What in the document would be mutated, by whom
   and when, today and under the proposal, for: an inserted cut; a deleted
   one (what the delete gesture writes); a reorder; paint on an operand?
   Say plainly where the proposal does erode the stance, if it does, and
   where today's design does.
2. Can a selection or paint, under the proposal, come to denote something
   that its author did not mean, with nobody told? Look for the worst
   case: a kept face that the inserted operation trims to a sliver, that
   it cuts in two, that merges, or that another one replaces.
3. Ev's condition is "unless it really doesn't work conveniently
   otherwise". Design the best form of the explicit step: what the person
   sees and does when an operation is inserted, deleted or moved, with
   names wrapped as today. Then say whether that is convenient, and what
   it cannot do. An experiment is counting what today's code asks of the
   person, and you will get its result if it comes in time.
4. Then your recommendation. It may be to withdraw the proposal, to
   narrow it (for example to take paint out), to keep it with a better
   argument, or something else. If names stay wrapped, say how naming a
   cut then costs what the cut changed, which question 1 now requires.

At most 80 lines. Read only: build and run nothing.
