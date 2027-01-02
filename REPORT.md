# Review: a sketch draws a text (PR 12436, head 5217aebd10e)

Probes: `newverbs/review-text-draws-vgqgln-probes`, `crates/editor-core/tests/probe_text/` (fonts and the separate account are in its `fonts/`). The mutants are the commit "Mutants of the letters behind an environment variable".

## Verdict: APPROVE-WITH-FIXES

M1 has to be fixed before merge: it is a wrong solid with no refusal. The fix is local to `fits_a_profile`. Everything else about the geometry held, and names held on every ordinary edit of a string held in a variable.

## Findings

### MAJOR

**M1. A glyph that lies in another glyph and runs the other way is cut out as a hole, silently.** `crates/editor-core/src/letters.rs:568` (rule stated at 541). DEMONSTRATED.
`filled` adds up the turns of all outlines of the text. `font-readers/CALL.md` ("The glyphs") and `text_outlines::Glyph::contours` say that the winding is "of the *glyph's* contours together", so each glyph is filled on its own and the line is their union.
Input: `odd.ttf`, text `MN`. M is a 600 square with no advance that runs clockwise; N is a 200 square inside it that runs counterclockwise. Area wanted: 0.7347 capitals squared. Built: 0.6531, one piece, no refusal. The same two outlines both running clockwise (`OP`) refuse `FilledTwice`, as they should.
It needs glyphs of opposite orientation that overlap, so it is rare: a mark or a kerned letter inside another's ink, in a font whose glyphs do not all run one way. The shipped font cannot reach it. A person's own font can.
No test has two glyphs in this position. `checked` in the unit tests gives every polygon its own letter and still expects `a_hole_runs_against_the_outline_around_it` to pass across letters, so **that test asserts the fault** and has to change with the fix.

### MINOR

**m1. Two letters of a repeated character are said in the same words, and so are a letter and its accent.** `names/words.rs:1010`. DEMONSTRATED. In `OO`, 197 names come out as 99 sentences, and 98 of those are said twice ("the end cap over outline 0 of "O" in loop 0"). In `é` as two glyphs, 77 names give 51 sentences, because `LetterRef::glyph` is never said. Part numbers repeat digits, so a refusal or a selection list cannot say which. The refusals already say the place ("character 3"); the names do not.

**m2. Writing a profile again can lose every letter's name though the string did not change.** DEMONSTRATED, in two forms.
- `keep_grid` (`step_handle.rs:507`), which Python's `set_program` uses: a text has an empty `shape()`, so no `AuthoredStep` can address its step, and the grid is always `[None]`. 196 letter names before, 0 after, with the program otherwise the same.
- `SetProgram` with the step's id kept and the same string written in place: `mint_text` (`edit.rs:1671`) mints new characters. 196 before, 0 after. `TextDecl::ids` cannot help, since an in-place text has nothing to keep them from.
- Giving the step's id directly and reading the text by its variable keeps every name, also when loops are reordered. The N1 page says that a character keeps its id "while the string's beginning or end does", with no such exception. Part 3 opens the Python door onto both.

**m3. A letter can keep its name and that name can say another shape when its neighbour changes.** `names/README.md:262-269`. DEMONSTRATED. With a contextual rule (`sub S' T by S.alt`), `S` to `ST` keeps all 6 face names of the S, and all 6 now say the dot above it. Nothing moves to another letter. But the page gives "another font" as the only case, and says that an edit of the string "renames nothing of a letter that keeps its characters".

**m4. Some refusals do not name the letters, or advise what a text cannot do.** DEMONSTRATED.
- Height 1e-7 or less: "profile loop 0 refused at step 2 ... continue smoothly (`tangent`) ... lengthen the shorter leg". A person wrote one height, and is not told the letter or to make the text taller. The body says each refusal "says which letters"; the comment on `stands` discloses this, and the body does not.
- Two texts that meet, or a text that meets another loop: "overlap between loop 0 segment 0 and loop 3 segment 0", with no letter. The exact test sees only one text.
- A deleted text or font variable: "which no live operation defines ... point the loop 0 text at a live operation" (`eval/mod.rs:4124`). No operation defines a text. That check comes first, so I found no way for an evaluation to give `TextFault::Gone` (tag `gone`).
- A path made of a text: "a circle, split circle or rectangle is a closed loop" (`program.rs:5189` with 1778).

