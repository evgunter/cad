# Review of PR 10225 (`newverbs/profile-regions`), head `1a346b82d746b36e1379439610725eca20df3686`

**Verdict: APPROVE-WITH-FIXES.** No wrong body, volume, name or silent guess was found. The fixes are one false list in a design page, two misleading refusals and two test gaps. Nothing below is MAJOR.

## Findings

**MINOR 1. The list of edits that take a cap is incomplete.** `crates/editor-core/src/names/README.md:257-261`, and the PR body's "Two kinds of edit still rename a cap". DEMONSTRATED.
There is a third kind: any edit that changes a kept loop's depth parity, while its opening step stays and nothing is drawn round it.
- Delete the hole that an island stands in. The island's loop is now a hole of the outer region and its two caps vanish. Pose: rect x 1..7, hole 2..6, island 3..5, block 9..11; delete loop 1. Caps go from 6 to 4 and the island's are gone.
- A **value edit alone** does it: move the block to x 1.25..1.75, y 1..2, inside the first rect. Again 6 to 4. `README.md:255` says that a value edit moving a region *past* another renames nothing, which invites the wrong conclusion here.
The behaviour is sound: the name vanishes and is never given to another face. An author holding a letter's cap is told of two causes and meets a third. The edit door cannot say so either, since `ProfilePartition::openings` (`crates/editor-core/src/program.rs:1263-1266`) reads no value; its own comment knows this.

**MINOR 2. A sweep's refusal calls a loop by a number that the document does not use.** `crates/sweep/src/revolve/mod.rs:1062-1070`, and the other sweep errors that print a canonical `loop_index`. DEMONSTRATED for the revolve.
Write loop 0 = A (x 1..9), loop 1 = B (x -3..-1), loop 2 = a hole of A, and revolve about y. The node says "profile loop **2** vertex 0 lies definitely on the other side". Loop 2 is A's innocent hole; the culprit is loop 1. An extrude of the same profile names B's cap "over loop **1**", as the profile pane does. On main the two numbers agreed whenever the outline was written first, which was the documented order. This unit makes any order legal and says so in the stubs, so an ordinary word now reaches it (letters first, counters after).

**MINOR 3. The station sweep refuses several regions for a reason that is false of it.** `crates/sweep/src/skin.rs:288-293`, `crates/sweep/README.md:104-106`. DEMONSTRATED for the loft's text; BY-INSPECTION for `sweep_body`'s, which shares it.
`sweep_body` sweeps one profile, so every section is that profile and each region pairs with itself. "Nothing to say which region of one goes with which of the next" is true of a loft only. The refusal is a limit, and the text presents it as an ambiguity. The way through it names is real: for lofts, each region alone was lofted and the two united, at the right volume.

**MINOR 4. No document test sweeps a revolve of several regions.** `crates/editor-core/tests/a_profile_of_several_regions.rs`. DEMONSTRATED by mutant E6.
Naming every revolve cap over loop 0 (`names/emit_sweep.rs:1062`) leaves the unit's suite green. The mutant makes every such revolve refuse `Naming(Duplicate)`. Main refused these profiles, so no older test can hold it; I searched the tests the PR touched and found none.

**MINOR 5. No test has a region drawn by a block.** `crates/editor-core/src/eval/anchor.rs:213-216`. DEMONSTRATED by mutant E2.
Dropping `member` from `RegionRef` leaves the suite green, and then `each k { circle }` with two or more pegs refuses `Naming(Duplicate)`. The shipped code is right: pegs 0, 1 and 2 keep their names as the count goes 3, 5, 1, 0.

**NOTE 6. No test nests deeper than three.** `crates/profile/tests/regions.rs:20`. Mutant P1 (`depth == 0 || depth == 2`) passes the whole `profile` suite. The code is right to depth 4 and beyond in my forests.

**NOTE 7. Every sweep test puts its hole in the first region.** `crates/sweep/tests/a_profile_of_several_regions_sweeps_one_body.rs:36`. Mutant S1 (holes laid in the first region only) passes all 35 sweep tests that I ran; only `editor-core`'s word, whose O comes last, kills it.

