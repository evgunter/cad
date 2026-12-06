# Round 25: the wording is closed; one question of substance I found

`A-round-24.md` and `B-round-24.md` are beside this file. You both
signed the merged text with the same three replacements in substance.

## Closed (say only if a sentence here is false)

- **The certificate sentence, without the list**: identical in both
  replies. Taken.
- **`K` in DL2**: "and a document with more parameters n than the
  largest compiled slot count K, built ⌈n/K⌉ times, reuses the
  parameter-independent subgraph across those builds the same way."
  (the reply that defines n as well as K). Both replies checked
  `eval/memo.rs`'s `ContentBits for Dual` (feeds value, then deriv).
- **The poison sentence is replaced.** Both of you found it is not
  E9's. The two replacements differ, and one clause of one of them is
  false of the page it cites: "a proposed value, which a dual takes
  with the tangent of the equation it solves". geom-core's README has
  "A proposal (DL5.2) has no derivative the model determines, so the
  variants that hold one hold it in a type that … has no values at a
  dual (`Real::Admits`)", and gives the tangent of its equation only
  to "a solved value the model does determine (a crossing parameter a
  body stores)". So the text takes the other: "What may enter a dual
  from outside the scalar, and with what tangent, is DL5.2's,
  unchanged: a number the model determines enters with the tangent of
  what determines it, or the dual build refuses there."

## Open: findings a base-scalar build makes at a DOOR, not at its finish

Your text gates the copied-out base "as any other" at each finish and
has every certificate "earned at the base, or read from a finished
base operand". Three more sentences on the ratified pages lean on a
base build that the state removes. I found them by grepping the
design pages for "base build"; neither of you has quoted them:

1. geom-core README, DL5.2: "A stored crossing parameter's door has a
   dual side beside the admit door: at a dual it keeps the base
   value's bits and adds the tangent of the equation the root solves
   (…), and runs no check, **since the base build made the finding
   (DL5.3)**."
2. geom-brep README: "…so it decides on the value channel and answers
   at every deciding scalar, **a dual the meetings its base build
   finds**."
3. geom-brep README: "…its crossing is admitted with that reach
   (`geom_core::solved::Reach`), a reach with no finite bound refusing
   at the door; **at a dual the base build's reach is stated beside
   the lifted value**."

The problem, stated without an answer. In a base-scalar build some
findings are made at a door and, as far as I know, not again at the
finish: the admission of a proposed number (that it lies in the
enclosure its search proved and reads on within the band, with the
reach that check produces), and the door-time certified validations
the present DL3 lists (the fitted pcurves' `FittedLane`, the offset
fit's `OffsetFitLane::recertify`, the hollowing verb's `ShellDoor`,
the census door, the edge certificate at attach). Today a dual runs
none of them and is sound because a separate base build ran them all.
In the state there is no such build, a dual's doors still construct
and never certify, and DL5.3 closes a finding to a dual "on the
dual's value as well as its tangent".

So, against the tree:

- **For each door-time finding** (start from the list above and add
  what it misses): in a base-scalar build, where is it made, and does
  that scalar's finish repeat it? In the state, where is it made for
  a dual build: at the base finish on the copied-out body (then the
  text's "earned at the base" must cover more than certificates, and
  say what), by a refusal at the dual door as today, or nowhere?
- **If any is "nowhere"**, the text's "Not a weakening" bullet is
  false and the state has a hole: say what the state is then.
- **What a dual door that solves a number reads for its reach**, with
  no base build to state it.
- **What sentences 1 to 3 become**, in exact words; and whether any
  other clause of your text changes with the answer.
- ERROR-DESIGN's open-questions list has "**Vector-forward duals /
  reverse mode** — pure performance; revisit when the Band 4 corpus
  prices n-pass sensitivity runs." The state adopts several
  derivative slots per number. Say whether that entry changes.

`docs/prompts/designer.md` binds. This may change the state, so
`## For Ev` again if it does; otherwise only `## For the
orchestrator`. Say where you looked for each claim.
