Review of PR 11297, frozen head 117574de84. Probes: branch review/11297-x (078b133af): crates/viewer/tests/x_11297.rs, and analysis/review-11297-x/ (drive scripts, pictures). Paths below are under crates/viewer/src unless said.

**VERDICT: NOT-MERGEABLE-AS-IS.** The design works and the main path is good. Findings 1 and 2 each write a wrong mate from ordinary presses; both look small to mend. After those, APPROVE-WITH-FIXES.

## Findings

1. **MAJOR, DEMONSTRATED, sure. Removing pair 1 or 2 of a three-pair mate throws the copy off, silently, once the parts' angles have parted.** Rest, side, front; then the block's side leans. `remove` on pair 1 or 2 turns the copy half round: 89 to 161 mm, corner to corner. In the window at 0.5° the block leaves the plate and "interference: 1 loud" appears; no notice names it (removal-before.png, removal-after.png). At eps 1e-9 a lean of 1e-12 rad is enough. Of 54 removals, all 30 of pair 1 or 2 with any lean threw it; pair 3, and no lean, never did. Cause, checked: `opening_senses` (placement.rs:7635) reads the third pair's sense by `agreeing`, which wants the old mate to hold it within the band. It does not, so the pair falls to its kind's own `opposed`. With the sense read off where the copy stands (sign of the dot, as `opened_beside` does) none of the 54 throws. The PR body says such a mate can still "lose a pair"; its row tries two pairs only.

2. **MAJOR, DEMONSTRATED, sure. Refused text in a removed pair's offset moves to the pair that is left, and its open offer then writes it there.** Two pairs; type `standoff` in pair 1's offset (refused, "create variable standoff?" opens); `remove` pair 1. The other pair now reads `offset = standoff` with the red text (refused-text-moved.png). `Create variable` lands `offset = standoff` on it. Cause by inspection (likely): the landing renames (id,1) to (id,0), and `retain_placement_offsets` (drafts.rs:2812) keeps whatever stands at (id,0), since a row of that key is drawn. `RemovedPlace` has a `gone` flag for this same reuse of keys; the texts have none. This is the case the brief says has no row.

3. **MINOR, DEMONSTRATED, sure. "The way it stands" does bury a part.** Block on the base of an L, then its back and the wall, over 5 spins and 2 sides: 6 of 10 land with the block's middle 20 mm past the wall's face, on the wrong side, whenever the picked face looks away from the wall or stands square to it. Square is a tie, and it always goes `flush` (one_mate.rs:116), so a bracket modelled a quarter turn off goes into the wall. One press of `opposed` mends it. The rule is written down, so this is a choice to look at again; the tie at least could go to `opposed`.

4. **MINOR, DEMONSTRATED, sure. "Adds nothing" is said of pairs that contradict.** Rest the foot, then pick the foot's top and the plate's top (5 mm apart): "mate 2 adds nothing to where mate 1 already puts the copy … to check that the two also meet there, add an assertion". They do not meet there, and the assertion would fail. one_mate.rs:635 answers this for any two parallel pairs. finer_mate.rs holds (UP, UP) to these words.

5. **MINOR, DEMONSTRATED, sure. Under 1e-6 rad an angle is called a distance.** Leans of 3e-8 to 9e-7 rad at eps 1e-9: "stands at another distance on the copy". Cause: `differ` drops angles under `LEVEL` (one_mate.rs:623). LEVEL's own comment says "nothing is decided by" it (one_mate.rs:123).

6. **MINOR, DEMONSTRATED, sure. A false refusal beside a named plane.** Rename the rest's `to` as `deck`, then pick an edge of each resting face: "the edge or axis runs along the face, and is no edge of it. Pick an edge of that face". It is an edge of it. `along_an_edge` (editor-core mate/finer.rs:546) does not see through a named variable. An upright edge joins there.

7. **MINOR, DEMONSTRATED, sure. The parted angle and its cause can be wrong once a sense is turned.** On a parted front, right, rest mate (3°), turning pair 1 says pair 2 "stands 177° apart, because the two parts' own angles differ". They differ by 3°; the rest is the sense just turned. The sentence is also "with mate 1 in place, what mate 1 pair 2 brings together", which names one mate as both sides.

8. **MINOR, DEMONSTRATED, sure. The second filed row should be mended here, or be P1.** Rest; press `flush`, then `opposed`; pick the two fronts. The rest is gone, replaced by the fronts, with no notice. By the code, a click anywhere in the row focuses it, so typing an offset should do it too. That is this unit's own next step, and it loses the first mate.

9. **MINOR, DEMONSTRATED. Parts of the panel that no row holds.** See claim 11.

10. **NOTE, DEMONSTRATED, sure.** Slide x = 7 mm, y = 3 mm, then the fronts: the status line says "these no longer set where the copy stands: slide along x = 7 mm, …" while the panel shows `slide along the line = 0.007 m`, the same slide. A variable there is named, and frozen to its number.

11. **NOTE, DEMONSTRATED.** An offset `px + 2 mm` on a removed pair is not said, and README says each expression and offset let go of is. Either is defensible, but they disagree.

12. **NOTE, DEMONSTRATED, sure.** The body's limit on a flag of two faces is not true: set pair 2 to `axis`, pick the edges, and it lands as a flag that keeps its place. The assertions for it were deleted from flag_and_pivot.rs, so I know of nothing that holds it.

13. **NOTE, DEMONSTRATED.** A `flag` row picked beside a rest is held whole, and the rest becomes pair 3. README says the row "becomes a pair of that mate". The three rows do not match the two written, so `landed` follows neither (`count == rows`). By inspection, text standing in the rest's row would pass to the flag's first pair.

