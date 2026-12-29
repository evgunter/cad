# PR 11327: what the confirming read leaves to do

`report.md` beside this file is the reader's report, in full (verdict
NOT-MERGEABLE-AS-IS at 67440a3ae0). Its runner is on
`bypiece/review-11327-cq7m3`, `crates/editor-core/tests/review_c/` (target
`review_c`, `SCENES=<file>`): it blends the assembly whole, then each piece
alone and assembled, and compares. **Use it.** Every scene that main builds has
to build here, and to say what the direct side says. Both regressions came from
a fix that no plain scene was tried on.

| Finding | Decision |
|---|---|
| M1: a piece clear of a blended round rim, or beside a filled foot, refuses `ContactCarry { Unread }` | **Fix.** Two questions share one list, `minted`: "is this cell new?" (the made cells) and "may the carried touch have landed here?" (the carry). Part them. Where the rest of the two faces landed on what is left of the support, that rest holds its bound, by your own rule "a touch is recorded once", so an unread new trim beside it is no lost touch and is not asked. Never cure it by dropping an unread candidate where the touch did NOT land elsewhere: that would be a silent loss. PR 10424's cycles have the same trims: try them too |
| M2: two pieces that share an edge alone, blended alike, refuse `MintedMeeting` | **Fix**, with the same parting. B's scene has to go on giving the direct side's records |
| M3: a certain overlap in the pocket of a mixed corner, where there is none | **Fix.** Whether a strip is covered is a fact of what ALL bands of the request leave there, and not of one crease's convexity. Where a strip's part is not decided so, the reading of the added material answers, never `covered`. A false certain overlap is the worst answer here after a silent one |
| M4: a rod tangent to the wall at the trimline refuses the chamfer, `CoincidentWedgesOverlap` | Fix if the curved pair that stays unread can be handed to the made step, as an unread kept piece is. If that takes more than an hour or two, mark it *Not yet* beside the rule, with a P2 row: main refuses it too |
| m1: "undecided" also where the request does not touch the other piece | Cure it if M3's fix does. If not, the README sentence and the P2 row say so truly, with the scene |
| m2: a block over two fills is said as one overlap, the assembly says two | Stays: one finding for two solids, as the draft has it on main (PR 11330). The README and the row's allowed differences say so |
| m3: conditions no row catches | A row for each: `said`, `two_planes`, `contact_grown`, the one-sided filter. If a condition cannot be made to matter, it goes |
| B m3 half-fixed: "recorded once … on one of them or on both" is untrue of a split | Make the sentence true of what the code does |
| NOTE 1: the `⊔` could not decide, and the blend then says nothing of a touch | File it, P2, if no row holds it. The same for NOTE 2 |

**Rows.** A table of plain cases, one per band shape (open planar, ruled, round
rim, mixed corner, cap end, PR 10424's cycles), each with a piece that rests
clear of the blend, up to the trimline, across it, on the strip alone, and
touching the blended edge alone; fillet and chamfer; held to the direct side.
Keep each under the slow bar where you can, and put the rest in the slow set.

**The README rule on a kept piece that does not read** ("the record goes for an
operation whose gate then reads that piece afresh"). The reader takes it for a
new decision. I read `[topology.records]` so: "records are written by the op
that changes their cells". A piece of a cell that the op CUT is a cell that the
op changed, so the op decides its touches, in the made step. That holds for
those cells only. So make both the code and the sentence say so: a cell that the
op did not change is never read afresh, and keeps its record or refuses. If the
code needs more than that anywhere, stop and tell me: that would be Ev's to
decide. Name this reading in the PR body.

**Style, all of it cheap:** `made_touches` runs the gate's reading once to drop,
and `validate_made` once more to record: one reading that settles both, if the
structure allows it, else a line that says why two. `Strips::hold`'s cursor gets
a type, or goes. `strips.rs`, `shape`: a member that a curve refuses may not be
dropped without a trace: refuse, or hand it on as unread. "D1" is cited by its
clause id. `added: want.added` in the test: list the allowed differences by
scene.

**The body** has three sentences that are untrue (the report's claim 10), and
the sweep README one.

**Order.** Finish the merge of PR 10424 and of main (PR 11330 is on it) first,
push it, then these. Tell me at each: the merge pushed; the fixes pushed, with
the runner's tally over the reader's scene files, on the head and on main.
