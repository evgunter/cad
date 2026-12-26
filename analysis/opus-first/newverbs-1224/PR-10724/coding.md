# Blind coding of reviews A and B, unit `3d8265854c`

Severity in *(brackets)* is where the report gave no label: "claim" = raised in a claim's line, "dev" = in its list of deviations.
"Dem." = demonstrated by execution in at least one of the reports that raised it.

## 1. Findings

| # | Finding | A | B | Coding | Class | Dem. |
|---|---|---|---|---|---|---|
| 1 | A clean crossing at a round part of a turn refuses `SplineCrossingUnsettled`, with an untrue reason (A: at a knot, square cuts of threads, cause named; B: second cuts, cause not found) | MAJOR | MAJOR | BILATERAL | code | yes |
| 2 | A section of two walls (round-wire spring, buttress) refuses, or takes 16 to 57 s, through `slit.rs`'s general read, which never reports itself (A style A) | MAJOR | - | UNILATERAL A | code | yes |
| 3 | The unit's seven quick tests are red at ε = 1e-6 (`:177`, `:414`, `:483`; A style C) | MAJOR | MAJOR | BILATERAL | test-gap | yes |
| 4 | `a_plane_cuts_a_wall_at_any_height` runs out of memory at ε = 1.37e-12 | MAJOR | MAJOR (inside 2) | BILATERAL | code | yes |
| 5 | No hosted suite has run on this head | MAJOR | NOTE (and verdict) | BILATERAL | doc/claim | looked up, not a defect run |
| 6 | The refusal's advice about flat faces is wrong for a screw partner or a cone (B style 7; two threads 0.1 mm apart) | MINOR | MINOR | BILATERAL | contract/API | yes (cone by reading in B) |
| 7 | The dismissal of an edge is unpinned: "every edge dismissed" survives | *(claim 11)* | MINOR | BILATERAL | test-gap | yes |
| 8 | `screw_statement`'s move to another slot is unpinned (A: shared-row arm never run, 3 mutants survive; B: `home` ignoring content survives) | MINOR | MINOR | BILATERAL | test-gap | yes |
| 9 | The chord's snap to its row's end is unpinned: switched off, it survives | *(claim 11)* | MINOR | BILATERAL | test-gap | yes |
| 10 | A plate of about 30 ε cuts, and `mass_properties` then refuses it | NOTE | NOTE | BILATERAL | code | yes |
| 11 | The tests' heights and fixtures miss the round heights that break (A style B, B style 3) | style | style (and in MAJOR 1) | BILATERAL | test-gap | yes, through 1 |
| 12 | `nearest_on_row`: bare constants for samples and steps (A adds that the ratio duplicates `GOLDEN_SECTION`) | style | style | BILATERAL | code | no |
| 13 | The stand is asked again at each stage, and its answer is not carried | style | style | BILATERAL | code | no |
| 14 | A cut square-wire spring does not read back from STEP, where the uncut one does | MINOR | - | UNILATERAL A | code | yes |
| 15 | A plane near the uncut end of an already cut wall refuses: the wall is read, not the face | MINOR | - | UNILATERAL A | code | yes |
| 16 | The stand's arithmetic is unpinned (lean, cosine, sine, one end of the axis, height slack, row's distance survive) | *(claim 11)* | - | UNILATERAL A | test-gap | yes |
| 17 | Planes 30 ε apart with an overrun of 30 ε refuse `Crossing(OnEdge)` | NOTE | - | UNILATERAL A | code | yes |
| 18 | The base's uncut M6 thread does not read back from STEP | NOTE | - | UNILATERAL A | code (base) | yes |
| 19 | Another copy of blossoming in `span_points` | style | - | UNILATERAL A | code | no |
| 20 | Stale docs of `CurvedPairUnsupported::site` and `op` | style | - | UNILATERAL A | doc/claim | no |
| 21 | `run_back`'s comment is narrower than its code | style | - | UNILATERAL A | doc/claim | no |
| 22 | The 20-turn tests leave out the census, which refuses at about 10 turns (cause is the base's) | - | MINOR | UNILATERAL B | test-gap | yes |
| 23 | The census of a two-piece result did not end in 17 CPU minutes (debug) | - | MINOR | UNILATERAL B | code | yes |
| 24 | "A little wider than the crest" gives no number: 1 µm refuses, 2 µm cuts | - | MINOR (inside 7) | UNILATERAL B | contract/API | yes |
| 25 | The certified radii are loose by up to 5e-4, and their test allows 1% (style 11) | - | NOTE | UNILATERAL B | test-gap | looseness yes |
| 26 | A plane between ε and 10 ε of a wall's end refuses, typed, as the test says | - | NOTE | UNILATERAL B | code | yes |
| 27 | A thin bar through a tapped hole, or a block 10 µm beside a thread, gives a body with an undecidable census | - | NOTE | UNILATERAL B | code | yes |
| 28 | The cut-time targets are missed (disclosed) | - | *(dev)* | UNILATERAL B | doc/claim | from the PR body |
| 29 | Admitting `Approx` replaces a stated decision, and the PR body does not say so (style 13) | - | style *(dev)* | UNILATERAL B | doc/claim | no |
| 30 | `Crosses` means both "crosses" and "cannot say" | - | style | UNILATERAL B | contract/API | no |
| 31 | Four identical timings in `nextest.toml` | - | style | UNILATERAL B | doc/claim | no |
| 32 | The measured times have no register | - | style | UNILATERAL B | doc/claim | no |
| 33 | Needless clones of the net and the surfaces | - | style | UNILATERAL B | code | no |
| 34 | One subject string for three questions | - | style | UNILATERAL B | contract/API | no |
| 35 | The row's end is read, dropped and found again | - | style | UNILATERAL B | code | no |
| 36 | `assert_eq!(walls, 4)` does not say which four | - | style | UNILATERAL B | test-gap | no |
| 37 | `screw_statement` is long, and its arms repeat | - | style | UNILATERAL B | code | no |

37 findings: 12 bilateral, 25 unilateral (9 A, 16 B).

### Judgements that could go the other way

- **1 is one defect.** Same error, same refused clean crossing, same dependence on simple fractions of a turn. B suspected the knots and left it unproved. The reports disagree on scope: B had 45 of 45 *first* cuts of a plate pass, and A had cuts of a bare thread refuse. I ran nothing to reconcile them. Split by scope, each part would still be the same underlying defect.
- **2 is one finding.** The refusal and the missing report come from one read in `slit.rs`. `git grep` at the commit finds no call of `screw_took_general_route` in that file. B's nearest is 23, a hang in the census of another body through another reader, so it is not the same defect.
- **4 is kept apart from 3** because memory growth is another cause than a red assertion. Merged, the counts drop by one bilateral and the tally does not change.
- **8 is one gap**: no test pins a statement moved between slots where the choice of wall matters. The two reports' mutants differ. Split, it is one unilateral MINOR each way.
- **15 and 26 are apart**: 26 is the declared band at a real end, and 15 is a refusal at an end that the cut removed.
- **16 against B's mutants**: B reports "any lean reads square" as caught by 2 tests, and A reports "a leaning plane taken for square" as surviving. The mutants may differ. Not reconciled.

## 2. Bilateral headline and divergences

Both reviews found no wrong body, and both block the merge on the same two defects: a clean crossing at a round part of a turn refuses (1), and the unit's own tests are red at ε = 1e-6 and run out of memory at 1.37e-12 (3, 4). Both verdicts are NOT-MERGEABLE-AS-IS.

Divergences:
- 5: A MAJOR, B NOTE.
- 7 and 9: B MINOR, A unlabelled in a claim's line.

## 3. Unilateral findings

| | MAJOR | MINOR | NOTE | style | unlabelled | total |
|---|---|---|---|---|---|---|
| A only | 1 (2) | 2 (14, 15) | 2 (17, 18) | 3 (19-21) | 1 (16) | 9 |
| B only | 0 | 3 (22-24) | 3 (25-27) | 9 (29-37) | 1 (28) | 16 |

## 4. Tally candidates, rule 6

| Condition | Finding 2 (A only) |
|---|---|
| (a) unilateral, raised as MAJOR | yes: B names no two-wall section, no slow cut and no unreported read in `slit.rs` |
| (b) class | code |
| (c) dedup | counts once, with A's style A inside it |
| (d) demonstrated by execution | yes: refusals and times of 16 to 57 s measured over poses, hands and turns, with stack samples |
| (e) fair pair | neither report says it was interrupted. Rule 4 was not in what I was given, so the adjudicator has to confirm it |

**One candidate: finding 2, found by A and missed by B. None the other way.**

MAJORs that do not enter: 1, 3 and 4 are bilateral at the same severity. 5 is bilateral with a divergence (B NOTE), and is doc/claim besides.