14. **NOTE.** CI has not run: on the draft "gate ok" is green with every test job skipped, at this head and at 5ac4099fd, which was pushed since. 5ac4099fd does not touch the code of findings 1 and 2 (diff read, not run).

## Claims

1. **Held.** 160 random hand-written cuts (flips on either side and inside, slides inside, both orders, opposed), and 60 each at 1e-6 and 1.37e-12: each that loads opens and is written unchanged. Not probed: patterns and parts of other documents (left to the suite), older files, an edit of another copy.
2. **Held** for those cuts: an offset put on each pair and taken off gives the same place, to 1e-9.
3. **Fell** by finding 1. Without a lean it held: turned twice, removed, picked again, either order, with slides and spins, three tolerances. Pivots that part, with and without a whole offset, held too, slanted by 1e-9 m and 2 mm.
4. **Mostly held.** Variables (one worth 0) and expressions on freedoms are named. 1e-12 can hide only an unnamed plain number. Exceptions: 10 and 11.
5. **Fell**, finding 3. An upright edge beside a rest opened right in either order. I tried no bolt, hinge or lid of my own; two tubes are the suite's.
6. **Fell in part**, findings 4 to 7. The datum's words are held by the suite. Parted mates: offsets land on every kind; removal is finding 1.
7. **Fell**, finding 2. Undo after half a pair held in the window, and says what it discards. Escape leaves the half pair standing (not compared with main). A pick on another copy and a removed body were not tried.
8. **Partly.** Order and what is left are the kernel's. `stand_off_whole` (placement.rs:7848) and the Pivot-or-Frame test in `loaded_rows` are the viewer's own account of how each kind's offset runs.
9. **Held.** Every edge of the resting face on every edge, both senses, offset or not, either order: 128 of 128 land, edge on line, right way up, at three tolerances.
10. **Held**, with 12: nothing found out of reach.
11. **21 other faults; 11 turn a row red, 10 stay green.** Green in finer_mate, one_mate and 162 panel rows, and for the viewer-wide ones in 299 neighbouring rows: the status line of what goes is never said (create.rs:2278); the whole's offset field does nothing (create.rs:2455); a row's "stand … apart" line is never drawn; a removed row's place ignores the reused key; the whole's offset replaces a pair's own instead of adding; a reload gives each pair the first one's sense and offset; a reload focuses the mate's first pair; an axis off square is called "another distance"; an edge of another face is said to "add nothing"; a parted pivot's angle is read on one part only. Some may be harmless: I did not look for a visible case of each.
12. The pivot-and-flat row is true and P2 is fair. The other is true and ranked too low (8).

## Using it

Rest, then fronts level, took four clicks and read well; pictures and stripes help. Removing and undo did what I expected. I did not get a third pair from picks in the window; that is from the session's door. What confused me:
- a thin face gave me its edge three times, and the row then turned into an `axis` that could not take the face I picked next;
- "slide along the line", with no line drawn;
- pairs 2 and 3 share one blue mark;
- a removal made while a half pair stands is not landed, and nothing says so;
- "3 number(s) on freedoms the mates now fix go" under a refusal that changes nothing.

Rest, then a corner on a corner, is an ordinary pick and still gets the door's text ("fixes an equation the rest of its bundle already fixes … a prismatic joint").

## Style (Q1 to Q7 asked; Q8 in part)

- **Matters most, sure (Q7).** A row's key is a constraint and a *position*, so it is reused when a pair leaves. `landed_as` and `RemovedPlace::gone` each patch that separately, and finding 2 is the holder that was missed. I would look at every other holder of a `RowKey`.
- **Sure (Q2).** `PairOf` repeats the whole's offset, kind and count on each row, "the same on each of its rows", by convention; `WholeOffset` loops to keep it so.
- **Likely (Q7).** `together` (placement.rs:7682) is about 150 lines doing three jobs: remake a loaded mate, choose a sense, join a new row. The `senses.map(Some).chain(…then_some(None))` loop took me several reads. That is where I would look for a simpler shape.
- **Sure (Q1).** `heading` (one_mate.rs:828) and `way` (finer.rs:457) are the same match. The lean `min(a, PI - a)` is in `off_square` and again in `leaves_apart`.
- **Sure (Q1).** Two rules choose a sense: `agreeing` within a band, `opened_beside` by sign. Finding 1 is the gap between them.
- **Sure (Q4).** placement.rs's header still says a row is a mate and never says pair; docs/guide/assembly.md's `finer_mate` paragraph lacks the face and its edge, which the stub has.
- **Sure, words.** On hover the header says "One flag mate" and does not say what a flag is. "Held together" is plain; "held exactly … only what is still open" is not. README is clear, but uses "cut by" unexplained, and one paragraph is left unwrapped ("A datum's two mates…").

## Ratings

- Idiom and structure: **3**. The kernel side is clean; the row identity and `together` are not.
- Test quality: **3**. Real scenes, a fuzzer and a fresh solve; the panel's new parts and a parted third pair are bare.
- Honesty of docs and comments: **4**. Limits and gaps are stated plainly; one limit is false, and "or lose a pair" is not true of three.

## Deviations

Reported: pivot with a flat; edges read one way; a datum's mates apart; a flag's line (false, 12). Not reported: a flag row reorders the rest (13); a third pair's removal after a lean (1); named planes beside their own edges (6).

## Ran, and not

Ran: 14 probe tests, three of them at three tolerances; about 15 scripts through the `drive` example in release, with pictures; 21 planted faults (not committed) against finer_mate and one_mate, and those still green against the panel rows. Not run: the full suites, Python, wasm, demos, clippy, Chromium (I used the repo's own driver, not the browser build). The probes print more than they assert: only their set-up can go red, so they are not suite rows as they stand.

I am here for a re-read of the fixes.
