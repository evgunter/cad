# PR 11130: the two reviews, and what to do

`A.md` and `B.md` beside this file are the reports, in full. Both say
NOT-MERGEABLE-AS-IS, for one fault that each found alone. No wrong body turned
up in some 5,000 operations. Their rows are on `bypiece/review-11130-k7wq` (A)
and `bypiece/review-11130-k7q3` (B); some are red on purpose.

| Finding | Decision |
|---|---|
| **MAJOR (both).** A touch between a solid of A and a solid of B is lost in silence where both cells were kept whole: a `∪` whose pieces stand apart, and an `∩` of overlapping pairs | **Fix at the cause.** `MadeCells` rests on "what two carried cells do to each other, the operand's cells already did". That holds within one operand. A cell of A against a cell of B is this operation's to decide, and no operand holds it. So a carried cell has to say which operand it is of, and a pair of two operands is read. Do not cure it by keeping the trial unions' records: that would leave the `∩`. Two traps: (1) an overlap that the operand held may show again between a cell of A and one of B (in an `∩`), and is still not said again; (2) what cannot be read is `unread`, never nothing. Then look wherever else a `MadeCells` is built from more than one source. The header, `made.rs`'s doc and the README's "read once, by the gate" say who reads such a pair |
| A MINOR 2: 11 of 13 planted faults survive | **Fix the rows.** The drawn rows check the records: each touch that the `⊔` of the runs' own bodies finds is on record or `unread`, none twice, each citation the right one and not only in range, `from` of both operands, `unread` handed on. They draw flush unions. Plant A's 13 again, and list what each does |
| Both: a refusal by solid on a flush draw may be anything | **Fix**: held to `FLUSH_REFUSALS`, or to what one run of the same scene refuses. `ClassificationInvariant`, `JoinDesync`, `ResultInvalid` in that list: each goes, or has a tracker row that says which scene |
| A MINOR 4: `from` is empty for a union that swallows a piece, for a cut with a hollow tool, and for a meet inside a piece | **Fix.** Piece C names its pieces by it. Where the run read one solid of that operand, it is that one. Where it read several and no face tells, ask the door that says whether a point is in a solid. If that does not decide, say so in the type, not by an empty set |
| A MINOR 5: many pieces that all overlap cost about 9 times for twice the pieces (16: 47 s, debug, where the `⊔` takes 8.8 s) | **Profile first.** If a census, a part or a carve is made again for each run or pair, make it once. Give the figures for 4, 8, 16, 32 in the body. If what is left is the runs' own cost, a P2 row holds it |
| B MINOR 2: two runs record less of a divided seat than one run does | Say why the gate records nothing of the minted vertices there. If a meeting goes unread, fix it. If it is that the two faces' rest holds its bound (PR 11327's rule "a touch is recorded once"), a row pins it, and a sentence says so |
| A NOTE 6: `of_one_material` reads the wall at `he_plus` only | Make it read both, or say why one is enough |
| A NOTE 9: `[topo.one-run]`'s "comes back as it was" did not hold for a `t` inside both of two overlapping pieces | Make the sentence true. If main has the fault, a row |
| A NOTE 7, B NOTE 6: no placed form, one tool, a run that leaves nothing is not published | Not here. They go in piece C's row with your probe facts |
| B NOTE 5: `HeldPierceUnbuilt`, `CarryRefused` and others where pieces of one operand share faces | One row each, where none holds it yet, with B's scene |
| Style: `own`, `fates`, `unmerged`, `held`, `descent` rebuild what the Boolean made of each cell from its naming and holdings, 170 lines (both reviewers) | **Take it.** Split, shell and draft each offer `lineage()`, and so should the pair Boolean, in its own file, with `by_solid` reading it. If the Boolean knows the fact already, state it from there and do not derive it again |
| Style: `MadeCells::of_runs` puts "the first solid of its run" in `descent`, whose type means operand solids | Take: with the operand of a carried cell this changes shape in any case |
| The rest of both Style sections | Take what is cheap: `RunLeft::Stands` holds its side, places and keys in one vector, a map for the cached unions, the `loose` census not taken for a cut's tool, one `bounds:` comment, `held`'s `own`, the header against the README |

**Order.** Fixes first, on this head. Merge main (PR 11330 is on it; mind PR
11922's private items) when PR 11316 has landed, which I tell you. If your
piece C probe is mid-way, push what you have and set it aside: this comes
first. Tell me when the MAJOR's fix is pushed with its rows, without waiting
for the rest, and again when all is done. A confirming read follows.