**NOTE 8. Text will need the cap's name to grow again.** `crates/editor-core/src/names/role.rs:898`. BY-INSPECTION. V4 says that one text form draws several loops from one step. `RegionRef::Drawn { step, member }` then gives all of a word's letters one name, unless text also states a member. Changing the shape later breaks saved files a second time. Neither the PR nor the text row says how letters will be told apart.

**NOTE 9. Validation is quadratic in segments, as on main.** `crates/profile/src/validate.rs:2145-2160`. Figures under claim 10.

**NOTE 10 (main's). A partial revolve of an island in a hole exports to STEP but does not import.** The importer's census cannot clear curved faces of two solids. Two regions revolved apart and grafted give the same refusal. One profile now reaches it in one step. Full revolves, extrudes and path sweeps come back at the right volume.

## Claims

| # | result | evidence |
|---|---|---|
| 1 nesting | **held** | About 212,000 loops in 15,326 random forests (discs, polygons, C-shapes with siblings in the mouth, slots, lenses with children past the chord, concave arcs with siblings under it) against my own containment: 0 wrong at 1e-9, 1e-6 and 1.37e-12. All 4,517 refusals were at 1e-6; those I read were a loop's own arcs in band. Touching and in-band gaps: read in the unit's tests only |
| 2 sweeps | **held** | 53 random profiles over the three ε by extrude and three revolves, plus 9 scenes in two written orders: worst relative volume error 8.3e-15, tier 3 clean, one solid per region, no inverted solid, meshes closed. Booleans of a word with a plate (pocket, through, flush, emboss, intersect, swallowed) and fillets per region and all at once: right. A tube was not probed apart from reading |
| 3 loft | **broken in part** | Loft refuses typed, before the loop count and under `in_order` and `wrap`; its recourse works. The station sweep's reason is false (MINOR 3) |
| 4 order and count | **held**, but for the number in a refusal (MINOR 2) | Every scene in both orders; 415 random document edits with shuffles |
| 5 two edits only | **broken** | MINOR 1 |
| 6 a selection keeps its cap | **held** where reached | 83 random documents, 415 edits: each cap named exactly the face of its loop (767 kept, 848 depth flips). Also through save/load, subtract, a part in a host, blocks and half turns. A pattern was only seen to evaluate. A part *edited* under a host, and `refactor`, were not reached. The old file's refusal: read, and the unit's test ran |
| 7 readers of loop 0 | **held** | Searched prose, `skip(1)`, `[1..]`, `split_first`, `loops[0]` and enumerated walks, viewer and Python included, and compared main's readers at the base and at today's main: no new one |
| 8 one region unchanged | **held** | 612 extrudes and revolves of 154 one-region profiles, holes and axis gaps included: the STEP text (or, where STEP has no such surface, points and faces) is the same on the head and on the base, digest `991c0d32398161a1` on both. Names were not compared with the base |
| 9 `wrong_among` | **held** | Every check reads a loop alone or a pair, or a triple that more loops cannot mend. In the same forests every random subset of a valid set passed, and a sliver stayed refused with a loop drawn round everything |
| 10 text and splines | **held, with NOTE 8** | See below. "Which loops make a region" is answered once, in `structure::nest` |
| 11 tests can fail | **partly** | 22 mutants: 16 killed by the unit's region tests, 6 not: P1, P2, S7, E2, E5, E6. P1 and P2 also pass the whole `profile` suite. P2 (a hole with two parents taken by the first) is a state that validation should never reach. S7 files a full revolve's cavity under the wrong hole from the second on, E5 leaves the region out of the digest feed: neither was run against the wider suites, whose digest pins may well catch E5 |

**Claim 10, figures** (opt 2, machine shared with other builds, so read the growth and not the digits). A word of n letters, each with a counter:

| n | validate | extrude | full revolve | half revolve |
|---|---|---|---|---|
| 100 | 0.19 s | 0.35 s | 0.68 s | 0.67 s |
| 500 | 3.2 s | 1.8 s | 4.0 s | 5.1 s |

Main's plate with as many holes: 3.9 s to validate and 11.3 s to extrude at n = 500, so regions cost less than holes. 1,000 regions were not run; validation would be about 13 s by its growth. In a document (opt 0), 100 letters take 6.6 s and the matching plate 10.4 s.

## Deviations

- The station sweep refuses, though the row lists only "a loft" as refusing. Disclosed in the PR body.
- `SegPat` cannot pick one region's cap. Disclosed and filed.
- Cap spelling changes for one region too, and old files refuse. Disclosed.
- The third kind of edit (MINOR 1) and the loop numbers (MINOR 2): **SILENT**.

## Scores

- **Idiom and structure: 4.** One rule in one place, `loops()` as an iterator so old readers stop compiling. Less one for the loop number that leaks out canonical.
- **Test quality: 3.** Closed-form volumes and entity checks are strong, but two naming mutants that break whole features stay green.
- **Honesty of docs and comments: 4.** The body discloses its failures and what was not run. Less one for "two kinds of edit".

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 only for the deviations above.

1. **(matters most) Two numberings of a loop, with no type between them** (Q1, Q8). `crates/sweep/src/revolve/mod.rs:665`, `crates/editor-core/src/names/words.rs:1038`. Written and canonical indices are both `usize`. Each error's field doc says "canonical", and nothing turns it into the written one before a person reads it. Probably a class: every `loop_index` in `ExtrudeError`, `RevolveError` and `LoftError`. sure
2. **(matters most) The test helpers assume that the first written loop opens a region** (Q2, Q3). `crates/editor-core/src/test_support.rs:380-425`. The premise the unit removes from the product lives on in `swept_region`, held by a comment ("as fixtures are"). A fixture written hole first gets a name that no face has. Its first sentence also does not parse at first reading. sure
3. **A doc comment describes another test** (Q5). `crates/sweep/tests/a_profile_of_several_regions_sweeps_one_body.rs:405`. "Two holes of an axis region, and one off it" stands over a block on the axis and a block with a hole off it. sure
4. **A doc names a parameter that is not there** (Q5). Same file, `:72`: "every face of `faces`" on `assert_solids`, which takes no `faces` and checks none. sure
5. **`loops().count()` as a capacity** (Q7). `crates/sweep/src/extrude.rs:969`, `revolve/leg.rs:104`, `revolve/mod.rs:1473`. The walk is made once to size and again to read. Harmless, and it reads oddly three times over. likely
6. **Comments spliced and not re-wrapped** (Q8). `emit_sweep.rs:1057`, `names/role.rs:3010`, `profile/src/validate.rs:1467`, `revolve/full.rs:113`, `revolve/mod.rs:480`, `revolve/partial.rs:38`, `curvedcut.rs:424`, `edit_one_predicate.rs:590`. A class: lines over 100 columns in the diff. sure
7. **`canonical_loop` nests the whole profile again for one lookup** (Q7). `crates/profile/src/structure.rs:876`. Each call clones every containment row. A caller that asks per loop pays for it n times; I saw such callers only in test support. likely
8. **A plate with one hole now says "over loop 0"** (Q7). `crates/editor-core/src/names/words.rs:1032`. The words are dropped for a sole *loop*, not a sole *region*, so the commonest drilled plate gets a phrase that tells its reader nothing. unsure

## Run, and not run

- Run: `profile`'s whole suite under two mutants (903 passed, plus the aggregation guard, which my own probe files redden); the unit's region suites in `profile` (with three neighbours) and `editor-core`, green unmutated, and in `sweep` (with two), run under mutants only; 22 mutants; my probes `kernel`, `scenes`, `bits`, `scale`, `stepback`, `one` and 9 document tests.
- Not run: the viewer, the Python suite, the tour, clippy, the full `sweep` suite, and the hosted gate. The full `editor-core` suite was tried under mutants E2 and E6 and ran out of memory while building. `Interval` and `Sym` bodies: read only.
- **Corrections to the dispatcher:** claim 5 is false as put (MINOR 1), and claim 3's "the refusal is true" is false of the station sweep (MINOR 3).
- **A slip of mine:** one commit on this probes branch (`99141912dd`) carries about 120 MB of build output. A later commit removes it from the tree, but the history keeps it, since force-pushing is not allowed. Deleting the branch once it has been read would drop it.
- I read nothing of the other reviewer's.

Started 13:42 UTC, reported 15:49 UTC. Lost to queues: about a minute idle. My small builds also waited some 40 minutes behind my own build of the base, while other checks ran.
