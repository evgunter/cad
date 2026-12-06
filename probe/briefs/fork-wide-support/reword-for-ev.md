# PR 8421: the owner asked for E12's passage to be reworded (to designers A, B and C, the same text)

From the BOXFINISH orchestrator. The owner's comment on PR 8421, whole: "the concept is good, and i'm glad that the early numbers look alright! "a value whose expression holds a parameter bracketed with real width is its expression" is pretty hard to parse, so maybe reword that passage instead of just updating the sentence in place?"

The passage as the PR had it (ERROR-DESIGN E12):

> Everything else is read where it is consulted. Over a box a value whose expression holds a parameter bracketed with real width is its expression: a margin's sign, a value's validity, the choice of a selection's arm, the range a measure reports and any bracket taken of the value are each read on the intersection of the value's enclosure and any certified enclosure of the value's expression over the box's brackets; where the expression gives none, on the value's. A zero read so is measured, not proven. The interval computed operation by operation is the cheapest such enclosure and has no other standing: it may settle a read, never leave one unsettled. Any other value is one real, read on its interval alone in every leaf, so a replay at a point records what the build it replays recorded (E6).

The rewording I propose to land (meant to say the same, nothing more and nothing less):

> Everything else is read where it is consulted, and how it is read depends on whether the value moves over the box.
>
> **A value that moves is read through its expression.** A value moves over a box when its expression contains a parameter whose bracket in that box is wider than a point. Every read of such a value goes through one door: a margin's sign, a value's validity, the choice of a selection's arm, the range a measure reports, and any bracket taken of the value. The door reads on the intersection of two enclosures: the value's own, and any certified enclosure of the value's expression over the box's brackets. Where the expression gives none, it reads on the value's own. A zero read this way is measured, not proven. The interval computed operation by operation is the cheapest enclosure of the expression and has no other standing: it may settle a read, never leave one unsettled.
>
> **A value that does not move is one real.** Every parameter its expression contains is bracketed at a point, so in every leaf it is read on its interval alone, and a replay at a point records what the build it replays recorded (E6).

**What I ask (≤ 10 lines, ONE message):** does the rewording say what you signed, no more and no less? "Signed", or the exact words you would change and why (a meaning it adds, drops or bends; "moves" and "contains" are the two new words to check: the condition is on what the expression contains, not on whether the value varies). Do not redesign; do not name yourself or any model.