**m5. Tests: 17 of 26 mutants survive the unit's suite and the unit tests of `letters.rs`.** DEMONSTRATED. Listed under claim 11. The ones that matter: the glyph's number left out of a name, only the first character of a ligature kept, a side numbered by index and not by segment, and `remap_name` not mapping characters in a wall's or a cap's name.
`a_split_carries_a_text_and_the_names_of_its_letters` compares `faces_of(..).len()` (test line 483) and never remaps a name, so its title says more than it checks. My probe did remap them, and the code is right.

### NOTE

- **N1. The tag 3 of a letter's locator is not its own.** `eval/mod.rs:11986-11989` says "a tag that no other locator starts with", and the run of pieces at 12034-12038 says "under a tag no locator starts with". Both use 3. BY-INSPECTION; I found no two names that digest alike.
- **N2. Cost grows faster than the letters**, in the boolean. See claim 8.
- **N3. Counts are not always exact as `f64`.** `program.rs`, `TextEntry::resolve_with`: a place plus a point can reach 2^54, and the sum of advances can pass 2^53. `T::integer` then rounds, with no enclosure of the rounding at an interval. It takes a font with many fraction bits and a line of thousands of characters. BY-INSPECTION.
- **N4. One `font` variable read on both sides of a cut refuses the split** (`UncutVarReference`), as a shared number does. DEMONSTRATED. It is typed and its advice works, but two engraved parts will usually share a font.
- **N5. A contour that folds back along a path with a corner** (A, B, C, B, A) encloses nothing and refuses `MeetsItself` (`letters.rs:461`). Typed, and consistent with the body. BY-INSPECTION.
- **N6. A height of 1e9 or more** says "a kernel bug". I did not check whether a plain rectangle does the same on main.
- **N7. The viewer's row for a text does not say its string** (`viewer/src/sketch.rs:817`): "text, height of a capital ...". BY-INSPECTION.
- **N8. The body is out of date**: #12429 is merged, so "contains until that is merged" can go, and the two "not yet" lines can be filled from below.

## Claims

1. **Broken** by M1. Otherwise held. All 100 drawn characters of the shipped font, raised, engraved and embossed: 300 of 300 volumes within 1e-9 relative and every piece count, against an account of my own (fontTools, shapely, winding per glyph). Nested holes and islands in either order, either orientation, collinear and repeated points, a point, a line: right. Touching at a point or a side, a spike, same-way nesting: refused, typed. Nine directions (1e-320 to 1e300, and ones that are nearly an axis) by nine anchors: right volumes. Hebrew runs to the right place at Start, Middle and End.
2. **Held for edits through the text's variable**, with m3; **broken** for m2. 6 edits of repeated and mixed strings in the shipped font: no kept name changed shape. `f` to `fi`, `i` to `fi`, `e` to `é`: the old names vanish. A fillet on a letter's upright edge holds through edits before and after it, and says "a letter that is gone" when it went. Not tried: a mate.
3. **Held for names as data, broken for words** (m1). Every reader of `RegionRef` and `ProfileEdgeRef` that I found has a `Letter` arm or returns `None` on purpose.
4. **Held for old files**: the pinned texts of the corpus and the die tool pass. A new file in an old program: BY-INSPECTION only (an unknown variant refuses); no old binary was run.
5. **Mostly held.** No panic in 18 strings by 2 fonts, 3 damaged fonts, 4 real fonts, 13 heights, 9 directions, 4 places. Wording: m4. Delete, rename, change of kind, change of font, and a loop that goes with its anonymous variables and its font file: right, and they reload. Undo was not exercised. No overflow found in the exact test, by reading the bounds in `CALL.md`.
6. **Held**, apart from N4. Split then inline of two texts, one written in place: 447 of 447 names of the cut extrude equal when remapped out, and all equal when remapped back in. One font file each side.
7. **Broken at `keep_grid`** (m2). The rest was read, not run: the viewer holds a text whole and shows it as written; the binding's tags and census have their rows. The viewer's and Python's tests were not run.
8. **Measured**, dev profile, shared machine, so read the growth and not the seconds. Engrave, whole document: 1 letter 0.6 s, 5 letters 1.1 s, 10 letters 5.2 s, 20 letters 26 s, 50 letters 294 s. That is about the power 2.5 in the letters. The extrude alone: 0.36 s at 10 and 4.1 s at 50. Editing one letter costs nearly the whole again (4.5 s at 10, 321 s at 50). Changing an unrelated variable: 0.05 s at 10, 1 s at 50. Saved document: 27.5 kB at 1 letter, about 100 bytes a letter. 100 letters was not run. History was not measured.
9. **Held.** The 300 volumes and the unit's 12 tests pass at 1e-6 and at 1.37e-12.
10. **Partly.** Curves fit: a side is already named by the font's segment. Letters that meet do not fit `LetterRef` as it is, for a cap: one outline would then be of several glyphs, and its cap is named by one glyph and one contour. Nothing saved now has to come out, since no such text can be drawn now. M1 is the case that a person's own font brings. The Python door needs a handle for a text's step (m2).
11. **Partly broken** (m5). 26 mutants. Killed (9): contour number, `FilledTwice`, `MeetsItself` and `Meet` taken out (by unit tests alone), `along` Middle, `across` Top, both flips of the direction, `char_map` reversed. Surviving (17), with no test that would see them: `glyph` always 0; first character only; an empty contour refused through `read`; side by index; cache key without the font; a curve that is one point; bytes for characters; glyph not counted; `denotes` always false; `bit_eq` without the anchor; `remap_name` of an edge; of a region; the letter left out of the content key; `glyph` and `contour` left out of a name's digest; the contour left out of the words. Two more are equal on integer fonts with no rise (the place not read for the unit; the rise dropped).
12. **Broken in places**: M1's rule as the comment states it, m3's page, m4's "each says which letters", N1, N8.

