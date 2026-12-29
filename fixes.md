# PR 11327: the second confirming read, and what to do

`report-3.md` beside this file is the report, in full: NOT-MERGEABLE-AS-IS, two
MAJOR, both regressions against main. Scenes and faults are on
`bypiece/review-11327-7ba647` (`crates/editor-core/tests/review_c/`,
`end-wall.txt` first). This is the last pass: these items, nothing beside
them, a push after each.

| Finding | Decision |
|---|---|
| **MAJOR 1.** A fill that ends at a wall or a floor covers a part of that face, and the carve says that the face grew. A touch wholly on the covered part refuses `Stale`; main builds it | **Fix.** Whether an end takes from its end face or gives to it is not the blended edge's convexity: it is what the carve does to that face there. Read it from the carve (which side of the old bound the new rim lies on), and name the part as it is: grown, cut off, or covered. Then look at each other `match` on convexity that stands for adds or takes on a third face. `a_false_record_on_a_cap_refuses_stale` stays as it is. Rows: `end-wall.txt`'s, by both verbs, held to the direct side, and the convex edge that ends at a wall |
| **MAJOR 2.** Where the `⊔` could not record a touch, main's blend records it or says it unread, and this one says nothing | **Fix the silence.** Trace it on the two plates with posts (main 7 unread, here 0) and on the triangle in the L (main 6 records, here 0). An operation never knows less than main's did and says nothing: what its gate or its confirm could not read of a cell that it made is said. If main re-read cells that the blend did not change, `[topology.records]` forbids that part, and the operand's own finding holds it: then say in the P2 row which of the 7 and the 6 are of that kind, scene by scene, and that main said them. What is on a made cell must be said here |
| MINOR 1: the argument in `reach/grown.rs` is false for two saddles | Take the sentence out, and say what holds: the closed form or the grown band says Undecided there. The reader's two balls as a row if it is cheap |
| MINOR 2: a fill on the other piece's fill is not in the *Not yet* | A clause in the README, the row and the body |
| MINOR 3: two faults are green | `added_material`'s (a piece with a reflex corner): a row, since it could say a false overlap. `made_unread`'s: a row, or the branch goes if it changes nothing |
| NOTE 1: a rest half under a round fill | A sentence in the P2 row; no code |
| NOTE 2 and claim 8 | The closed row, the body, the README's "as the end of a fill does" and the comment in `end_face.rs` follow MAJOR 1's fix |
| Style: `D1` at `build.rs:131`; the comment on the third confirm | Take |
| The rest of Style | Not now |

Then: the first read's scenes, `end-wall.txt`, `plain.txt` and `rand.txt`
against main: nothing that main builds refuses, and nothing that main says goes
unsaid but what the P2 row names. That tally goes in the body.