## Deviations

- `RegionRef::Letter` in place of a piece number on `Drawn`: disclosed, and better. A number would rename later caps.
- Refusals of small texts and of texts that meet other loops come from the loops and name no letter: in a code comment, SILENT in the body.
- No handle for a text's step in `keep_grid`: SILENT.
- A revolve's axis and a loft's match cannot read a letter's side (`ProfileEdgeRef::drawn` is `None`): in the code's docs, SILENT in the body.
- Correcting the brief: the danger in claim 1 is between glyphs, more than within one glyph's odd contours, which are all right or refused. And the clause in N1 needs a case beside "another font": a neighbour that changes a letter's glyph (m3).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part: I read `letters.rs` and the diff whole, and the larger files only around the changes. The two that matter most are marked *.

- * `program.rs:3931`, `texts_stand`: an order held by convention. "Asked before `resolve_with`" is true at four places by hand (two in `eval/mod.rs`, two in `program.rs`), and a fifth caller that forgets it would draw a negative height as a text turned half round, with no refusal. A type or one door would hold it. (Q2, Q7; sure)
- * `letters.rs:541`: the comment restates the font's fill rule and drops "the glyph's". The fault and its unit test both follow from that sentence. Look for other restatements of `CALL.md`. (Q2, Q4; sure)
- `lib.rs:99`: `pub mod letters` stands between the comment about test fixtures and the module that it describes, and `text` went from `pub mod` to `mod`. It looks as if the two were swapped. Nothing says why `letters` is public when its items are re-exported. (Q4; likely)
- `DocumentReads` was `BlockMembers`, and the parameters that hold it are still called `members`, also where a text reads its string through it. (Q5; sure)
- `operand.rs` and `spoken.rs` each write "the text ..." and "a font written here". This follows an existing pair, so the class is older than the unit. (Q1; sure)
- `ProfileVertexRef::Letter` says "Which of its sides" for a corner, copied from the edge. The same three fields are written in both enums. (Q1; unsure that it is worth a type)
- `LetterRef`, `Letters`, `DrawnLetter` and `LetterFault::Letters`: four near names for different things. I mixed up the first two while reading. (Q7; unsure)
- `a_text_that_draws_nothing_refuses_by_its_reason` accepts any `LetterFault::Reader` for a missing character, and no integration test reaches `Meet`, `MeetsItself`, `FilledTwice`, `Curved` or `NoCapitals` through a document. (Q3; sure)
- `is_lettering` stands beside `pose` and `pose2_def` in the same chains of `refactor.rs`. Each new kind that is "written again at its seat" adds one more. (Q1; likely)

## What I ran

- The unit's tests on a build of this head: 26 passed with the filters `a_profile_draws_a_text text_` (the suite's 12 among them), and the 12 again at 1e-6 and 1.37e-12. Unit tests of `letters.rs`: 8 passed.
- 14 probe tests of my own, all at the default tolerance, and the one over the shipped font at the other two. 26 mutants against the unit's suite and the unit tests.
- **Not run**: the whole suite of any crate, the viewer, Python, the hosted gate (it has not run on this head either), a release build (out of memory once, stopped at 12 GB the second time), 100 letters, a mate, undo, patterns and copies, an old binary on a new file, and a height that varies over a box (my probe lacked the symbolic session that it needs, so it says nothing).
